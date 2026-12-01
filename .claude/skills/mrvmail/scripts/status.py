#!/usr/bin/env python3
"""Plan progress.

  status.py            one line per phase + the current phase
  status.py N          detail for phase N: open pre-phase items, next steps,
                       open questions for that phase, done criteria left
"""

import re
import subprocess
import sys

from common import PLAN, ROOT, all_phase_files, checkboxes, phase_file, phase_number, readme_status, steps


def overview():
    status = readme_status()
    current = None
    print(f"{'Phase':<6}{'Status':<8}{'Steps':<10}Name")
    for path in all_phase_files():
        num = phase_number(path)
        text = path.read_text()
        st = steps(text)
        done = sum(1 for s in st if s[0])
        mark = status.get(num, "?")
        title = text.splitlines()[0].replace("# ", "")
        print(f"{num:<6}{mark:<8}{f'{done}/{len(st)}':<10}{title}")
        if current is None and mark != "✅":
            current = num
    print(f"\nCurrent phase: {current or 'all done'}")
    print_git()


def print_git():
    if not (ROOT / ".git").exists():
        print("Git: repository not initialized yet (Phase 1.1.1 does it).")
        return
    log = subprocess.run(["git", "-C", str(ROOT), "log", "--oneline", "-5"], capture_output=True, text=True)
    dirty = subprocess.run(["git", "-C", str(ROOT), "status", "--short"], capture_output=True, text=True)
    print("Last commits:\n" + (log.stdout or "  (none)"))
    print(f"Uncommitted files: {len(dirty.stdout.splitlines())}")


def open_questions(num):
    text = (PLAN / "OPEN-QUESTIONS.md").read_text()
    out, keep = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            keep = phase_in_heading(line, int(re.sub(r"\D", "", num) or 0))
        elif keep and line.startswith("- [ ]"):
            out.append(line[len("- [ ] "):])
    return out


def phase_in_heading(heading, num):
    nums = [int(n) for n in re.findall(r"\d+", heading)]
    if len(nums) >= 2:
        return nums[0] <= num <= nums[1]
    return bool(nums) and nums[0] == num


def detail(num):
    path = phase_file(num)
    if not path:
        sys.exit(f"No phase file for phase {num}")
    text = path.read_text()
    print(f"File: {path.relative_to(ROOT)}\n")
    pre = [t for d, t in checkboxes(text, "## Pre-phase checklist") if not d]
    print_list("Open pre-phase items", pre)
    print_list("Open user questions (plan/OPEN-QUESTIONS.md)", open_questions(num))
    todo = [f"{i}  {t}" for d, i, t in steps(text) if not d]
    print_list(f"Steps left ({len(todo)})", todo[:15] + (["…"] if len(todo) > 15 else []))
    left = [t for d, t in checkboxes(text, "## Done criteria") if not d]
    print_list("Done criteria left", left)


def print_list(title, items):
    print(f"{title}:")
    for item in items or ["(none)"]:
        print(f"  - {item}")
    print()


if __name__ == "__main__":
    detail(sys.argv[1]) if len(sys.argv) > 1 else overview()
