# SPDX-License-Identifier: AGPL-3.0-only
"""Enforce the physical-line ceiling for tracked Rust, Flutter and native source files."""

from pathlib import Path
import subprocess

MAX_LINES = 500
ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    result = subprocess.run(
        ["git", "ls-files", "-z", "--", "core", "apps/flutter", "inference"],
        cwd=ROOT,
        check=True,
        stdout=subprocess.PIPE,
    )
    paths = [
        ROOT / path.decode("utf-8")
        for path in result.stdout.split(b"\0")
        if path.endswith((b".rs", b".dart", b".c", b".cpp", b".h", b".hpp"))
    ]
    failed = False
    for path in paths:
        count = len(path.read_bytes().splitlines())
        if count > MAX_LINES:
            print(f"{path.relative_to(ROOT)}: {count} lines (limit {MAX_LINES})")
            failed = True
    print(f"Checked {len(paths)} tracked source files")
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
