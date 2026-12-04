// design-ref: empty-state, error-state, loading-state, onboarding-welcome | U2, U3 (Components / Notion Club, Office Club, Ecommerce Club)
import { useEffect, useState } from "react";

import { cn } from "../cn";
import {
  illustrationUses,
  type IllustrationMoment,
  type IllustrationStyle,
} from "./illustration-uses";

export type IllustrationSize = "sm" | "md" | "lg";

export interface IllustrationProps {
  /** The app moment; illustration-uses.ts picks the drawing. */
  name: IllustrationMoment;
  style?: IllustrationStyle;
  /** sm 160, md 240, lg 320 wide (--illustration-* tokens). */
  size?: IllustrationSize;
  /** Accessible name. Without it the drawing is decorative. */
  label?: string;
  className?: string;
}

// Each drawing is its own chunk, loaded only when a screen shows it.
const loaders = import.meta.glob<string>("./svg/*/*.svg", { query: "?raw", import: "default" });

export function illustrationPath(name: IllustrationMoment, style: IllustrationStyle) {
  const { set, name: file } = illustrationUses[name];
  return `./svg/${set}/${file}.${style}.svg`;
}

function useSvg(path: string) {
  const [markup, setMarkup] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    void loaders[path]?.().then((svg) => {
      if (live) setMarkup(svg);
    });
    return () => {
      live = false;
    };
  }, [path]);
  return markup;
}

// ANCHOR: illustration_component
export function Illustration({
  name,
  style = "regular",
  size = "md",
  label,
  className,
}: IllustrationProps) {
  const markup = useSvg(illustrationPath(name, style));
  const a11y = label ? { role: "img", "aria-label": label } : { "aria-hidden": true };
  return (
    <div
      data-illustration={name}
      data-illustration-style={style}
      className={cn("block [&>svg]:block [&>svg]:h-auto [&>svg]:w-full", className)}
      style={{ width: `var(--illustration-${size})`, aspectRatio: "6 / 5" }}
      // The markup is one of our own exported SVG files.
      dangerouslySetInnerHTML={markup ? { __html: markup } : undefined}
      {...a11y}
    />
  );
}
// ANCHOR_END: illustration_component
