"""Shared paths and plan parsing for the mrvmail skill scripts."""

import os
import re
from pathlib import Path

SKILL_DIR = Path(__file__).resolve().parent.parent
ROOT = SKILL_DIR.parent.parent.parent
PLAN = ROOT / "plan"
PHASES = PLAN / "phases"
FOUNDATIONS = PLAN / "foundations"
LEARN = ROOT / "learn"
DESIGN = ROOT / "design" / "references"
TB = Path(os.environ.get("MRV_TB_DIR", ROOT.parent / "thunderbird-desktop")).resolve()

REQUIRED_HEADINGS = [
    "## Goal and visible result",
    "## Pre-phase checklist",
    "## Thunderbird reference files",
    "## Notion Mail design reference",
    "## Data model changes",
    "## Sub-phases and steps",
    "## Learning site pages",
    "## How to test",
    "## Done criteria",
    "## Post-phase checklist",
]

STEP_RE = re.compile(r"^\s*- \[( |x)\] \*\*(\d+[a-z]?\.\d+[a-z]?\.\d+[a-z]?)\s+(.*?)(?:\*\*|$)")
BOX_RE = re.compile(r"^\s*- \[( |x)\] (.*)")
TB_PATH_RE = re.compile(r"TB/[A-Za-z0-9_./{},*-]+")


def phase_file(number):
    """Return the phase file for a phase number like 4 or '10a'."""
    tag = str(number).zfill(2) if str(number).isdigit() else str(number).zfill(3)
    matches = sorted(PHASES.glob(f"phase-{tag}-*.md"))
    return matches[0] if matches else None


def all_phase_files():
    return sorted(PHASES.glob("phase-*.md"))


def phase_number(path):
    return path.name.split("-")[1].lstrip("0") or "0"


def section(text, heading):
    """Return the body of one '## ' section."""
    start = text.find(heading + "\n")
    if start < 0:
        return ""
    rest = text[start + len(heading) + 1 :]
    nxt = re.search(r"^## ", rest, re.M)
    return rest[: nxt.start()] if nxt else rest


def steps(text):
    """List of (done, id, title) for every numbered step."""
    body = section(text, "## Sub-phases and steps")
    found = []
    for line in body.splitlines():
        m = STEP_RE.match(line)
        if m:
            found.append((m.group(1) == "x", m.group(2), m.group(3).strip()))
    return found


def checkboxes(text, heading):
    """List of (done, text) for the plain checkboxes in one section."""
    out = []
    for line in section(text, heading).splitlines():
        m = BOX_RE.match(line)
        if m:
            out.append((m.group(1) == "x", m.group(2).strip()))
    return out


def readme_status():
    """Map phase number -> status mark from plan/README.md."""
    status = {}
    for line in (PLAN / "README.md").read_text().splitlines():
        m = re.match(r"\|\s*(\d+[a-z]?)\s*\|.*\|\s*(\S+)\s*\|\s*$", line)
        if m:
            status[m.group(1)] = m.group(2)
    return status


def tb_path_exists(ref):
    """Check a 'TB/...' reference; globs and {a,b} are checked up to the pattern."""
    rel = ref[3:].rstrip(".,)")
    base = re.split(r"[*{]", rel)[0]
    return (TB / base).exists()
