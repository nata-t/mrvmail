import { useEffect, useState, type Dispatch, type RefObject, type SetStateAction } from "react";

import { readFrameHeight } from "./frame-height.logic";

/** How long a loaded frame may take to report its height before we give up. */
export const HEIGHT_TIMEOUT_MS = 1500;

export type FrameStatus = "loading" | "ready" | "failed";

export interface FrameHeight {
  height: number | null;
  status: FrameStatus;
  /** Wire to the iframe's `onLoad`: a body that never reports has failed. */
  onLoad: () => void;
}

interface FrameState {
  src: string;
  height: number | null;
  loaded: boolean;
}

// ANCHOR: use_frame_height
/**
 * The frame's content height, from its reporter's `postMessage`. A message
 * counts only when it comes from this frame's own window and holds a sane
 * height. The first height after a load marks `mrv:message-rendered` (B6).
 */
export function useFrameHeight(
  frame: RefObject<HTMLIFrameElement | null>,
  src: string,
): FrameHeight {
  const [state, setState] = useState<FrameState>({ src, height: null, loaded: false });
  const current = state.src === src ? state : { src, height: null, loaded: false };
  if (current !== state) setState(current);
  useHeightMessages(frame, src, setState);
  const timedOut = useLoadTimeout(src, current.loaded && current.height === null);
  const status: FrameStatus = current.height !== null ? "ready" : timedOut ? "failed" : "loading";
  return {
    height: current.height,
    status,
    onLoad: () => {
      setState((prev) => (prev.src === src ? { ...prev, loaded: true } : prev));
    },
  };
}
// ANCHOR_END: use_frame_height

/** Takes heights posted by this frame's own window, and nobody else's. */
function useHeightMessages(
  frame: RefObject<HTMLIFrameElement | null>,
  src: string,
  setState: Dispatch<SetStateAction<FrameState>>,
) {
  useEffect(() => {
    const onMessage = (event: MessageEvent) => {
      if (!frame.current || event.source !== frame.current.contentWindow) return;
      const height = readFrameHeight(event.data);
      if (height === null) return;
      setState((prev) => {
        if (prev.src !== src) return prev;
        if (prev.height === null) performance.mark("mrv:message-rendered");
        return { ...prev, height };
      });
    };
    window.addEventListener("message", onMessage);
    return () => {
      window.removeEventListener("message", onMessage);
    };
  }, [frame, src, setState]);
}

/** Whether `src` loaded and then stayed silent for `HEIGHT_TIMEOUT_MS`. */
function useLoadTimeout(src: string, waiting: boolean): boolean {
  const [timedOut, setTimedOut] = useState<string | null>(null);
  useEffect(() => {
    if (!waiting) return;
    const timer = setTimeout(() => {
      setTimedOut(src);
    }, HEIGHT_TIMEOUT_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [waiting, src]);
  return timedOut === src;
}
