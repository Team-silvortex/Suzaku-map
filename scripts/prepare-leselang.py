#!/usr/bin/env python3
"""Build and test Suzaku's pinned Linux worker from an existing LeseLang clone.

Only Git objects are read. No checkout, fetch, installation or global Cargo
changes. The worker and upstream schema each use their own locked workspace.
"""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile


SCRIPTS = Path(__file__).resolve().parent
PIN = json.loads((SCRIPTS / "leselang-worker.json").read_bytes())
WORKER = "leselang-agent-worker"
OUTPUT = SCRIPTS.parent / "target/leselang" / PIN["project_version"]


def require(ok, reason):
    if not ok:
        raise SystemExit(reason)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


@contextmanager
def source_export():
    # The registered host depends on path crates outside its Cargo workspace.
    # Their absolute locations affect crate IDs even with --remap-path-prefix.
    # Claim a predictable path exclusively. Never clean another build's tree.
    root = OUTPUT.parent / (".building-" + PIN["source_revision"])
    try:
        root.mkdir(parents=True, mode=0o700)
    except FileExistsError:
        raise SystemExit(f"Build directory already in use. Preserved {root}") from None
    try:
        yield root
    finally:
        shutil.rmtree(root)


def prepare_sources(checkout, root):
    revision = PIN["source_revision"]
    registration = PIN["registration_revision"]
    git = ["git", "-C", checkout]
    env = {"PATH": os.defpath, "GIT_NO_REPLACE_OBJECTS": "1", "GIT_NO_LAZY_FETCH": "1",
           "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull}
    recorded = subprocess.check_output([*git, "show", f"{registration}:project/version.json"],
                                       env=env, timeout=30)
    keys = ("schema_version", "project_version", "source_revision")
    require(json.loads(recorded) == {key: PIN[key] for key in keys}, "Lese registration mismatch")
    archive = root / "source.tar"
    subprocess.run([*git, "archive", "--format=tar", "-o", archive, revision],
                   check=True, env=env, timeout=60)
    source = root / "source"
    with tarfile.open(archive) as files:
        files.extractall(source, filter="data")
    require(digest(source / "hosts/registered/Cargo.lock") == PIN["registered_lock_sha256"],
            "Unexpected worker lockfile")
    require(digest(source / "packages/rust/Cargo.lock") == PIN["schema_lock_sha256"],
            "Unexpected schema lockfile")
    return source


def build(root, source):
    # Resolve an already installed toolchain, leaving project and user defaults alone.
    toolchain = PIN["rust_toolchain"]
    cargo = Path(subprocess.check_output(
        ["rustup", "which", "--toolchain", toolchain, "cargo"], text=True,
        env={**os.environ, "RUSTUP_AUTO_INSTALL": "0"}, timeout=20,
    ).strip())
    target = root / "build"
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
    env = {
        "HOME": str(root), "PATH": f"{cargo.parent}{os.pathsep}{os.defpath}", "LANG": "C.UTF-8",
        "CARGO_HOME": str(cargo_home),
        "CARGO_TARGET_DIR": str(target), "CARGO_BUILD_JOBS": "2", "CARGO_NET_OFFLINE": "true",
        "CARGO_ENCODED_RUSTFLAGS": "\x1f".join([f"--remap-path-prefix={source}=/leselang",
                                              f"--remap-path-prefix={cargo_home}=/cargo"]),
    }
    command = [cargo, "build", "--locked", "--offline", "--profile", "lean"]
    subprocess.run([*command, "--manifest-path", source / "hosts/registered/Cargo.toml", "--bin", WORKER],
                   cwd=root, env=env, check=True, timeout=600)
    # This one example is added to the temporary SDK export after the worker build.
    example = source / "packages/rust/schema/examples/suzaku_catalog.rs"
    example.parent.mkdir(exist_ok=True)
    require(not example.exists(), "Unexpected upstream example collision")
    shutil.copyfile(SCRIPTS / "fixtures/suzaku_catalog.rs", example)
    subprocess.run([*command, "--manifest-path", source / "packages/rust/schema/Cargo.toml",
                    "--example", "suzaku_catalog"], cwd=root, env=env, check=True, timeout=600)
    return target / "lean" / WORKER, target / "lean/examples/suzaku_catalog"


def check_interfaces(root, worker, checker, tool, env):
    def call(*args):
        return subprocess.check_output([tool, "leselang", *args], cwd=root, timeout=15, env=env,
                                       stdin=subprocess.DEVNULL)

    program = root / "generated.lese"
    for target, count in [("local", 10), ("native", 8), ("settings", 2), ("keyboard", 1)]:
        data = b"".join(call(command, "--target", target)
                        for command in ("interface", "describe", "tasks"))
        cases = subprocess.check_output([checker], cwd=root, input=data, env=env, timeout=15)
        tasks = [json.loads(line) for line in cases.splitlines()]
        require(len(tasks) == count, "Unexpected task count")
        if target != "native":
            flags = ["--worker", worker, "--allow", "suzaku.read", "--target", target]
            if target == "local":
                flags.extend(["--language", "en", "--text", "hel"])
            for name, source in tasks:
                program.write_text(source, encoding="utf-8")
                script = json.loads(call("run", program, *flags))
                fixed = json.loads(call("invoke", name, *flags))
                require(script["evaluator"]["result"] == fixed["result"]
                        and script["effects"] == fixed["effects"], "Task result mismatch")
        print(f"Upstream interface verified for {target} ({count} tasks)", flush=True)


def check_nesting(root, source, worker, tool, env):
    # Substitute only equivalent scalar signatures. Keep each upstream function
    # body and its grouping intact, including the cases that must never run.
    vectors = source / "fixtures/application-operations/scalar-nesting-v2.json"
    cases = json.loads(vectors.read_bytes())["cases"]
    require(len(cases) == 10, "Unexpected scalar nesting fixture count")
    program = root / "nesting.lese"
    for case in cases:
        text = case["source"].replace("meter.read(", "suzaku.revision(")
        text = text.replace("meter.field(", "suzaku.candidates.weight_at(")
        program.write_text(text, encoding="utf-8")
        result = subprocess.run(
            [tool, "leselang", "run", program, "--worker", worker, "--compile-diagnostics", "v2",
             "--allow", "suzaku.read", "--language", "en", "--text", "hel"],
            cwd=root, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=15,
        )
        if "diagnostic" in case:
            detail = case["diagnostic"]
            code = ("control_" + detail["reason"]) if "reason" in detail else detail["code"]
            require(result.returncode == 1 and not result.stdout and
                    json.loads(result.stderr) == {"ok": False, "error": "leselang_" + code},
                    "Incorrect compiler rejection")
        else:
            require(result.returncode == 0 and not result.stderr
                    and json.loads(result.stdout)["effects"] == case["effects"],
                    "Incorrect grouped read count")
    print(f"Verified {len(cases)} upstream scalar nesting cases", flush=True)


def stage(worker):
    output = OUTPUT
    receipt = {**PIN, "worker_sha256": digest(worker)}
    receipt_name = "build.json"
    encoded = (json.dumps(receipt, indent=2) + "\n").encode("utf-8")
    if os.path.lexists(output):
        require(not output.is_symlink() and output.is_dir()
                and {p.name for p in output.iterdir()} == {WORKER, receipt_name}
                and all(p.is_file() and not p.is_symlink() for p in output.iterdir())
                and (output / receipt_name).stat().st_size == len(encoded)
                and (output / receipt_name).read_bytes() == encoded
                and (output / WORKER).stat().st_size == worker.stat().st_size
                and digest(output / WORKER) == receipt["worker_sha256"]
                and os.access(output / WORKER, os.X_OK),
                "Existing worker directory differs. Preserved all existing files.")
    else:
        output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
            staged = Path(scratch) / "verified"
            staged.mkdir()
            shutil.copyfile(worker, staged / WORKER)
            (staged / WORKER).chmod(0o755)
            (staged / receipt_name).write_bytes(encoded)
            require(digest(staged / WORKER) == receipt["worker_sha256"], "Worker copy mismatch")
            staged.rename(output)
    print(output / WORKER)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checkout", type=Path, required=True, help="local LeseLang clone with both revisions")
    parser.add_argument("--tool", type=Path, required=True, help="trusted suzaku_tool executable")
    parser.add_argument("--check-only", action="store_true", help="discard the temporary build after testing")
    args = parser.parse_args()
    require(sys.platform == "linux", "The worker integration requires Linux")
    tool = args.tool.resolve(strict=True)
    require(tool.is_file() and os.access(tool, os.X_OK), "Expected an executable suzaku_tool")
    with tempfile.TemporaryDirectory(prefix="suzaku-leselang-") as scratch, source_export() as export:
        root = Path(scratch)
        source = prepare_sources(args.checkout.resolve(strict=True), export)
        worker, checker = build(root, source)
        env = {"HOME": str(root), "PATH": os.defpath, "LANG": "C.UTF-8", "TMPDIR": str(root)}
        subprocess.run([sys.executable, "-B", SCRIPTS / "test-leselang-integration.py",
                        "--tool", tool, "--worker", worker], cwd=root, env=env,
                       stdin=subprocess.DEVNULL, check=True, timeout=600)
        check_interfaces(root, worker, checker, tool, env)
        check_nesting(root, source, worker, tool, env)
        if not args.check_only:
            stage(worker)


if __name__ == "__main__":
    main()
