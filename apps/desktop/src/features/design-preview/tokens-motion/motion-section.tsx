// design-ref: dropdown-menu, dialog, toast | scale.css motion tokens (derived: the references are still images); durations drop to 0 with reduced motion
import { useEffect, useRef } from "react";

import { PreviewEntry, PreviewRow } from "../primitives/preview-grid";

const durations = ["--duration-fast", "--duration-normal", "--duration-slow"];
const easings = ["--ease-standard", "--ease-out"];

// ANCHOR: motion_dot
/** A dot sliding across its track, back and forth, with one duration and easing. */
function MotionDot({ duration, easing }: { duration: string; easing: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const dot = ref.current;
    if (!dot || typeof dot.animate !== "function") return;
    const style = getComputedStyle(dot);
    const ms = Number.parseFloat(style.getPropertyValue(duration));
    const animation = dot.animate(
      [{ transform: "translateX(0)" }, { transform: "translateX(1000%)" }],
      {
        duration: Number.isFinite(ms) ? ms : 0,
        easing: style.getPropertyValue(easing).trim() || "linear",
        direction: "alternate",
        iterations: Infinity,
        endDelay: 600,
      },
    );
    return () => {
      animation.cancel();
    };
  }, [duration, easing]);
  return (
    <span className="block w-36 rounded-full bg-surface-hover p-0.5">
      <span
        ref={ref}
        data-motion={`${duration} ${easing}`}
        className="block size-3 rounded-full bg-primary"
      />
    </span>
  );
}
// ANCHOR_END: motion_dot

export function MotionSection() {
  return (
    <PreviewEntry title="Motion">
      <p className="text-sm text-text-muted">
        Each dot slides with one duration and easing. With reduced motion every duration is 0.
      </p>
      {durations.map((duration) => (
        <PreviewRow key={duration} label={duration}>
          {easings.map((easing) => (
            <span key={easing} className="flex items-center gap-2">
              <MotionDot duration={duration} easing={easing} />
              <code className="font-mono text-xs text-text-muted">{easing}</code>
            </span>
          ))}
        </PreviewRow>
      ))}
    </PreviewEntry>
  );
}
