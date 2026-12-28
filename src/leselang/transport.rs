//! A bounded, deadline-driven stdio transport for an explicitly selected worker.
//!
//! The worker is trusted native code, not a sandbox. It inherits no environment
//! variables and receives only fixed mode selectors. Payloads and stderr are never
//! included in transport errors. Linux owns nonblocking descriptors so a
//! worker which stops reading or writing cannot bypass the shared deadline.

pub(super) enum Mode {
    Serve,
    Profiled,
    Discovery,
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Mode;
    use std::{
        fs::File,
        io::{self, Read, Write},
        os::{
            fd::{AsRawFd, OwnedFd},
            unix::{fs::PermissionsExt, net::UnixStream, process::CommandExt},
        },
        path::Path,
        process::{Child, ChildStderr, ChildStdin, Command, ExitStatus, Stdio},
        time::{Duration, Instant},
    };

    const MAX_SEND: usize = 128 * 1024;
    const MAX_RECEIVE: usize = 512 * 1024;
    const MAX_STDERR: usize = 64 * 1024;
    const CHUNK: usize = 8 * 1024;

    pub(in crate::leselang) struct Worker {
        child: Child,
        stdin: Option<ChildStdin>,
        stdout: Option<File>,
        stderr: Option<ChildStderr>,
        deadline: Instant,
        pending: Vec<u8>,
        stdout_eof: bool,
        stderr_eof: bool,
        stderr_bytes: usize,
        status: Option<ExitStatus>,
        owns_child: bool,
        closed: bool,
    }

    impl Worker {
        #[cfg(test)]
        fn spawn(path: &Path, timeout: Duration) -> Result<Self, String> {
            let deadline = Instant::now()
                .checked_add(timeout)
                .ok_or("invalid_timeout")?;
            Self::start(path, deadline, Mode::Serve)
        }

        pub(in crate::leselang) fn start(
            path: &Path,
            deadline: Instant,
            mode: Mode,
        ) -> Result<Self, String> {
            crate::leselang::before_deadline(deadline)?;
            let args: &[&str] = match mode {
                Mode::Serve => &["--serve"],
                Mode::Profiled => &["--profile-operations=v1", "--serve"],
                Mode::Discovery => &["--describe-operations"],
            };
            if !path.is_absolute() {
                return Err("LeseLang worker path must be absolute".into());
            }
            let metadata = path
                .metadata()
                .map_err(|_| "LeseLang worker executable is unavailable".to_owned())?;
            if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
                return Err("LeseLang worker path must identify an executable file".into());
            }
            // Some restricted runtimes permit socketpair but deny shutdown.
            // Treat either failure as unavailable before the only spawn.
            let stream = UnixStream::pair().and_then(|(reader, writer)| {
                reader.shutdown(std::net::Shutdown::Write)?;
                Ok((reader, writer))
            });
            Self::launch(path, deadline, args, stream.ok())
        }

        fn launch(
            path: &Path,
            deadline: Instant,
            args: &[&str],
            stream: Option<(UnixStream, UnixStream)>,
        ) -> Result<Self, String> {
            // The worker can send complete frames directly on an exclusive local
            // stream. Hand off its endpoint exactly once. If socket pairs are
            // unavailable choose the bounded pipe path *before* launching.
            let (output, stdout) = match stream {
                Some((reader, writer)) => (
                    Some(File::from(OwnedFd::from(reader))),
                    Stdio::from(OwnedFd::from(writer)),
                ),
                None => (None, Stdio::piped()),
            };
            crate::leselang::before_deadline(deadline)?;
            let mut child = Command::new(path)
                .args(args)
                .env_clear()
                .stdin(Stdio::piped())
                .stdout(stdout)
                .stderr(Stdio::piped())
                .process_group(0)
                .spawn()
                .map_err(|_| "could not start LeseLang worker".to_owned())?;
            let mut worker = Self {
                stdin: child.stdin.take(),
                stdout: output.or_else(|| {
                    child
                        .stdout
                        .take()
                        .map(|pipe| File::from(OwnedFd::from(pipe)))
                }),
                stderr: child.stderr.take(),
                child,
                deadline,
                pending: Vec::new(),
                stdout_eof: false,
                stderr_eof: false,
                stderr_bytes: 0,
                status: None,
                owns_child: true,
                closed: false,
            };
            let initialized = (|| {
                worker.remaining()?;
                let Some(input) = &worker.stdin else {
                    return Err("LeseLang worker input pipe is unavailable".into());
                };
                let Some(output) = &worker.stdout else {
                    return Err("LeseLang worker output pipe is unavailable".into());
                };
                let Some(error) = &worker.stderr else {
                    return Err("LeseLang worker diagnostic pipe is unavailable".into());
                };
                for descriptor in [input.as_raw_fd(), output.as_raw_fd(), error.as_raw_fd()] {
                    nonblocking(descriptor)?;
                }
                Ok(())
            })();
            worker.complete(initialized)?;
            Ok(worker)
        }

