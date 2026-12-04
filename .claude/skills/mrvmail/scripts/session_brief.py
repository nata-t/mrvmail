#!/usr/bin/env python3
"""SessionStart hook: a short project briefing added to the agent's context.

Stays under ~25 lines and always exits 0.
"""

import sys

from common import DESIGN, all_phase_files, phase_number, readme_status, steps


def current_phase():
    status = readme_status()
    for path in all_phase_files():
        num = phase_number(path)
        if status.get(num) != "✅":
            todo = [f"{i} {t}" for done, i, t in steps(path.read_text()) if not done]
            return num, path.name, (todo[0] if todo else "done criteria and post-phase checklist")
    return None, None, None


def library_counts():
    path = DESIGN / "figma-links.md"
    text = path.read_text() if path.exists() else ""
    # Count link lines only, not the commented example.
    links = sum(1 for line in text.splitlines() if line.startswith("- ") and "figma.com/" in line)
    folder = DESIGN / "screenshots"
    shots = sum(1 for p in folder.rglob("*") if p.is_file() and p.name != ".gitkeep") if folder.exists() else 0
    return links, shots


def main():
    num, name, next_step = current_phase()
    links, shots = library_counts()
    print("mrvmail session brief")
    print("- Rules: plan/foundations/01-rules-for-agents.md. Plan: plan/README.md. Skill: /mrvmail <action>.")
    if num:
        print(f"- Current phase: {num} (plan/phases/{name}). Next: {next_step.rstrip('.')}.")
    print(f"- Design library: {links} Figma links + {shots} screenshots in design/references/.")
    print("- DESIGN-FIRST. Before any UI work:")
    print("  1. python3 .claude/skills/mrvmail/scripts/design.py refs <phase>  (references per surface)")
    print("  2. Open those Figma frames (Figma tools, fileKey/nodeId from design.py figma <label>) and screenshots.")
    print("  3. Build from them: Notion Icons only (U1), library illustrations for empty/error/onboarding (U2),")
    print("     Notion page layouts for documents and sidebars (U4-U6). Never invent a look the library already has.")
    print("  4. Start every UI .tsx with `// design-ref: <surfaces> | <usage rows / library ids>`.")
    print("- Map of what to use where: design/references/usage-map.md. A hook checks UI files after each edit.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception:
        sys.exit(0)
