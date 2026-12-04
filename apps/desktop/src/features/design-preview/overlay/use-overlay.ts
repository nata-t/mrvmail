import { useEffect, useState } from "react";

import {
  loadOffset,
  nudge,
  REFS_URL,
  referenceUrl,
  saveOffset,
  type Offset,
  type OverlayMode,
  type ReferenceEntry,
  type Zoom,
} from "./overlay.logic";

/** What the stage draws over the live content. */
export interface OverlayImage {
  /** A manifest file, or a local file the user picked ("local:<name>"). */
  key: string;
  url: string;
}

function useManifest(enabled: boolean): ReferenceEntry[] {
  const [entries, setEntries] = useState<ReferenceEntry[]>([]);
  useEffect(() => {
    if (!enabled) return;
    void fetch(`${REFS_URL}manifest.json`)
      .then((res) => (res.ok ? (res.json() as Promise<ReferenceEntry[]>) : []))
      .then(setEntries)
      .catch(() => {
        setEntries([]);
      });
  }, [enabled]);
  return entries;
}

// Arrow keys nudge the reference while the overlay shows one, unless a form
// control has focus (the selects and the slider use arrows themselves).
function useNudgeKeys(image: OverlayImage | null, offset: Offset, setOffset: (o: Offset) => void) {
  useEffect(() => {
    if (!image) return;
    const onKey = (event: KeyboardEvent) => {
      const target = event.target;
      if (target instanceof HTMLInputElement || target instanceof HTMLSelectElement) return;
      const next = nudge(offset, event.key, event.shiftKey);
      if (!next) return;
      event.preventDefault();
      setOffset(next);
      saveOffset(window.localStorage, image.key, next);
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [image, offset, setOffset]);
}

// ANCHOR: use_overlay
export function useOverlay() {
  const [enabled, setEnabled] = useState(false);
  const [mode, setMode] = useState<OverlayMode>("onion");
  const [opacity, setOpacity] = useState(0.5);
  const [zoom, setZoom] = useState<Zoom>(1);
  const [grid, setGrid] = useState(false);
  const [image, setImage] = useState<OverlayImage | null>(null);
  const [offset, setOffset] = useState<Offset>({ x: 0, y: 0 });
  const manifest = useManifest(enabled);

  const choose = (next: OverlayImage | null) => {
    setImage(next);
    setOffset(next ? loadOffset(window.localStorage, next.key) : { x: 0, y: 0 });
  };

  useNudgeKeys(enabled ? image : null, offset, setOffset);

  return {
    enabled,
    setEnabled,
    mode,
    setMode,
    opacity,
    setOpacity,
    zoom,
    setZoom,
    grid,
    setGrid,
    image,
    offset,
    manifest,
    chooseReference: (file: string) => {
      choose(file ? { key: file, url: referenceUrl(file) } : null);
    },
    /** Any picture by URL: a library thumbnail or a Figma export. */
    chooseImage: (key: string, url: string) => {
      choose({ key, url });
    },
    chooseLocalFile: (file: File) => {
      choose({ key: `local:${file.name}`, url: URL.createObjectURL(file) });
    },
  };
}
// ANCHOR_END: use_overlay

export type OverlayState = ReturnType<typeof useOverlay>;
