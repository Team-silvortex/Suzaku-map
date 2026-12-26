#!/usr/bin/python3 -I
"""Fixed entry point for the synthetic worker fixtures in leselang_worker.rs."""
from pathlib import Path
from runpy import run_path

# Each test owns a private directory with a link to this executable and a
# Python fixture. Keep argv and the environment supplied by the real host.
entry = Path(__file__)
if not entry.is_symlink() or entry.name != "worker":
    raise SystemExit("Run the leselang_worker integration test")
run_path(str(entry.with_suffix(".py")), run_name="__main__")
