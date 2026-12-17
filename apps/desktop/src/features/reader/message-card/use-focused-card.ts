import { useEffect, useRef } from "react";

/** The mark B6 reads (13-performance-budgets): this message's body is on screen. */
export const MESSAGE_RENDERED_MARK = "mrv:message-rendered";

/** How long the picked card stays pinned while the cards above it load. */
const PIN_MS = 3000;

/** What the user does to scroll on their own, which ends the pin. */
const USER_SCROLL = ["wheel", "touchmove", "keydown", "pointerdown"] as const;

// ANCHOR: mark_rendered
/** Marks a body as rendered on the frame after it reports its height, so the mark lands after the paint. */
function markRendered(id: number) {
  requestAnimationFrame(() => {
    performance.mark(MESSAGE_RENDERED_MARK, { detail: { id } });
  });
}
// ANCHOR_END: mark_rendered

function scrollToTop(element: HTMLElement | null) {
  // jsdom has no scrollIntoView.
  (element as Partial<HTMLElement> | null)?.scrollIntoView?.({ block: "start" });
}

/**
 * Keeps `element` at the top of the reader while the content above it grows
 * (bodies that load after it), until the user scrolls or {@link PIN_MS} pass.
 * WebKitGTK has no scroll anchoring to do this for us.
 */
function pinToTop(element: HTMLElement): () => void {
  const list = element.parentElement?.parentElement;
  const scroller = element.closest("article");
  if (!list || !scroller || typeof ResizeObserver === "undefined") return () => undefined;
  const observer = new ResizeObserver(() => {
    scrollToTop(element);
  });
  const stop = () => {
    observer.disconnect();
    clearTimeout(timer);
    for (const type of USER_SCROLL) scroller.removeEventListener(type, stop);
  };
  const timer = setTimeout(stop, PIN_MS);
  observer.observe(list);
  for (const type of USER_SCROLL) scroller.addEventListener(type, stop, { passive: true });
  return stop;
}

// ANCHOR: use_focused_card
/**
 * The picked card scrolls to the top and is marked rendered: when it is
 * picked, if its body is already on screen, or else once its body reports
 * its height. It then stays at the top while the cards above it load.
 */
export function useFocusedCard(focused: boolean, id: number) {
  const ref = useRef<HTMLElement>(null);
  const bodyReady = useRef(false);
  const settled = useRef(false);
  const unpin = useRef<() => void>(() => undefined);
  const settle = () => {
    settled.current = true;
    scrollToTop(ref.current);
    unpin.current();
    if (ref.current) unpin.current = pinToTop(ref.current);
  };
  useEffect(() => {
    settled.current = false;
    if (!focused) {
      unpin.current();
      return;
    }
    scrollToTop(ref.current);
    if (bodyReady.current) {
      markRendered(id);
      settle();
    }
  }, [focused, id]);
  useEffect(
    () => () => {
      unpin.current();
    },
    [],
  );
  const onBodyReady = () => {
    bodyReady.current = true;
    markRendered(id);
    if (focused && !settled.current) settle();
  };
  return { ref, onBodyReady };
}
// ANCHOR_END: use_focused_card
