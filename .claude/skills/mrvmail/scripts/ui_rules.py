"""UI rules shared by check_work.py and the ui_guard.py edit hook.

Every UI component must say which references it was built from, use only the
design-system icon set, and avoid the visual habits that make an app look
machine-made instead of designed from the reference library.
"""

import re

UI_DIRS = ("apps/desktop/src/features/", "apps/desktop/src/shared/design-system/")
DESIGN_REF = re.compile(r"^\s*(//|\*|/\*)\s*design-ref:\s*\S", re.M)
FOREIGN_ICONS = re.compile(r"""from ['"](lucide-react|react-icons[^'"]*|@radix-ui/react-icons|@heroicons/[^'"]+|@tabler/icons-react|phosphor-react|@phosphor-icons/[^'"]+)['"]""")
RAW_VALUE = re.compile(r"#[0-9a-fA-F]{3,8}\b|rgba?\(|hsla?\(|-\[[^\]]+\]")
SLOP = [
    (re.compile(r"\bbg-gradient-|\blinear-gradient\(|\bradial-gradient\("), "gradient (not in the references)"),
    (re.compile(r"\bbackdrop-blur"), "glass/blur effect (not in the references)"),
    (re.compile(r"\bbg-clip-text\b"), "gradient text"),
    (re.compile(r"\b(from|via|to)-(purple|violet|fuchsia|indigo|pink)-\d"), "default purple/indigo palette"),
    (re.compile(r"\banimate-(pulse|bounce|ping)\b"), "attention animation (pulse/bounce/ping)"),
    (re.compile(r"[\U0001F300-\U0001FAFF✨⭐]"), "emoji used as UI (use a library icon or illustration)"),
]


def is_ui_file(rel):
    if not rel.endswith(".tsx") or not rel.startswith(UI_DIRS):
        return False
    return not re.search(r"\.(test|fixtures|stories)\.tsx$", rel) and not rel.endswith("/index.tsx")


def strip_comments(text):
    return re.sub(r"//.*|/\*.*?\*/", "", text, flags=re.S)


def ui_problems(rel, text):
    """Problems for one UI file; empty list when it is clean or not a UI file."""
    if not is_ui_file(rel):
        return []
    problems = []
    if not DESIGN_REF.search("\n".join(text.splitlines()[:8])):
        problems.append("missing `// design-ref: <surface-ids> | <usage rows / library ids>` in the first lines "
                        "(find them with: python3 .claude/skills/mrvmail/scripts/design.py refs <phase>)")
    if "/design-system/icons/" not in rel and FOREIGN_ICONS.search(text):
        problems.append("icon imported from a third-party set; use the design-system <Icon> (Notion Icons, usage row U1)")
    code = strip_comments(text)
    if "/features/" in rel and RAW_VALUE.search(code):
        problems.append("raw color or arbitrary Tailwind value; use design tokens")
    problems += [f"looks unreferenced: {why}" for rx, why in SLOP if rx.search(code)]
    return problems
