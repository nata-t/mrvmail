// design-ref: label-pill, inbox-row, message-header | inbox-list__default__light__01 row pill (≈ 96 × 19 at 1.25: 12px text, padding ≈ 6–8, radius 3), reader-split__selected__light__01 header pill (≈ 21 tall, 14px text); colors from tags.css
import { cn } from "../../cn";
import { Icon } from "../../icons/icon";
import type { TagHue } from "../../tokens/tokens.tags";
import { isHexColor, readableTextOn } from "./label-pill.logic";

// Literal classes, so Tailwind sees every one.
const hueClasses: Record<TagHue, string> = {
  gray: "bg-tag-gray text-tag-gray-text",
  brown: "bg-tag-brown text-tag-brown-text",
  orange: "bg-tag-orange text-tag-orange-text",
  yellow: "bg-tag-yellow text-tag-yellow-text",
  green: "bg-tag-green text-tag-green-text",
  blue: "bg-tag-blue text-tag-blue-text",
  pink: "bg-tag-pink text-tag-pink-text",
  red: "bg-tag-red text-tag-red-text",
};

const sizeClasses = {
  sm: "py-px text-xs", // list rows: 12px text, 20 tall
  md: "text-sm", // reader header: 14px text, 21 tall
} as const;

export interface LabelPillProps {
  /** The label's name. */
  children: string;
  /** A palette hue; ignored when `color` is set. */
  hue?: TagHue;
  /** A label's own #rrggbb color, from the server or the user (Phase 12). */
  color?: string;
  size?: keyof typeof sizeClasses;
  /** Makes the pill removable: a small close button after the name. */
  onRemove?: () => void;
  className?: string;
}

/** A label as a pill: palette colors, or a custom fill with readable text. */
export function LabelPill({
  children,
  hue = "gray",
  color,
  size = "sm",
  onRemove,
  className,
}: LabelPillProps) {
  const custom = color !== undefined && isHexColor(color);
  return (
    <span
      data-slot="label-pill"
      data-hue={custom ? undefined : hue}
      className={cn(
        "inline-flex max-w-48 min-w-0 shrink-0 items-center gap-0.5 rounded-xs px-1.5 font-regular whitespace-nowrap",
        sizeClasses[size],
        !custom && hueClasses[hue],
        onRemove && "pr-0.5",
        className,
      )}
      style={custom ? { backgroundColor: color, color: readableTextOn(color) } : undefined}
    >
      <span className="truncate">{children}</span>
      {onRemove && (
        <button
          type="button"
          aria-label={`Remove ${children}`}
          onClick={onRemove}
          className="flex size-4 shrink-0 items-center justify-center rounded-xs opacity-60 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-focus-ring"
        >
          <Icon name="close" size="xs" />
        </button>
      )}
    </span>
  );
}
