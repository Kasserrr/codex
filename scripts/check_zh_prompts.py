#!/usr/bin/env python3
"""Check that docs/zh/prompts mirrors match the English prompts they translate.

Each mirror starts with a marker that records the git blob ID of its source:

    <!-- zh-mirror source=<path> blob=<id> -->

Exits non-zero and lists the mirrors whose source changed or no longer exists.
After updating a translation, run with --stamp <source path> to refresh its marker.
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MIRROR = ROOT / "docs" / "zh" / "prompts"
MARKER = re.compile(r"\A<!-- zh-mirror source=(\S+) blob=([0-9a-f]+) -->\n\n")


def blob_id(source: str) -> str:
    return subprocess.check_output(
        ["git", "hash-object", "--", source], cwd=ROOT, text=True
    ).strip()


def stamp(source: str) -> None:
    path = MIRROR / source
    body = MARKER.sub("", path.read_text(encoding="utf-8"))
    marker = f"<!-- zh-mirror source={source} blob={blob_id(source)} -->\n\n"
    path.write_text(marker + body, encoding="utf-8")


def check() -> int:
    problems = []
    count = 0
    for path in sorted(MIRROR.rglob("*.md")):
        source = path.relative_to(MIRROR).as_posix()
        if source == "README.md":
            continue
        count += 1
        match = MARKER.match(path.read_text(encoding="utf-8"))
        if not (ROOT / source).is_file():
            problems.append(f"source removed: {source}")
        elif match is None or match[1] != source:
            problems.append(f"missing marker: {source}")
        elif match[2] != blob_id(source):
            problems.append(f"outdated: {source}")
    print("\n".join(problems) or f"{count} mirrors are up to date")
    return 1 if problems else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stamp", nargs="+", metavar="SOURCE", default=[])
    args = parser.parse_args()
    for source in args.stamp:
        stamp(source)
    return check()


if __name__ == "__main__":
    sys.exit(main())
