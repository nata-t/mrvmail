// design-ref: app-frame | U5 (Page 1 document blocks); light and dark surfaces side by side, as the Colors section shows them
import type { ReactNode } from "react";

/**
 * Renders a mail block's preview twice, in a light and a dark container, so
 * each preview entry shows every variant in both themes at once.
 */
export function ThemePair({ children }: { children: ReactNode }) {
  return (
    <div className="grid gap-3 md:grid-cols-2">
      {(["light", "dark"] as const).map((theme) => (
        <div
          key={theme}
          data-theme={theme}
          aria-label={`${theme} theme`}
          role="group"
          className="flex flex-col gap-4 rounded-md border border-border-subtle bg-surface-base p-4"
        >
          {children}
        </div>
      ))}
    </div>
  );
}
