// design-ref: list-header, quick-filters | U4 (Page 1 top bar); controls are a dev tool (missing-reference)
import { Button } from "@/shared/design-system";

import { Segmented } from "../segmented/segmented";
import { overlayModes, zoomLevels } from "./overlay.logic";
import { ReferencePicker } from "./reference-picker";
import type { OverlayState } from "./use-overlay";

/** The overlay's control bar: reference, mode, opacity, zoom, grid, offset. */
export function OverlayControls({ overlay }: { overlay: OverlayState }) {
  return (
    <div className="flex flex-wrap items-center gap-3 border-b border-divider px-4 py-2 text-xs text-text-muted">
      <ReferencePicker overlay={overlay} />
      <Segmented
        label="Mode"
        options={overlayModes}
        value={overlay.mode}
        onChange={overlay.setMode}
      />
      {overlay.mode === "onion" && (
        <input
          type="range"
          aria-label="Opacity"
          min={0}
          max={1}
          step={0.05}
          value={overlay.opacity}
          onChange={(e) => {
            overlay.setOpacity(Number(e.target.value));
          }}
        />
      )}
      <Segmented
        label="Zoom"
        options={zoomLevels}
        value={overlay.zoom}
        onChange={overlay.setZoom}
        format={(z) => `${String(z)}x`}
      />
      <Button
        size="xs"
        variant={overlay.grid ? "secondary" : "ghost"}
        aria-pressed={overlay.grid}
        onClick={() => {
          overlay.setGrid(!overlay.grid);
        }}
      >
        grid
      </Button>
      <span aria-label="Offset">
        offset {overlay.offset.x}, {overlay.offset.y} (arrow keys, Shift ×10)
      </span>
    </div>
  );
}
