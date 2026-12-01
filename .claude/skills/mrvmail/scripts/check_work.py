#!/usr/bin/env python3
"""Check written code against the plan's rules. Exit 1 on any problem.

  check_work.py        rules over apps/, crates/, tools/
  check_work.py N      also: for phase N, every ticked step's repo paths exist

This is a fast safety net. The real gates are `just lint`, `just sizes` and
`just test` once Phase 1 has built them; run those too when they exist.
"""

import re
import sys

from common import ROOT, phase_file, steps

SRC_DIRS = ["apps", "crates", "tools"]
SKIP_PARTS = {"node_modules", "target", "dist", ".git", "primitives", "fuzz"}
ALLOWLIST = ROOT / "tools" / "check-file-sizes" / "allowlist.txt"
REPO_PATH_RE = re.compile(r"`((?:apps|crates|tools|learn|design|bench|docs)/[^`*<>{} ]+)`")
FORBIDDEN_SHARED = re.compile(r"src/shared/(utils|components|hooks|lib)(/|$)")
DEEP_FEATURE_IMPORT = re.compile(r"""from ['"]@/features/([a-z0-9-]+)/[^'"]+['"]""")
RAW_DESIGN_VALUE = re.compile(r"#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(|-\[[^\]]+\]")
BARE_TODO = re.compile(r"TODO(?!\(phase-\d)")


def source_files():
    allow = set(ALLOWLIST.read_text().split()) if ALLOWLIST.exists() else set()
    for top in SRC_DIRS:
        for path in (ROOT / top).rglob("*"):
            rel = str(path.relative_to(ROOT))
            if path.is_file() and path.suffix in {".rs", ".ts", ".tsx"} \
                    and not SKIP_PARTS & set(path.parts) and rel not in allow:
                yield path, rel


def code_lines(text):
    lines = [l.strip() for l in text.splitlines()]
    return sum(1 for l in lines if l and not l.startswith(("//", "/*", "*", "#[")))


def is_test(rel):
    return ".test." in rel or rel.endswith("_tests.rs") or "/tests/" in rel or "/e2e" in rel


def check_file(path, rel):
    text = path.read_text(errors="replace")
    problems = []
    limit = 300 if is_test(rel) else 200
    if code_lines(text) > limit:
        problems.append(f"{code_lines(text)} code lines (limit {limit})")
    if FORBIDDEN_SHARED.search(rel):
        problems.append("forbidden shared/ folder (rules §5)")
    problems += feature_rules(rel, text)
    if path.suffix == ".rs" and not is_test(rel) and "#[cfg(test)]" not in text:
        if re.search(r"\.(unwrap|expect)\(", text):
            problems.append("unwrap()/expect() in non-test Rust (rules §4)")
    if BARE_TODO.search(text):
        problems.append("TODO without a phase step reference, e.g. TODO(phase-11.6)")
    return problems


def feature_rules(rel, text):
    m = re.search(r"src/features/([a-z0-9-]+)/", rel)
    if not m:
        return []
    own, problems = m.group(1), []
    for other in DEEP_FEATURE_IMPORT.findall(text):
        if other != own:
            problems.append(f"deep import into feature '{other}' (use its index.ts)")
    if rel.endswith((".tsx", ".ts")) and RAW_DESIGN_VALUE.search(strip_comments(text)):
        problems.append("raw color or arbitrary Tailwind value in a feature (use tokens)")
    if re.search(r":\s*any\b|<any>|as any\b", text):
        problems.append("`any` type (rules §4)")
    return problems


def strip_comments(text):
    return re.sub(r"//.*|/\*.*?\*/", "", text, flags=re.S)


def ticked_paths(num):
    path = phase_file(num)
    if not path:
        return [f"no phase file for {num}"]
    text, problems = path.read_text(), []
    blocks = re.split(r"\n(?=\s*- \[[ x]\] \*\*\d)", text)
    for block in blocks:
        if not block.lstrip().startswith("- [x]"):
            continue
        sid = re.search(r"\*\*(\d+[a-z]?\.\d+[a-z]?\.\d+[a-z]?)", block)
        for rel in REPO_PATH_RE.findall(block):
            if not (ROOT / rel.rstrip("/.,:")).exists():
                problems.append(f"step {sid.group(1) if sid else '?'} is ticked but `{rel}` does not exist")
    return problems


def main(args):
    total = 0
    for path, rel in source_files():
        for problem in check_file(path, rel):
            print(f"{rel}: {problem}")
            total += 1
    for num in args:
        done = sum(1 for s in steps(phase_file(num).read_text()) if s[0]) if phase_file(num) else 0
        print(f"\nPhase {num}: {done} ticked step(s)")
        for problem in ticked_paths(num):
            print(f"  {problem}")
            total += 1
    print(f"\n{total} problem(s).")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