        pub(in crate::leselang) fn send(&mut self, frame: &[u8]) -> Result<(), String> {
            let result = self.send_inner(frame);
            self.complete(result)
        }

        // A profile handshake is the only permitted frame before the start.
        pub(in crate::leselang) fn ensure_idle(&mut self) -> Result<(), String> {
            self.remaining()?;
            self.drain_stdout()?;
            if self.stdout_eof || !self.pending.is_empty() {
                return Err("unexpected_worker_frame".into());
            }
            Ok(())
        }

        pub(in crate::leselang) fn send_before(
            &mut self,
            frame: &[u8],
            deadline: Instant,
        ) -> Result<(), String> {
            // A request can narrow, but never replace or extend, the worker's
            // global budget. Restore that original bound even after refusal.
            let global_deadline = self.deadline;
            self.deadline = global_deadline.min(deadline);
            let result = self.send_inner(frame);
            self.deadline = global_deadline;
            self.complete(result)
        }

        fn send_inner(&mut self, frame: &[u8]) -> Result<(), String> {
            self.ensure_open()?;
            // Upstream byte limits count the complete wire frame, including LF.
            if frame.len() >= MAX_SEND || frame.contains(&b'\n') {
                return Err("invalid or oversized LeseLang request frame".into());
            }
            let mut wire = Vec::with_capacity(frame.len() + 1);
            wire.extend_from_slice(frame);
            wire.push(b'\n');
            let mut offset = 0;
            while offset < wire.len() {
                self.remaining()?;
                self.drain_stderr()?;
                self.drain_stdout()?;
                let input = self
                    .stdin
                    .as_mut()
                    .ok_or_else(|| "LeseLang worker input is closed".to_owned())?;
                let end = wire.len().min(offset + CHUNK);
                match input.write(&wire[offset..end]) {
                    Ok(0) => return Err("LeseLang worker input closed during request".into()),
                    Ok(written) => offset += written,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        self.wait(true, None)?;
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(_) => return Err("could not write LeseLang request frame".into()),
                }
            }
            self.remaining()?;
            Ok(())
        }

        pub(in crate::leselang) fn receive(&mut self) -> Result<Option<Vec<u8>>, String> {
            let result = self.receive_inner();
            self.complete(result)
        }

        fn receive_inner(&mut self) -> Result<Option<Vec<u8>>, String> {
            self.ensure_open()?;
            loop {
                self.remaining()?;
                self.drain_stderr()?;
                if let Some(frame) = self.take_frame()? {
                    self.remaining()?;
                    return Ok(Some(frame));
                }
                if self.stdout_eof {
                    return if self.pending.is_empty() {
                        Ok(None)
                    } else {
                        Err("incomplete LeseLang response frame at EOF".into())
                    };
                }
                self.drain_stdout()?;
                if self.pending.contains(&b'\n') || self.stdout_eof {
                    continue;
                }
                self.wait(false, None)?;
            }
        }

        fn take_frame(&mut self) -> Result<Option<Vec<u8>>, String> {
            let Some(end) = self.pending.iter().position(|byte| *byte == b'\n') else {
                return Ok(None);
            };
            if end >= MAX_RECEIVE {
                return Err("LeseLang response frame exceeds its byte limit".into());
            }
            if end > 0 && self.pending[end - 1] == b'\r' {
                return Err("LeseLang response must use LF framing, not CRLF".into());
            }
            let rest = self.pending.split_off(end + 1);
            let mut frame = std::mem::replace(&mut self.pending, rest);
            frame.pop();
            Ok(Some(frame))
        }

        pub(in crate::leselang) fn finish(&mut self) -> Result<(), String> {
            let result = self.finish_inner();
            self.complete(result)
        }

        fn finish_inner(&mut self) -> Result<(), String> {
            self.ensure_open()?;
            // The official operations protocol keeps stdin open until worker
            // exit. A terminal report must not be replaced by an EOF shutdown.
            if self.receive_inner()?.is_some() {
                return Err("unexpected extra LeseLang response frame".into());
            }
            loop {
                self.remaining()?;
                self.drain_stderr()?;
                // Do not reap the leader while a descendant could still hold a
                // pipe. Until EOF, retaining that child PID prevents reuse of
                // the process-group identifier used by deadline cleanup.
                if !self.stderr_eof {
                    self.wait(false, Some(Duration::from_millis(10)))?;
                    continue;
                }
                if self.observe_exit()? {
                    // WNOWAIT retains the leader's PID while any helpers which
                    // closed their protocol pipes are stopped. A normal or
                    // failed wrapper cannot leave its same-group helpers alive.
                    self.kill_group()?;
                    let status = self.reap()?;
                    self.stdin.take();
                    self.remaining()?;
                    if !status.success() {
                        return Err("LeseLang worker exited unsuccessfully".into());
                    }
                    self.closed = true;
                    return Ok(());
                }
                self.wait(false, Some(Duration::from_millis(10)))?;
            }
        }

