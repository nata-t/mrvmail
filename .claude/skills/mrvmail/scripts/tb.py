#!/usr/bin/env python3
"""Thunderbird repository helpers (TB/ = ../thunderbird-desktop, or MRV_TB_DIR).

  tb.py refs N         TB files and tests cited by phase N, with existence check
  tb.py map TERM       rows of plan/foundations/10-thunderbird-map.md mentioning TERM
  tb.py find TERM      where TERM appears in TB source (tests, l10n, third_party excluded)
  tb.py tests TERM     TB test files mentioning TERM (scenarios to port)
"""

import re
import shutil
import subprocess
import sys
from collections import Counter

from common import FOUNDATIONS, TB, TB_PATH_RE, phase_file, section, tb_path_exists

SOURCE_GLOBS = ["*.cpp", "*.h", "*.mjs", "*.js", "*.rs", "*.idl", "*.css"]
EXCLUDE = ["third_party", "locales", "l10n", "test", "tests", "obj-*"]


def refs(num):
    text = phase_file(num).read_text()
    table = section(text, "## Thunderbird reference files")
    print(f"Thunderbird files cited by phase {num} (open and read each one):")
    for ref in sorted(set(TB_PATH_RE.findall(table))):
        print(f"  {'ok ' if tb_path_exists(ref) else 'MISSING'} {ref}")
    ported = re.search(r"\*\*Thunderbird tests to port:\*\*(.*)", table)
    print("\nTests to port:" + (ported.group(1) if ported else " (none listed)"))
    others = sorted(set(TB_PATH_RE.findall(text)) - set(TB_PATH_RE.findall(table)))
    if others:
        print("\nAlso cited inside steps:")
        for ref in others:
            print(f"  {'ok ' if tb_path_exists(ref) else 'MISSING'} {ref}")


def map_rows(term):
    text = (FOUNDATIONS / "10-thunderbird-map.md").read_text()
    hits = [l for l in text.splitlines() if term.lower() in l.lower()]
    print("\n".join(hits) if hits else f"'{term}' not in the Thunderbird map; try: tb.py find {term}")


def grep(term, tests_only):
    if shutil.which("rg"):
        cmd = ["rg", "-l", "-i", "--", term, str(TB)]
        if tests_only:
            cmd[1:1] = ["-g", "**/test/**", "-g", "**/tests/**"]
        else:
            cmd[1:1] = sum([["-g", g] for g in SOURCE_GLOBS], []) + sum([["-g", f"!**/{e}/**"] for e in EXCLUDE], [])
    else:
        cmd = ["grep", "-rli", "--", term, str(TB)]
    out = subprocess.run(cmd, capture_output=True, text=True).stdout.splitlines()
    files = [p.replace(str(TB) + "/", "TB/") for p in out]
    is_test = lambda f: "/test/" in f or "/tests/" in f
    return [f for f in files if is_test(f) == tests_only]


def find(term, tests_only=False):
    files = grep(term, tests_only)
    if not files:
        print(f"No matches for '{term}' in {TB}")
        return
    dirs = Counter("/".join(f.split("/")[:4]) for f in files)
    print(f"{len(files)} file(s). By folder:")
    for folder, count in dirs.most_common(12):
        print(f"  {count:4}  {folder}")
    print("\nFiles:")
    for f in files[:40]:
        print(f"  {f}")
    if len(files) > 40:
        print(f"  … {len(files) - 40} more")


def main(args):
    if not TB.exists():
        sys.exit(f"Thunderbird repo not found at {TB}. Clone it there or set MRV_TB_DIR.")
    if len(args) < 2:
        sys.exit(__doc__)
    cmd, term = args[0], " ".join(args[1:])
    actions = {"refs": refs, "map": map_rows, "find": find, "tests": lambda t: find(t, True)}
    if cmd not in actions:
        sys.exit(__doc__)
    actions[cmd](term)


if __name__ == "__main__":
    main(sys.argv[1:])
