// design-ref: thread-view | U5 (Page 1 document blocks: heading, then content 24 apart)
import type { ReactNode } from "react";

/** States every primitive entry shows; the classes force them on (theme.css). */
export const previewStates = [
  { label: "default", className: "" },
  { label: "hover", className: "force-hover" },
  { label: "focus", className: "force-focus" },
  { label: "disabled", className: "", disabled: true },
] as const;

export function PreviewEntry({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="flex flex-col gap-6">
      <h2 className="text-xl font-semibold text-text-primary">{title}</h2>
      {children}
    </section>
  );
}

/** One labelled row of examples. */
export function PreviewRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex items-center gap-6">
      <span className="w-24 shrink-0 text-xs text-text-muted">{label}</span>
      <div className="flex flex-wrap items-center gap-3">{children}</div>
    </div>
  );
}
