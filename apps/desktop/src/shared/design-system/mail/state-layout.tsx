// design-ref: empty-state, error-state | no capture of either (missing-reference): Page 1 document blocks (U5) centered: the drawing, a 16px semibold title, 14px muted text, then the action
import type { ReactElement, ReactNode } from "react";

import { cn } from "../cn";
import { Illustration, type IllustrationSize } from "../illustrations/illustration";
import type { IllustrationMoment } from "../illustrations/illustration-uses";

export interface StateLayoutProps {
  /** The app moment; its drawing comes from illustration-uses.ts. */
  moment: IllustrationMoment;
  /** Replaces the default drawing. There is always one: never blank. */
  illustration?: ReactElement;
  title: ReactNode;
  body?: ReactNode;
  action?: ReactNode;
  /** "pane" fills a pane (240 drawing); "inline" sits inside a list (160). */
  size?: "pane" | "inline";
  className?: string;
}

interface LayoutOnlyProps {
  /** The block's data-slot name. */
  slot: string;
  role?: "alert";
}

const drawingSize: Record<NonNullable<StateLayoutProps["size"]>, IllustrationSize> = {
  pane: "md",
  inline: "sm",
};

// ANCHOR: state_layout
/** The shared look of empty and error states. */
export function StateLayout({
  moment,
  illustration,
  title,
  body,
  action,
  size = "pane",
  className,
  slot,
  role,
}: StateLayoutProps & LayoutOnlyProps) {
  return (
    <div
      data-slot={slot}
      role={role}
      className={cn(
        "flex flex-col items-center text-center",
        size === "pane" ? "gap-4 px-6 py-10" : "gap-3 px-4 py-6",
        className,
      )}
    >
      {illustration ?? <Illustration name={moment} size={drawingSize[size]} />}
      <div className="flex max-w-sm flex-col gap-1">
        <p className="text-base font-semibold text-text-primary">{title}</p>
        {body && <p className="text-sm text-text-muted">{body}</p>}
      </div>
      {action && <div className="flex items-center gap-2 pt-1">{action}</div>}
    </div>
  );
}
// ANCHOR_END: state_layout