        fn ensure_open(&self) -> Result<(), String> {
            if self.closed {
                Err("LeseLang worker transport is closed".into())
            } else {
                self.remaining().map(|_| ())
            }
        }

        fn remaining(&self) -> Result<Duration, String> {
            self.deadline
                .checked_duration_since(Instant::now())
                .filter(|remaining| !remaining.is_zero())
                .ok_or_else(|| "LeseLang worker deadline exceeded".to_owned())
        }

        fn drain_stdout(&mut self) -> Result<(), String> {
            // A complete pending frame belongs to receive; do not accumulate an
            // arbitrary number of unsolicited records while sending a request.
            if self.stdout_eof || self.pending.contains(&b'\n') {
                return Ok(());
            }
            for _ in 0..8 {
                self.remaining()?;
                let room = MAX_RECEIVE - self.pending.len();
                if room == 0 {
                    return Err("LeseLang response frame exceeds its byte limit".into());
                }
                let mut buffer = [0_u8; CHUNK];
                let read = self
                    .stdout
                    .as_mut()
                    .ok_or_else(|| "LeseLang worker output is closed".to_owned())?
                    .read(&mut buffer[..room.min(CHUNK)]);
                match read {
                    Ok(0) => {
                        self.stdout_eof = true;
                        self.stdout.take();
                        return Ok(());
                    }
                    Ok(count) => {
                        self.pending.extend_from_slice(&buffer[..count]);
                        if self.pending.contains(&b'\n') {
                            return Ok(());
                        }
                        if self.pending.len() >= MAX_RECEIVE {
                            return Err("LeseLang response frame exceeds its byte limit".into());
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(_) => return Err("could not read LeseLang response frame".into()),
                }
            }
            Ok(())
        }

        fn drain_stderr(&mut self) -> Result<(), String> {
            if self.stderr_eof {
                return Ok(());
            }
            for _ in 0..8 {
                self.remaining()?;
                let mut buffer = [0_u8; CHUNK];
                let read = self
                    .stderr
                    .as_mut()
                    .ok_or_else(|| "LeseLang worker diagnostic pipe is closed".to_owned())?
                    .read(&mut buffer);
                match read {
                    Ok(0) => {
                        self.stderr_eof = true;
                        self.stderr.take();
                        return Ok(());
                    }
                    Ok(count) => {
                        // Discard bytes, retaining neither user text nor secrets.
                        self.stderr_bytes += count;
                        if self.stderr_bytes > MAX_STDERR {
                            return Err(
                                "LeseLang worker diagnostic output exceeds its byte limit".into()
                            );
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(_) => return Err("could not drain LeseLang worker diagnostics".into()),
                }
            }
            Ok(())
        }

        fn wait(&self, writing: bool, slice: Option<Duration>) -> Result<(), String> {
            loop {
                let mut remaining = self.remaining()?;
                if let Some(slice) = slice {
                    remaining = remaining.min(slice);
                }
                let mut descriptors = Vec::with_capacity(3);
                for pipe in [
                    self.stdout
                        .as_ref()
                        .filter(|_| !self.pending.contains(&b'\n'))
                        .map(AsRawFd::as_raw_fd),
                    self.stderr.as_ref().map(AsRawFd::as_raw_fd),
                ]
                .into_iter()
                .flatten()
                {
                    descriptors.push(libc::pollfd {
                        fd: pipe,
                        events: libc::POLLIN,
                        revents: 0,
                    });
                }
                if writing && let Some(input) = &self.stdin {
                    descriptors.push(libc::pollfd {
                        fd: input.as_raw_fd(),
                        events: libc::POLLOUT,
                        revents: 0,
                    });
                }
                // With no live pipe, periodically check the actual child status.
                if descriptors.is_empty() {
                    remaining = remaining.min(Duration::from_millis(10));
                }
                let millis = remaining
                    .as_millis()
                    .saturating_add(1)
                    .min(i32::MAX as u128) as i32;
                // SAFETY: all descriptors are borrowed from live owned pipes;
                // this vector is exclusively borrowed and valid for poll's call.
                let result = unsafe {
                    libc::poll(
                        descriptors.as_mut_ptr(),
                        descriptors.len() as libc::nfds_t,
                        millis,
                    )
                };
                self.remaining()?;
                if result >= 0 {
                    if descriptors
                        .iter()
                        .any(|pipe| pipe.revents & libc::POLLNVAL != 0)
                    {
                        return Err("invalid LeseLang worker pipe descriptor".into());
                    }
                    return Ok(());
                }
                if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                    return Err("could not poll LeseLang worker pipes".into());
                }
            }
        }

        fn complete<T>(&mut self, result: Result<T, String>) -> Result<T, String> {
            if result.is_err() {
                self.stop();
            }
            result
        }

        fn observe_exit(&mut self) -> Result<bool, String> {
            self.remaining()?;
            // SAFETY: zero initializes all bytes, including the si_pid field
            // which Linux clears when WNOHANG finds no completed child.
            let mut information: libc::siginfo_t = unsafe { std::mem::zeroed() };
            // SAFETY: P_PID selects our owned child, the output pointer is live
            // and writable, and WNOWAIT explicitly leaves that child unreaped.
            let result = unsafe {
                libc::waitid(
                    libc::P_PID,
                    self.child.id() as libc::id_t,
                    &mut information,
                    libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                )
            };
            if result < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    return Ok(false);
                }
                if error.raw_os_error() == Some(libc::ECHILD) {
                    // An external reaper must not leave stale PID authority.
                    // No synthetic exit status is recorded or reported.
                    self.owns_child = false;
                }
                return Err("could not inspect LeseLang worker exit".into());
            }
            // SAFETY: successful Linux waitid with WEXITED initializes the
            // SIGCHLD-layout fields; the zeroed value also permits WNOHANG/0.
            let pid = unsafe { information.si_pid() };
            if pid == 0 {
                Ok(false)
            } else if u32::try_from(pid).ok() == Some(self.child.id()) {
                Ok(true)
            } else {
                Err("LeseLang worker exit observation did not match its child".into())
            }
        }

        fn reap(&mut self) -> Result<ExitStatus, String> {
            loop {
                match self.child.wait() {
                    Ok(status) => {
                        self.status = Some(status);
                        self.owns_child = false;
                        return Ok(status);
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        if error.raw_os_error() == Some(libc::ECHILD) {
                            self.owns_child = false;
                        }
                        return Err("could not reap LeseLang worker".into());
                    }
                }
            }
        }

        fn kill_group(&self) -> Result<(), String> {
            let Some(group) = self.signal_target() else {
                return Err("LeseLang worker process ownership is unavailable".into());
            };
            // SAFETY: this strictly positive child PID remains owned and
            // unreaped, so its separate process-group ID cannot be reused.
            let result = unsafe { libc::kill(-group, libc::SIGKILL) };
            if result == 0 || io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
                Ok(())
            } else {
                Err("could not stop LeseLang worker process group".into())
            }
        }

