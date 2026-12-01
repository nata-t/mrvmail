#!/usr/bin/env python3
"""Check a phase learning site against plan/foundations/08-learning-sites.md.

  check_learn.py N     checks learn/phase-NN (structure, planned pages,
                       SUMMARY links, include anchors, hub entry), then
                       builds it with mdbook if mdbook is installed
"""

import re
import shutil
import subprocess
import sys

from common import LEARN, ROOT, phase_file, section

FIXED_PAGES = ["SUMMARY.md", "00-overview.md", "01-run-it.md", "02-architecture.md",
               "03-thunderbird.md", "05-data-model.md", "06-design.md", "07-tests.md",
               "08-decisions.md", "09-glossary.md", "10-next.md"]
INCLUDE_RE = re.compile(r"\{\{#include\s+([^:}\s]+)(?::([A-Za-z0-9_]+))?\s*\}\}")


def planned_pages(num):
    text = phase_file(num).read_text()
    return re.findall(r"`(04-walkthrough/[^`]+\.md)`", section(text, "## Learning site pages"))


def check_structure(site, num):
    src, problems = site / "src", []
    if not (site / "book.toml").exists():
        problems.append("book.toml missing")
    problems += [f"missing page src/{p}" for p in FIXED_PAGES if not (src / p).exists()]
    problems += [f"planned page missing: src/{p}" for p in planned_pages(num) if not (src / p).exists()]
    return problems


def check_summary(site):
    summary = site / "src" / "SUMMARY.md"
    if not summary.exists():
        return []
    links = re.findall(r"\]\(([^)]+\.md)\)", summary.read_text())
    return [f"SUMMARY links to missing {l}" for l in links if not (site / "src" / l).exists()]


def check_includes(site):
    problems = []
    for page in (site / "src").rglob("*.md"):
        for target, anchor in INCLUDE_RE.findall(page.read_text()):
            problems += check_include(page, target, anchor)
    return problems


def check_include(page, target, anchor):
    src = (page.parent / target).resolve()
    rel = page.relative_to(ROOT)
    if not src.exists():
        return [f"{rel}: include target missing {target}"]
    if anchor and f"ANCHOR: {anchor}" not in src.read_text(errors="replace"):
        return [f"{rel}: anchor '{anchor}' not found in {target}"]
    return []


def check_hub(num):
    phases = LEARN / "hub" / "src" / "phases.md"
    if not phases.exists():
        return ["hub missing: learn/hub/src/phases.md"]
    tag = f"phase-{str(num).zfill(2)}/"
    return [] if tag in phases.read_text() else [f"hub phases.md has no link to {tag}index.html"]


def build(site, num):
    if not shutil.which("mdbook"):
        return ["mdbook not installed: structure checked, site not built (just setup installs it)"]
    dest = LEARN / "site" / f"phase-{str(num).zfill(2)}"
    run = subprocess.run(["mdbook", "build", str(site), "--dest-dir", str(dest)], capture_output=True, text=True)
    return [] if run.returncode == 0 else [f"mdbook build failed:\n{run.stderr[-1500:]}"]


def main(num):
    if not phase_file(num):
        sys.exit(f"No phase file for phase {num}")
    site = LEARN / f"phase-{str(num).zfill(2)}"
    if not site.exists():
        print(f"{site.relative_to(ROOT)} does not exist yet. Pages to create:")
        for page in FIXED_PAGES + planned_pages(num):
            print(f"  src/{page}")
        return 1
    problems = (check_structure(site, num) + check_summary(site) + check_includes(site)
                + check_hub(num) + build(site, num))
    for problem in problems:
        print(problem)
    print(f"\n{len(problems)} problem(s).")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]) if len(sys.argv) > 1 else "usage: check_learn.py N")
