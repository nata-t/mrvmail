import { useEffect, useState } from "react";

import { REFS_URL } from "../overlay/overlay.logic";
import type { LibraryEntry } from "./library.logic";

/** design/references/library.json, from the dev server; empty if unavailable. */
export function useLibrary(): { entries: LibraryEntry[]; loaded: boolean } {
  const [state, setState] = useState<{ entries: LibraryEntry[]; loaded: boolean }>({
    entries: [],
    loaded: false,
  });
  useEffect(() => {
    let live = true;
    void fetch(`${REFS_URL}library.json`)
      .then((res) => (res.ok ? (res.json() as Promise<LibraryEntry[]>) : []))
      .catch(() => [])
      .then((entries) => {
        if (live) setState({ entries, loaded: true });
      });
    return () => {
      live = false;
    };
  }, []);
  return state;
}
