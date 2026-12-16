// design-ref: thread-view, message-card | U5 fig:Ml8zBe:1:132 document body (Inter 16 / 1.5, set inside the frame by crates/mrv-core/src/content/reader_style.rs); the frame itself is chrome-free: no border, full column width, as tall as its content (no inner scrollbar)
import { useEffect, useRef } from "react";

import { cn } from "@/shared/design-system";

import { useFrameHeight, type FrameStatus } from "./use-frame-height";

/** Message scripts can't run (CSP), and without `allow-same-origin` the frame has an opaque origin: no app storage, no IPC, no parent DOM (decision 0010). Links may open outside. */
export const FRAME_SANDBOX = "allow-scripts allow-popups allow-popups-to-escape-sandbox";

export interface MessageFrameProps {
  src: string;
  title: string;
  /** Hears loading, ready and failed. */
  onStatus?: (status: FrameStatus) => void;
  className?: string;
}

// ANCHOR: message_frame
/** A message body in its sandboxed frame, as tall as its content. Hidden until it reports a height. */
export function MessageFrame({ src, title, onStatus, className }: MessageFrameProps) {
  const ref = useRef<HTMLIFrameElement>(null);
  const { height, status, onLoad } = useFrameHeight(ref, src);
  useEffect(() => {
    onStatus?.(status);
  }, [onStatus, status]);
  return (
    <iframe
      ref={ref}
      src={src}
      title={title}
      sandbox={FRAME_SANDBOX}
      referrerPolicy="no-referrer"
      onLoad={onLoad}
      data-status={status}
      className={cn("block w-full border-0", status !== "ready" && "invisible", className)}
      style={{ height: height ?? 0 }}
    />
  );
}
// ANCHOR_END: message_frame
