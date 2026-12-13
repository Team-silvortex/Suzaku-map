//! Numeric timing markers for the isolated Linux candidate benchmark.
//! The host, panel and Python driver must read the same monotonic clock.
use super::NativeComposition;
use std::sync::OnceLock;

pub fn now() -> Option<u64> {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    if !ENABLED.get_or_init(|| {
        std::env::var("SUZAKU_APP_QA").as_deref() == Ok("1")
            && std::env::var("SUZAKU_APP_QA_SUITE").as_deref() == Ok("latency")
            && std::env::var("SUZAKU_PANEL_TEST_FRAME_LOG").as_deref() == Ok("1")
    }) {
        return None;
    }
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: ts is writable for the call and CLOCK_MONOTONIC needs no other input.
    (unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) } == 0)
        .then(|| ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64)
}

pub(crate) fn engine(start: u64, end: u64) {
    let elapsed = end.saturating_sub(start);
    eprintln!("Suzaku latency: {{\"stage\":\"engine\",\"ns\":{end},\"elapsed_ns\":{elapsed}}}");
}

pub fn frame(stage: &'static str, timestamp: Option<u64>, frame: &NativeComposition) {
    if let Some(ns) = timestamp
        && frame.visible()
    {
        eprintln!(
            "Suzaku latency: {{\"stage\":\"{stage}\",\"ns\":{ns},\"context\":{},\"revision\":{}}}",
            frame.context, frame.revision
        );
    }
}
