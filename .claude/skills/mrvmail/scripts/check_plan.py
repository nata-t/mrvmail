#!/usr/bin/env python3
"""Check the plan itself. Exit 1 if any problem is found.

  check_plan.py        all phase files
  check_plan.py N ...  only those phases

Checks: required headings in order, design surfaces exist, TB paths exist,
prev/next links resolve, migrations are PPNN-named and unique, decision
numbers are in the decisions log, every non-commit step has a **Check:**.
"""

import re
import sys

from common import (FOUNDATIONS, PLAN, REQUIRED_HEADINGS, TB, TB_PATH_RE, all_phase_files,
                    phase_file, phase_number, section, tb_path_exists)

SURFACES = set(re.findall(r"^\| `([a-z0-9-]+)`", (FOUNDATIONS / "12-design-surfaces.md").read_text(), re.M))
DECISIONS = set(re.findall(r"^\| (\d{4}) \|", (PLAN / "decisions" / "README.md").read_text(), re.M))


def check_headings(text):
    problems, last = [], -1
    for heading in REQUIRED_HEADINGS:
        pos = text.find("\n" + heading + "\n")
        if pos < 0:
            problems.append(f"missing heading '{heading}'")
        elif pos < last:
            problems.append(f"heading out of order '{heading}'")
        else:
            last = pos
    return problems


def check_surfaces(text):
    used = set()
    for line in re.findall(r"\*\*Design refs:\*\*.*", text):
        used |= set(re.findall(r"`([a-z0-9-]+)`", line))
    table = section(text, "## Notion Mail design reference")
    used |= set(re.findall(r"^\| `([a-z0-9-]+)`", table, re.M))
    return [f"unknown surface '{s}'" for s in sorted(used - SURFACES)]


def check_tb(text):
    if not TB.exists():
        return [f"Thunderbird repo not found at {TB} (set MRV_TB_DIR)"]
    refs = sorted(set(TB_PATH_RE.findall(text)))
    return [f"TB path missing: {r}" for r in refs if not tb_path_exists(r)]


def check_links(path, text):
    links = re.findall(r"\]\((phase-[^)#]+\.md)", text.splitlines()[2] if len(text.splitlines()) > 2 else "")
    return [f"header link missing: {l}" for l in links if not (path.parent / l).exists()]


def check_migrations(path, text):
    num = phase_number(path).zfill(2)
    names = set(re.findall(r"migrations/(\d{4})_[a-z0-9_]+\.sql", text))
    return [f"migration {n} not numbered for phase {num}" for n in names if not n.startswith(num)]


def check_decisions(text):
    nums = set(re.findall(r"decisions/(\d{4})-", text)) | set(re.findall(r"[Dd]ecision (\d{4})", text))
    return [f"decision {n} not in decisions/README.md log" for n in sorted(nums - DECISIONS)]


def check_step_checks(text):
    body = section(text, "## Sub-phases and steps")
    blocks = re.split(r"\n(?=\s*- \[[ x]\] \*\*\d)", body)
    bad = []
    for block in blocks[1:]:
        sid = re.search(r"\*\*(\d+[a-z]?\.\d+[a-z]?\.\d+[a-z]?)", block)
        if sid and "**Check:**" not in block and "commit" not in block[:120].lower():
            bad.append(sid.group(1))
    return [f"steps without **Check:**: {', '.join(bad)}"] if bad else []


def check_file(path):
    text = path.read_text()
    return (check_headings(text) + check_surfaces(text) + check_tb(text) + check_links(path, text)
            + check_migrations(path, text) + check_decisions(text) + check_step_checks(text))


def main(args):
    files = [phase_file(a) for a in args] if args else all_phase_files()
    total = 0
    for path in filter(None, files):
        for problem in check_file(path):
            print(f"{path.name}: {problem}")
            total += 1
    print(f"\n{len(files)} phase file(s) checked, {total} problem(s).")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
