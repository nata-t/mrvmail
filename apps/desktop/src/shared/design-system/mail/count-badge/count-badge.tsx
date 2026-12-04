// design-ref: sidebar-item | inbox-list__default__light__01 and inbox-list__default__dark__01 sidebar counts ("99+": plain text at the label's size, digits as tall as the label's capitals, L-text-muted / D-text-muted #909090); accent bubble derived
import { cn } from "../../cn";
import { formatCount } from "./count-badge.logic";

export interface CountBadgeProps {
  count: number;
  /** What is counted, for screen readers: "unread", "drafts", … */
  noun: string;
  max?: number;
  /** "muted": the sidebar's plain number. "accent": a filled bubble. */
  tone?: "muted" | "accent";
  className?: string;
}

const toneClasses = {
  muted: "text-sm text-text-muted",
  accent:
    "h-4 min-w-4 justify-center rounded-full bg-primary px-1 text-xs font-medium text-accent-text",
} as const;

/** A count like the sidebar's "99+"; renders nothing for zero. */
export function CountBadge({ count, noun, max = 99, tone = "muted", className }: CountBadgeProps) {
  const text = formatCount(count, max);
  if (text === "") {
    return null;
  }
  return (
    <span
      data-slot="count-badge"
      data-tone={tone}
      aria-label={`${text} ${noun}`}
      className={cn("inline-flex shrink-0 items-center tabular-nums", toneClasses[tone], className)}
    >
      {text}
    </span>
  );
}
