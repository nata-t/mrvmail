import { useEffect, useState, type RefObject } from "react";

/** How far outside the visible part of the reader a body starts loading. */
const AHEAD = "800px 0px";

// ANCHOR: use_near_viewport
/**
 * Whether the element has come within {@link AHEAD} of the reader's visible
 * area; it stays true once it has. When `enabled` is false (or the page has no
 * IntersectionObserver), it is near from the start.
 */
export function useNearViewport(ref: RefObject<HTMLElement | null>, enabled: boolean): boolean {
  const [near, setNear] = useState(() => !enabled || typeof IntersectionObserver === "undefined");
  useEffect(() => {
    const element = ref.current;
    if (near || !element) return undefined;
    // The reader scrolls inside its article, so that is the area to watch.
    const root = element.closest("article");
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) setNear(true);
      },
      { root, rootMargin: AHEAD },
    );
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, [ref, near]);
  return near;
}
// ANCHOR_END: use_near_viewport

/**
 * Whether a body may load its frame: not held, and near the screen when
 * lazy. Once it has started it stays started, so a loaded frame is never
 * thrown away when the body is asked to wait again.
 */
export function useBodyStarted(
  ref: RefObject<HTMLElement | null>,
  hold: boolean,
  lazy: boolean,
): boolean {
  const near = useNearViewport(ref, lazy);
  const [started, setStarted] = useState(false);
  const ready = !hold && near;
  if (!started && ready) setStarted(true);
  return started || ready;
}
