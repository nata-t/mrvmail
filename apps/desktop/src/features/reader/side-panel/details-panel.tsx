// design-ref: reader-split, contact-card | contact-card__side-panel__light__01 (Page 2 "Page overview": rows of a 16px muted U1 icon, a muted 14 label in a fixed column and the 14 value; a muted 12 section title over each group)
import type { MessageDetail, PartOutline } from "@/shared/core-client";
import { Icon, Skeleton, type IconName } from "@/shared/design-system";
import { formatBytes } from "@/shared/format";

import type { ReaderPanel, ReaderPanelContext } from "./reader-panels";

// ANCHOR: details_panel
/** Phase 5's panel: where the message is filed, its size, its Message-ID and its MIME parts. */
export const detailsPanel: ReaderPanel = {
  id: "details",
  title: "Details",
  icon: "info",
  render: (context) => <DetailsPanel {...context} />,
};
// ANCHOR_END: details_panel

function DetailsPanel({ detail }: ReaderPanelContext) {
  if (!detail) return <Skeleton className="h-24 w-full" />;
  return (
    <div className="flex flex-col gap-6 text-sm">
      <dl className="flex flex-col gap-3">
        <InfoRow icon="folder" label="Folder" value={detail.info.folders.join(", ") || "—"} />
        <InfoRow icon="file" label="Size" value={formatBytes(detail.info.size)} />
        <InfoRow icon="link" label="Message-ID" value={detail.info.message_id ?? "—"} />
      </dl>
      <Parts detail={detail} />
    </div>
  );
}

function InfoRow({ icon, label, value }: { icon: IconName; label: string; value: string }) {
  return (
    <div className="flex items-start gap-2">
      <Icon name={icon} size="sm" className="mt-0.5 shrink-0 text-text-muted" />
      <dt className="w-24 shrink-0 text-text-muted">{label}</dt>
      <dd className="min-w-0 flex-1 break-all text-text-primary select-text">{value}</dd>
    </div>
  );
}

function Parts({ detail }: { detail: MessageDetail }) {
  if (detail.part_outline.length === 0) return null;
  return (
    <section aria-label="Parts">
      <h3 className="mb-2 text-xs font-medium text-text-muted">Parts</h3>
      <ol className="flex flex-col gap-1">
        {detail.part_outline.map((part) => (
          <PartLine key={part.part_id} part={part} />
        ))}
      </ol>
    </section>
  );
}

function PartLine({ part }: { part: PartOutline }) {
  return (
    <li
      className="flex min-w-0 gap-2 text-text-primary"
      style={{ paddingInlineStart: `calc(var(--space-3) * ${String(part.depth)})` }}
    >
      <span className="w-10 shrink-0 text-text-muted tabular-nums">{part.part_id || "—"}</span>
      <span className="min-w-0 flex-1 truncate">
        {part.file_name ?? part.content_type}
        {part.file_name && <span className="ml-2 text-text-muted">{part.content_type}</span>}
      </span>
      <span className="shrink-0 text-text-muted">{formatBytes(part.size)}</span>
    </li>
  );
}
