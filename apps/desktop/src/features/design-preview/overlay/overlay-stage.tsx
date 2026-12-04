// design-ref: * | catalog.md (reference overlay, a dev tool; no reference shows one: missing-reference)
import type { CSSProperties, ReactNode } from "react";

import { cn } from "@/shared/design-system";

import type { OverlayState } from "./use-overlay";

// A pixel grid every 4px, drawn as SVG lines (no gradients in the design system).
function PixelGrid() {
  return (
    <svg aria-hidden className="pointer-events-none absolute inset-0 size-full text-focus-ring">
      <defs>
        <pattern id="overlay-grid" width="4" height="4" patternUnits="userSpaceOnUse">
          <path d="M4 0H0V4" fill="none" stroke="currentColor" strokeWidth="1" />
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill="url(#overlay-grid)" />
    </svg>
  );
}

// How the reference is drawn in each mode. Difference mode blends it with the
// live content underneath, so pixels that match turn black.
function imageStyle(overlay: OverlayState, beside: boolean): CSSProperties {
  const { mode, opacity, offset } = overlay;
  return {
    left: beside ? undefined : offset.x,
    top: beside ? undefined : offset.y,
    opacity: mode === "onion" ? opacity : 1,
    mixBlendMode: mode === "difference" ? "difference" : "normal",
    imageRendering: "pixelated",
  };
}

// ANCHOR: stage
/** The live content, with the chosen reference laid over it (or beside it). */
export function OverlayStage({
  overlay,
  children,
}: {
  overlay: OverlayState;
  children: ReactNode;
}) {
  const { enabled, image, mode, zoom, grid } = overlay;
  const show = enabled && image !== null;
  const beside = show && mode === "side-by-side";
  return (
    <div
      data-overlay-stage
      // Side by side, the page and the reference sit next to each other and
      // may be wider than the pane; otherwise the page keeps the pane's width.
      className={cn("relative isolate", beside ? "w-max min-w-full" : "w-full")}
      style={{ zoom }}
    >
      <div className={cn("relative", beside && "flex items-start gap-6")}>
        {/* While the overlay is on, the content gets its own compositing layer, so
            its text is drawn the same way with or without a blended reference
            over it (Chrome otherwise switches subpixel text to grayscale). */}
        <div className="bg-surface-base" style={enabled ? { willChange: "opacity" } : undefined}>
          {children}
        </div>
        {show && (
          <img
            src={image.url}
            alt="Reference"
            data-overlay-image
            className={cn("max-w-none select-none", !beside && "pointer-events-none absolute")}
            style={imageStyle(overlay, beside)}
          />
        )}
      </div>
      {enabled && grid && <PixelGrid />}
    </div>
  );
}
// ANCHOR_END: stage
