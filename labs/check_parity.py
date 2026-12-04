"""Run both public lab demos and check that the visible outputs agree."""
from difflib import unified_diff
from pathlib import Path
from subprocess import check_output
import sys

ROOT = Path(__file__).resolve().parents[1]


def run(*args):
    return check_output(args, cwd=ROOT, text=True).splitlines(keepends=True)


if __name__ == "__main__":
    python = run(sys.executable, "labs/architecture.py")
    rust = run("cargo", "run", "--quiet", "--locked", "--manifest-path", "labs/rust/Cargo.toml")
    if python != rust:
        sys.stderr.writelines(unified_diff(python, rust, fromfile="Python", tofile="Rust"))
        sys.exit(1)
    print(f"Python and Rust lab demos agree ({len(python)} output lines).")
