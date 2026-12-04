import { useEffect, useState } from "react";

import { sectionFromHash, type PreviewSection } from "./design-preview.logic";

/** The open section, kept in the URL hash so a reload or a link lands on it. */
export function useDesignPreview(): { section: PreviewSection; select: (id: string) => void } {
  const [section, setSection] = useState(() => sectionFromHash(window.location.hash));
  useEffect(() => {
    const onHash = () => {
      setSection(sectionFromHash(window.location.hash));
    };
    window.addEventListener("hashchange", onHash);
    return () => {
      window.removeEventListener("hashchange", onHash);
    };
  }, []);
  return {
    section,
    select: (id) => {
      setSection(sectionFromHash(id));
    },
  };
}
