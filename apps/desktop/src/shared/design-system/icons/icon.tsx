// design-ref: * | U1 (Components / Notion Icons, fig:b8rhGY:14363:11)
import { cn } from "../cn";
import type { IconName, IconStyle } from "./icon-names";
import { iconSet } from "./icon-set";

export type IconSize = "xs" | "sm" | "md" | "lg";

export interface IconProps {
  name: IconName;
  /** Regular for UI chrome; duotone for empty states, onboarding and section headers (U1). */
  style?: IconStyle;
  /** xs 12, sm 16, md 20, lg 24 (--icon-* tokens, from the Figma page icons). */
  size?: IconSize;
  /** Accessible name. Without it the icon is decorative and hidden from assistive tech. */
  label?: string;
  className?: string;
}

// ANCHOR: icon_component
export function Icon({ name, style = "regular", size = "md", label, className }: IconProps) {
  const icon = iconSet[name];
  const a11y = label ? { role: "img", "aria-label": label } : { "aria-hidden": true };
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox={icon.viewBox[style]}
      fill="none"
      data-icon={name}
      data-icon-style={style}
      className={cn("inline-block shrink-0", className)}
      style={{ width: `var(--icon-${size})`, height: `var(--icon-${size})` }}
      // The markup is generated at build time from the exported SVGs.
      dangerouslySetInnerHTML={{ __html: icon[style] }}
      {...a11y}
    />
  );
}
// ANCHOR_END: icon_component
