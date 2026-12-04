// design-ref: sidebar-item | count-badge.tsx: the sidebar's muted counts ("1", "12", "99+") and the accent bubble
import { ThemePair } from "../theme-pair";
import { CountBadge } from "./count-badge";

const counts = [1, 12, 99, 1200];

export function CountBadgePreview() {
  return (
    <ThemePair>
      {(["muted", "accent"] as const).map((tone) => (
        <div key={tone} className="flex items-center gap-4">
          <span className="w-12 text-xs text-text-muted">{tone}</span>
          {counts.map((count) => (
            <CountBadge key={count} count={count} noun="unread" tone={tone} />
          ))}
        </div>
      ))}
    </ThemePair>
  );
}
