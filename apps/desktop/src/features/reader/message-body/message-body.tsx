// design-ref: loading-state, error-state, thread-view | loading: the document-body line skeleton the reader already used (Skeleton primitive, U5 fig:Ml8zBe:1:132 body column); error: ErrorState with the U2 sync-error drawing (illustration-uses.ts); no loading-state or error-state capture (missing-reference)
import { useRef, useState } from "react";

import { useTransport } from "@/shared/core-client";
import { cn, ErrorState, Skeleton, useTheme } from "@/shared/design-system";

import { MessageFrame } from "../message-frame/message-frame";
import type { FrameStatus } from "../message-frame/use-frame-height";
import { useReaderInset } from "../reader-inset";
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
}

// ANCHOR: message_body
/**
 * The body of one message: skeleton lines until the frame reports its height,
 * an error if it never does. In a conversation, a body can wait (`hold`) or
 * load only near the screen (`lazy`), so the picked message loads alone.
 */
export function MessageBody({ id, onReady, hold = false, lazy = false }: MessageBodyProps) {
  const transport = useTransport();
  const { resolvedTheme } = useTheme();
  const version = useBodyVersion(id);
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
  const inset = useReaderInset();
  if (!useBodyStarted(placeholder, hold, lazy)) {
    return (
      <div ref={placeholder} className={cn(inset.px, inset.bodyEnd)}>
        <BodySkeleton />
      </div>
    );
  }
  return (
    <div className={cn(inset.px, inset.bodyEnd)}>
      {status === "loading" && <BodySkeleton />}
      {status === "failed" ? (
        <ErrorState
          title="This message can't be shown"
          body="Its body couldn't be read from the store."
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

function BodySkeleton() {
  return (
    <div role="status" aria-label="Loading the message" className="flex flex-col gap-3">
      <Skeleton className="h-3 w-11/12" />
      <Skeleton className="h-3 w-4/5" />
      <Skeleton className="h-3 w-5/6" />
      <Skeleton className="h-3 w-2/3" />
    </div>
  );
}
