"""Parse the design reference library: figma-links.md, screenshots/, usage-map.md."""

import re

from common import DESIGN

IMAGE_EXT = {".png", ".jpg", ".jpeg", ".webp", ".avif", ".gif", ".svg"}
KIND_RULES = [
    ("pack-preview", ("full packs",)),
    ("icon-set", ("icon",)),
    ("illustration-set", ("illustration",)),
    ("wallpaper", ("wallpaper",)),
    ("cover", ("thumbnail", "cover", "branded preview", "promotional")),
    ("app-screen", ("page 1", "page 2", "document", "sidebar", "dashboard", "workspace navigation")),
]
LINK_RE = re.compile(r"^-\s+(.+?):\s+(https://(?:www\.)?figma\.com/\S+?)(?::\s+(.*))?\s*$")


def kind_of(label, description):
    text = f"{label} {description}".lower()
    for kind, words in KIND_RULES:
        if any(w in text for w in words):
            return kind
    return "website-page"


def figma_ids(url):
    key = re.search(r"/(?:design|file)/([A-Za-z0-9]+)", url)
    node = re.search(r"node-id=(\d+)-(\d+)", url)
    return (key.group(1) if key else ""), (f"{node.group(1)}:{node.group(2)}" if node else "")


def figma_entries():
    path = DESIGN / "figma-links.md"
    found = []
    for line in path.read_text().splitlines() if path.exists() else []:
        m = LINK_RE.match(line.strip())
        if not m:
            continue
        label, url, description = m.group(1).strip(), m.group(2), (m.group(3) or "").strip()
        file_key, node_id = figma_ids(url)
        found.append({"id": f"fig:{file_key[:6]}:{node_id}", "source": "figma", "label": label,
                      "url": url, "file_key": file_key, "node_id": node_id,
                      "description": description, "kind": kind_of(label, description)})
    return found


def screenshot_entries():
    folder = DESIGN / "screenshots"
    found = []
    for path in sorted(folder.rglob("*")) if folder.exists() else []:
        if path.suffix.lower() not in IMAGE_EXT:
            continue
        rel = path.relative_to(DESIGN)
        parts = path.stem.split("__")
        surface = parts[0] if len(parts) == 4 else ""
        found.append({"id": f"shot:{rel}", "source": "screenshot", "label": path.stem,
                      "path": f"design/references/{rel}", "description": "",
                      "kind": "surface-capture" if surface else "unsorted-screenshot",
                      "surfaces": [surface] if surface else []})
    return found


def usage_rows():
    path = DESIGN / "usage-map.md"
    rows = []
    for line in path.read_text().splitlines() if path.exists() else []:
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 4 and re.fullmatch(r"U\d+", cells[0]):
            surfaces = re.findall(r"`([a-z0-9*-]+)`", cells[1])
            labels = [l.strip() for l in re.sub(r"\(.*?\)", "", cells[2]).split(";") if l.strip()]
            rows.append({"id": cells[0], "surfaces": surfaces, "labels": labels,
                         "take": re.sub(r"\*\*", "", cells[3]), "raw": line})
    return rows


def entries():
    rows = usage_rows()
    items = figma_entries() + screenshot_entries()
    for e in items:
        e["usage_rows"] = [r["id"] for r in rows if e["label"] in r["labels"]]
        if e["source"] == "figma":
            e["surfaces"] = sorted({s for r in rows if r["id"] in e["usage_rows"] for s in r["surfaces"]})
    return items