        fn stop(&mut self) {
            if self.closed {
                return;
            }
            self.closed = true;
            self.stdin.take();
            self.stdout.take();
            self.stderr.take();
            if self.status.is_none() && self.owns_child {
                // The unreaped child owns a new process group. Do not send any
                // signal after reap: its numerical PID/PGID could be reused.
                let _ = self.kill_group();
                let _ = self.child.kill();
                let _ = self.reap();
            }
        }

        fn signal_target(&self) -> Option<i32> {
            if self.status.is_some() || !self.owns_child {
                None
            } else {
                i32::try_from(self.child.id()).ok().filter(|pid| *pid > 0)
            }
        }
    }

    impl Drop for Worker {
        fn drop(&mut self) {
            self.stop();
        }
    }

    fn nonblocking(descriptor: i32) -> Result<(), String> {
        // SAFETY: this descriptor is borrowed from a live child pipe. fcntl
        // changes only its status flags and neither closes nor transfers it.
        let flags = unsafe { libc::fcntl(descriptor, libc::F_GETFL) };
        if flags < 0
            || unsafe { libc::fcntl(descriptor, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
        {
            Err("could not configure nonblocking LeseLang worker pipes".into())
        } else {
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::{
            fs,
            path::PathBuf,
            sync::atomic::{AtomicU64, Ordering},
        };

        static NEXT: AtomicU64 = AtomicU64::new(0);

        struct Fixture {
            directory: PathBuf,
            path: PathBuf,
        }
        impl Fixture {
            fn new(body: &str) -> Self {
                let directory = std::env::temp_dir().join(format!(
                    "suzaku-leselang-transport-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                fs::create_dir(&directory).unwrap();
                fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
                let path = directory.join("worker");
                fs::write(
                    &path,
                    format!(
                        "#!/bin/sh\n[ \"$#\" -eq 1 ] && [ \"$1\" = --serve ] || exit 19\n{body}\n"
                    ),
                )
                .unwrap();
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
                Self { directory, path }
            }
            fn spawn(&self) -> Worker {
                Worker::spawn(&self.path, Duration::from_secs(3)).unwrap()
            }
        }
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.directory);
            }
        }

        #[test]
        fn stream_and_pipe_deliver_the_same_bounded_frames_under_pressure() {
            use std::os::unix::fs::FileTypeExt;
            let fixture = Fixture::new("/bin/head -c 524287 /dev/zero; printf '\\nnext\\n'");
            for stream in [Some(UnixStream::pair().unwrap()), None] {
                let direct = stream.is_some();
                let mut worker = Worker::launch(
                    &fixture.path,
                    Instant::now() + Duration::from_secs(3),
                    &["--serve"],
                    stream,
                )
                .unwrap();
                let kind = worker
                    .stdout
                    .as_ref()
                    .unwrap()
                    .metadata()
                    .unwrap()
                    .file_type();
                assert_eq!(kind.is_socket(), direct);
                assert_eq!(kind.is_fifo(), !direct);
                assert_eq!(worker.receive().unwrap(), Some(vec![0; MAX_RECEIVE - 1]));
                assert_eq!(worker.receive().unwrap(), Some(b"next".to_vec()));
                worker.finish().unwrap();
            }
        }

        #[test]
        fn exchanges_multiple_lf_records_and_confirms_zero_exit() {
            let fixture = Fixture::new("IFS= read -r line\nprintf '%s\\nsecond\\n' \"$line\"");
            let mut worker = fixture.spawn();
            worker.send(b"synthetic request").unwrap();
            assert_eq!(
                worker.receive().unwrap(),
                Some(b"synthetic request".to_vec())
            );
            assert_eq!(worker.receive().unwrap(), Some(b"second".to_vec()));
            worker.finish().unwrap();
            assert!(worker.status.unwrap().success());
            assert!(worker.receive().is_err());
        }

        #[test]
        fn preserves_three_frames_emitted_by_one_atomic_write_until_strict_eof() {
            let fixture = Fixture::new(
                r#"exec /usr/bin/python3 -c 'import os; data = b"first\nsecond\nthird\n"; assert os.write(1, data) == len(data)'"#,
            );
            let mut worker = fixture.spawn();
            for frame in [b"first".as_slice(), b"second", b"third"] {
                assert_eq!(worker.receive().unwrap(), Some(frame.to_vec()));
            }
            assert_eq!(worker.receive().unwrap(), None);
            worker.finish().unwrap();
            assert!(worker.status.unwrap().success());
        }

        #[test]
        fn accepts_exact_request_and_response_byte_limits() {
            let fixture = Fixture::new(
                "IFS= read -r line\n[ \"${#line}\" -eq 131071 ] || exit 18\n/bin/head -c 524287 /dev/zero; printf '\\n'",
            );
            let mut worker = fixture.spawn();
            worker.send(&vec![b'x'; MAX_SEND - 1]).unwrap();
            assert_eq!(worker.receive().unwrap(), Some(vec![0; MAX_RECEIVE - 1]));
            worker.finish().unwrap();
        }

        #[test]
        fn preserves_the_frame_after_an_exact_limit_response() {
            let fixture = Fixture::new("/bin/head -c 524287 /dev/zero; printf '\\nfollowing\\n'");
            let mut worker = fixture.spawn();
            assert_eq!(worker.receive().unwrap(), Some(vec![0; MAX_RECEIVE - 1]));
            assert_eq!(worker.receive().unwrap(), Some(b"following".to_vec()));
            assert_eq!(worker.receive().unwrap(), None);
            worker.finish().unwrap();
            assert!(worker.status.unwrap().success());
        }

        #[test]
        fn worker_does_not_inherit_the_parent_home_environment() {
            let fixture = Fixture::new("[ -z \"${HOME+x}\" ] || exit 17\nprintf 'clean\\n'");
            let mut worker = fixture.spawn();
            assert_eq!(worker.receive().unwrap(), Some(b"clean".to_vec()));
            worker.finish().unwrap();
        }

        #[test]
        fn rejects_relative_or_nonexecutable_paths_and_invalid_deadlines() {
            assert!(Worker::spawn(Path::new("worker"), Duration::from_secs(1)).is_err());
            let fixture = Fixture::new("exit 0");
            assert!(Worker::spawn(&fixture.path, Duration::ZERO).is_err());
            fs::set_permissions(&fixture.path, fs::Permissions::from_mode(0o600)).unwrap();
            assert!(Worker::spawn(&fixture.path, Duration::from_secs(1)).is_err());
        }

        #[test]
        fn rejects_embedded_newlines_and_oversized_requests_before_sending() {
            for input in [
                b"one\ntwo".to_vec(),
                vec![b'x'; MAX_SEND],
                vec![b'x'; MAX_SEND + 1],
            ] {
                let fixture = Fixture::new("IFS= read -r line\nexit 0");
                let mut worker = fixture.spawn();
                assert!(worker.send(&input).is_err());
                assert!(worker.closed);
                assert!(worker.status.is_some());
            }
        }

        #[test]
        fn rejects_partial_frames_and_crlf_instead_of_treating_them_as_eof() {
            for body in ["printf 'partial'", "printf 'record\\r\\n'"] {
                let fixture = Fixture::new(body);
                let mut worker = fixture.spawn();
                assert!(worker.receive().is_err());
                assert!(worker.closed);
            }
        }

        #[test]
        fn bounds_response_and_diagnostic_output_without_echoing_it() {
            for body in [
                "/bin/head -c 524288 /dev/zero; printf '\\n'",
                "/bin/head -c 524289 /dev/zero; printf '\\n'",
                "printf 'private synthetic diagnostic' >&2; /bin/head -c 65537 /dev/zero >&2",
            ] {
                let fixture = Fixture::new(body);
                let mut worker = fixture.spawn();
                // stdout EOF may precede the last diagnostic byte. finish is
                // required to drain diagnostics and confirm the actual exit.
                let error = match worker.receive() {
                    Err(error) => error,
                    Ok(None) => worker.finish().unwrap_err(),
                    Ok(Some(_)) => panic!("oversized output unexpectedly produced a frame"),
                };
                assert!(!error.contains("private synthetic diagnostic"));
                assert!(worker.status.is_some());
            }
        }

        #[test]
        fn interleaved_diagnostics_allow_the_exact_limit_but_reject_one_extra_byte() {
            for extra in [false, true] {
                // Each acknowledgement releases just one new diagnostic chunk.
                // This exercises cumulative accounting across send/receive calls
                // without relying on sleeps or a particular pipe capacity.
                let fixture = Fixture::new(&format!(
                    "n=0\nwhile [ \"$n\" -lt 8 ]; do\n/bin/head -c 8192 /dev/zero >&2\nprintf 'chunk\\n'\nIFS= read -r ack || exit 18\n[ \"$ack\" = ack ] || exit 19\nn=$((n + 1))\ndone\n{}\nprintf 'done\\n'",
                    if extra { "printf x >&2" } else { ":" },
                ));
                let mut worker = fixture.spawn();
                for _ in 0..8 {
                    assert_eq!(worker.receive().unwrap(), Some(b"chunk".to_vec()));
                    worker.send(b"ack").unwrap();
                }
                if extra {
                    // A ready stdout record must never hide diagnostics which
                    // arrive just after the last acknowledgement.
                    let error = match worker.receive() {
                        Err(error) => error,
                        Ok(Some(frame)) => {
                            assert_eq!(frame, b"done".to_vec());
                            worker.finish().unwrap_err()
                        }
                        Ok(None) => worker.finish().unwrap_err(),
                    };
                    assert_eq!(
                        error,
                        "LeseLang worker diagnostic output exceeds its byte limit"
                    );
                    assert_eq!(worker.stderr_bytes, MAX_STDERR + 1);
                    assert!(worker.closed);
                    assert!(worker.status.is_some());
                } else {
                    assert_eq!(worker.receive().unwrap(), Some(b"done".to_vec()));
                    assert_eq!(worker.receive().unwrap(), None);
                    worker.finish().unwrap();
                    assert_eq!(worker.stderr_bytes, MAX_STDERR);
                    assert!(worker.status.unwrap().success());
                }
            }
        }

        #[test]
        fn finish_rejects_extra_records_and_nonzero_exit() {
            for body in ["printf 'extra\\n'", "printf 'sensitive stderr' >&2; exit 7"] {
                let fixture = Fixture::new(body);
                let mut worker = fixture.spawn();
                let error = worker.finish().unwrap_err();
                assert!(!error.contains("sensitive stderr"));
                assert!(worker.status.is_some());
            }
        }

        #[test]
        fn blocked_stdin_cannot_escape_the_total_deadline() {
            let fixture = Fixture::new("/bin/sleep 5");
            let mut worker = Worker::spawn(&fixture.path, Duration::from_millis(150)).unwrap();
            let started = Instant::now();
            assert!(
                worker
                    .send(&vec![b'x'; MAX_SEND - 1])
                    .unwrap_err()
                    .contains("deadline")
            );
            assert!(started.elapsed() < Duration::from_secs(2));
            assert!(worker.status.is_some());
        }

        #[test]
        fn unterminated_output_cannot_escape_the_total_deadline() {
            let fixture = Fixture::new("printf 'partial'; /bin/sleep 5");
            let mut worker = Worker::spawn(&fixture.path, Duration::from_millis(150)).unwrap();
            assert!(worker.receive().unwrap_err().contains("deadline"));
            assert!(worker.status.is_some());
        }

        #[test]
        fn finish_waits_for_real_exit_under_the_same_deadline() {
            let fixture = Fixture::new("exec 1>&- 2>&-; /bin/sleep 5");
            let mut worker = Worker::spawn(&fixture.path, Duration::from_millis(150)).unwrap();
            assert_eq!(worker.receive().unwrap(), None);
            assert!(worker.finish().unwrap_err().contains("deadline"));
            assert!(worker.status.is_some());
        }

        #[test]
        fn descendant_holding_stderr_cannot_bypass_cleanup_or_deadline() {
            let fixture = Fixture::new("/bin/sleep 5 >&2 &\nexit 0");
            let mut worker = Worker::spawn(&fixture.path, Duration::from_millis(150)).unwrap();
            assert_eq!(worker.receive().unwrap(), None);
            assert!(worker.finish().unwrap_err().contains("deadline"));
            // The leader exited successfully before cleanup; retaining its PID
            // until pipe EOF allowed its still-running group to be killed safely.
            assert!(worker.status.unwrap().success());
            assert!(worker.closed);
        }

        #[test]
        fn operations_never_refresh_an_expired_deadline() {
            for operation in 0..3 {
                let fixture = Fixture::new("/bin/sleep 5");
                let mut worker = fixture.spawn();
                worker.deadline = Instant::now();
                let result = match operation {
                    0 => worker.send(b"synthetic"),
                    1 => worker.receive().map(|_| ()),
                    _ => worker.finish(),
                };
                assert!(result.unwrap_err().contains("deadline"));
                assert!(worker.status.is_some());
            }
        }

        #[test]
        fn expired_request_deadline_sends_nothing_and_preserves_global_bound() {
            let fixture =
                Fixture::new("if IFS= read -r line; then printf 'received' > \"$0.received\"; fi");
            let mut worker = fixture.spawn();
            let global = worker.deadline;
            assert!(
                worker
                    .send_before(b"must not be sent", Instant::now())
                    .unwrap_err()
                    .contains("deadline")
            );
            assert_eq!(worker.deadline, global);
            assert!(worker.closed);
            assert!(worker.status.is_some());
            assert!(!fixture.path.with_file_name("worker.received").exists());
        }

        #[test]
        fn blocked_send_uses_request_deadline_without_extending_global_deadline() {
            let fixture = Fixture::new("/bin/sleep 5");
            let mut worker = fixture.spawn();
            let global = worker.deadline;
            let started = Instant::now();
            assert!(
                worker
                    .send_before(
                        &vec![b'x'; MAX_SEND - 1],
                        started + Duration::from_millis(150)
                    )
                    .unwrap_err()
                    .contains("deadline")
            );
            assert!(started.elapsed() < Duration::from_secs(2));
            assert_eq!(worker.deadline, global);
            assert!(worker.status.is_some());
        }

        #[test]
        fn later_request_deadline_cannot_revive_an_expired_global_deadline() {
            let fixture = Fixture::new("/bin/sleep 5");
            let mut worker = fixture.spawn();
            worker.deadline = Instant::now();
            let global = worker.deadline;
            assert!(
                worker
                    .send_before(b"synthetic", global + Duration::from_secs(30))
                    .unwrap_err()
                    .contains("deadline")
            );
            assert_eq!(worker.deadline, global);
            assert!(worker.status.is_some());
        }

        #[test]
        fn successful_request_send_restores_the_original_global_deadline() {
            let fixture = Fixture::new("IFS= read -r line\nprintf '%s\\n' \"$line\"");
            let mut worker = fixture.spawn();
            let global = worker.deadline;
            worker
                .send_before(b"synthetic", Instant::now() + Duration::from_secs(1))
                .unwrap();
            assert_eq!(worker.deadline, global);
            assert_eq!(worker.receive().unwrap(), Some(b"synthetic".to_vec()));
            worker.finish().unwrap();
        }

        #[test]
        fn finish_keeps_stdin_open_until_the_worker_exits() {
            // Noninteractive shells replace asynchronous stdin with /dev/null
            // before redirections. Pin the actual protocol pipe on fd 3 first.
            let fixture = Fixture::new(
                "exec 3<&0\n(if ! IFS= read -r extra; then printf 'early EOF' > \"$0.eof\"; fi) <&3 &\nobserver=$!\nprintf 'report\\n'\n/bin/sleep 0.05\nkill \"$observer\" 2>/dev/null || :\nwait \"$observer\" 2>/dev/null || :\nexit 0",
            );
            let mut worker = fixture.spawn();
            assert_eq!(worker.receive().unwrap(), Some(b"report".to_vec()));
            worker.finish().unwrap();
            assert!(!fixture.path.with_file_name("worker.eof").exists());
        }

        #[test]
        fn failed_worker_cannot_leave_a_helper_which_closed_protocol_pipes() {
            let fixture =
                Fixture::new("/bin/sleep 5 >/dev/null 2>&1 &\nprintf '%s\\n' \"$!\"\nexit 7");
            let mut worker = fixture.spawn();
            let reply = worker.receive().unwrap().unwrap();
            let helper: u32 = std::str::from_utf8(&reply).unwrap().parse().unwrap();
            assert!(worker.finish().unwrap_err().contains("unsuccessfully"));
            assert_eq!(worker.status.unwrap().code(), Some(7));
            assert_eq!(worker.signal_target(), None);
            assert_helper_stopped(helper);
        }

        #[test]
        fn successful_worker_also_cleans_helpers_before_reaping_its_leader() {
            let fixture =
                Fixture::new("/bin/sleep 5 >/dev/null 2>&1 &\nprintf '%s\\n' \"$!\"\nexit 0");
            let mut worker = fixture.spawn();
            let reply = worker.receive().unwrap().unwrap();
            let helper: u32 = std::str::from_utf8(&reply).unwrap().parse().unwrap();
            worker.finish().unwrap();
            assert_eq!(worker.status.unwrap().code(), Some(0));
            assert_eq!(worker.signal_target(), None);
            assert_helper_stopped(helper);
        }

        #[test]
        fn helper_exit_rechecks_a_disappearing_proc_entry() {
            let mut readings = [
                Err(io::Error::from_raw_os_error(libc::ESRCH)),
                Ok("42 (test helper) S 1".to_owned()),
                Err(io::Error::from_raw_os_error(libc::ENOENT)),
            ]
            .into_iter();
            wait_for_helper_exit(|| readings.next().unwrap());
            assert_eq!(readings.len(), 0);
        }

        fn assert_helper_stopped(pid: u32) {
            let path = format!("/proc/{pid}/stat");
            wait_for_helper_exit(|| fs::read_to_string(&path));
        }

        fn wait_for_helper_exit(mut read_stat: impl FnMut() -> io::Result<String>) {
            let until = Instant::now() + Duration::from_secs(1);
            loop {
                match read_stat() {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => return,
                    // The helper can exit between opening stat and reading it.
                    // Reopen within the same deadline to confirm it stopped.
                    Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {}
                    Ok(stat) => {
                        // proc's comm field may contain spaces or parentheses;
                        // the state follows its final closing parenthesis.
                        let state = stat.rsplit_once(") ").unwrap().1.as_bytes()[0];
                        if matches!(state, b'Z' | b'X' | b'x') {
                            return;
                        }
                    }
                    Err(error) => panic!("could not inspect synthetic helper: {error}"),
                }
                assert!(Instant::now() < until, "synthetic helper remained running");
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        #[test]
        fn drop_kills_and_reaps_an_unfinished_child() {
            let fixture = Fixture::new("/bin/sleep 5");
            let worker = fixture.spawn();
            let pid = worker.child.id() as i32;
            drop(worker);
            let mut status = 0;
            // SAFETY: waitpid only inspects this test's former child and writes
            // to a valid local integer. Drop must already have reaped it.
            assert_eq!(
                unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) },
                -1
            );
            assert_eq!(
                io::Error::last_os_error().raw_os_error(),
                Some(libc::ECHILD)
            );
        }

        #[test]
        fn reaped_children_cannot_be_signal_targets_during_late_cleanup() {
            let fixture = Fixture::new("exit 0");
            let mut worker = fixture.spawn();
            assert!(worker.signal_target().is_some());
            worker.finish().unwrap();
            let status = worker.status;
            assert!(status.unwrap().success());
            assert_eq!(worker.signal_target(), None);
            // Exercise the cleanup branch rather than merely the closed guard:
            // a recorded reap must never regain process-group signal authority.
            worker.closed = false;
            worker.stop();
            assert_eq!(worker.status, status);
            assert_eq!(worker.signal_target(), None);
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) use linux::Worker;

#[cfg(not(target_os = "linux"))]
pub(super) struct Worker;

#[cfg(not(target_os = "linux"))]
impl Worker {
    pub(super) fn start(
        _: &std::path::Path,
        _: std::time::Instant,
        _: Mode,
    ) -> Result<Self, String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
    pub(super) fn ensure_idle(&mut self) -> Result<(), String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
    pub(super) fn send(&mut self, _: &[u8]) -> Result<(), String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
    pub(super) fn send_before(&mut self, _: &[u8], _: std::time::Instant) -> Result<(), String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
    pub(super) fn receive(&mut self) -> Result<Option<Vec<u8>>, String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
    pub(super) fn finish(&mut self) -> Result<(), String> {
        Err("LeseLang worker transport is unsupported on this platform".into())
    }
}
