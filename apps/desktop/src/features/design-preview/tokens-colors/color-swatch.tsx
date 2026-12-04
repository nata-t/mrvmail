// design-ref: app-frame | catalog.md § Color measurements (token, value and where it was sampled); swatches on the theme's base surface
import { useRef } from "react";

import { contrastLabel, parseColor, toHex } from "@/shared/design-system";

import { useComputed } from "../token-value/use-token-value";

const readBackground = (style: CSSStyleDeclaration) => style.backgroundColor;

/** The resolved value, with its alpha when the token is translucent. */
function describe(value: string): string {
  const color = parseColor(value);
  if (!color) return value;
  return color.a < 1 ? `${toHex(color)} at ${String(Math.round(color.a * 100))}%` : toHex(color);
}

export function ColorSwatch({ token, surface }: { token: string; surface: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const value = useComputed(ref, readBackground);
  const contrast = contrastLabel(value, surface);
  return (
    <li data-token={token} className="flex min-w-0 items-center gap-3">
      <span
        ref={ref}
        className="size-8 shrink-0 rounded-sm border border-border-subtle"
        style={{ backgroundColor: `var(${token})` }}
      />
      <span className="flex min-w-0 flex-col">
        <code className="truncate font-mono text-xs text-text-primary">{token}</code>
        <span className="text-xs text-text-muted">
          {describe(value)}
          {contrast && ` · ${contrast}`}
        </span>
      </span>
    </li>
  );
}
