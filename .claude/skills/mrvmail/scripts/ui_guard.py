#!/usr/bin/env python3
"""PostToolUse hook for Write/Edit/MultiEdit.

Reads the hook JSON on stdin. When the edited file is a UI component that
breaks the design rules (no design-ref provenance, third-party icons, raw
values, unreferenced visual habits), prints the problems to stderr and exits
2 so the agent sees them and fixes the file. Exits 0 otherwise, and never
fails the session on its own errors.
"""

import json
import sys
from pathlib import Path

from common import ROOT
from ui_rules import ui_problems


def edited_path(payload):
    tool_input = payload.get("tool_input") or {}
    response = payload.get("tool_response") or {}
    path = tool_input.get("file_path") or response.get("filePath") or ""
    return Path(path).resolve() if path else None


def main():
    try:
        path = edited_path(json.load(sys.stdin))
        if not path or not path.exists() or ROOT not in path.parents:
            return 0
        rel = str(path.relative_to(ROOT))
        problems = ui_problems(rel, path.read_text(errors="replace"))
    except Exception:  # a broken hook must never block work
        return 0
    if not problems:
        return 0
    print(f"Design rules (plan/foundations/07-design-language.md) for {rel}:", file=sys.stderr)
    for problem in problems:
        print(f"  - {problem}", file=sys.stderr)
    print("Build from the reference library (design/references/usage-map.md), then fix this file.", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
