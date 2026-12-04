import { useEffect, useState, type RefObject } from "react";

// ANCHOR: use_computed
/**
 * Reads a computed style from an element once it is mounted, and again when
 * the theme, density or text size changes (the toolbar sets them on <html>).
 * `read` gets the element's CSSStyleDeclaration.
 */
export function useComputed<T extends Element>(
  ref: RefObject<T | null>,
  read: (style: CSSStyleDeclaration) => string,
): string {
  const [value, setValue] = useState("");
  useEffect(() => {
    const update = () => {
      if (ref.current) setValue(read(getComputedStyle(ref.current)).trim());
    };
    update();
    const observer = new MutationObserver(update);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-theme", "data-density", "data-font-scale"],
    });
    return () => {
      observer.disconnect();
    };
  }, [ref, read]);
  return value;
}
// ANCHOR_END: use_computed
