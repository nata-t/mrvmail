// design-ref: loading-state, error-state, message-card, thread-view | the body column of U5 (Page 1 fig:Ml8zBe:1:132); states from body-state/ (BodyLoading, BodyUnavailable) and ErrorState with the U2 sync-error drawing; no loading-state or error-state capture (missing-reference)
import { useRef, useState } from "react";

import { useTransport } from "@/shared/core-client";
import { ErrorState, useTheme } from "@/shared/design-system";

import { BodyLoading } from "../body-state/body-loading";
import { BodyUnavailable } from "../body-state/body-unavailable";
import { MessageFrame } from "../message-frame/message-frame";
import type { FrameStatus } from "../message-frame/use-frame-height";
import { useBodyVersion } from "./use-body-version";
import { useBodyStarted } from "./use-near-viewport";

export interface MessageBodyProps {
  id: number;
  /** Called when the frame has reported its height, so the page's layout is final. */
  onReady?: (() => void) | undefined;
  /** Wait: another body loads first (the picked message in a conversation). */
  hold?: boolean | undefined;
  /** Load only once the body comes near the visible part of the reader. */
  lazy?: boolean | undefined;
  /** Whether the body is stored locally; `false` means the core fetches it first (9.7). */
  downloaded?: boolean | undefined;
}

// ANCHOR: message_body
/**
 * The body of one message: skeleton lines until the frame reports its height,
 * an error if it never does. In a conversation, a body can wait (`hold`) or
 * load only near the screen (`lazy`), so the picked message loads alone.
 */
export function MessageBody({
  id,
  onReady,
  hold = false,
  lazy = false,
  downloaded,
}: MessageBodyProps) {
  const transport = useTransport();
  const { resolvedTheme } = useTheme();
  const [retries, setRetries] = useState(0);
  const version = useBodyVersion(id) + retries;
  const src = transport.messageBodyUrl(id, {
    theme: resolvedTheme,
    ...(version > 0 ? { version } : {}),
  });
  // The status belongs to one body URL; a new message or theme starts over.
  const [state, setState] = useState<{ src: string; status: FrameStatus }>({
    src,
    status: "loading",
  });
  const status = state.src === src ? state.status : "loading";
  const placeholder = useRef<HTMLDivElement>(null);
  if (!useBodyStarted(placeholder, hold, lazy)) {
    return (
      <div ref={placeholder} className="px-14 pb-10">
        <BodyLoading downloading={downloaded === false} />
      </div>
    );
  }
  const retry = () => {
    setRetries((n) => n + 1);
  };
  return (
    <div className="px-14 pb-10">
      {status === "loading" && <BodyLoading downloading={downloaded === false} />}
      {status === "failed" && downloaded === false ? (
        <BodyUnavailable onRetry={retry} />
      ) : status === "failed" ? (
        <ErrorState
          title="This message can't be shown"
          body="Its body couldn't be read from the store."
          onRetry={retry}
        />
      ) : (
        <MessageFrame
          key={src}
          src={src}
          title="Message body"
          onStatus={(next) => {
            if (next === "ready") onReady?.();
            // Unchanged status keeps the same state, so no render loop.
            setState((prev) =>
              prev.src === src && prev.status === next ? prev : { src, status: next },
            );
          }}
        />
      )}
    </div>
  );
}
// ANCHOR_END: message_body
