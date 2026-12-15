// design-ref: loading-state, inbox-row, sidebar-item | inbox-list__default__light__01 row layout (dot slot, sender ≈ 340, subject, date; rows --row-height) as still placeholder blocks; folder rows from sidebar-item (20px icon 12 from the label, rows --sidebar-row-height 2 apart, padding 16)
import { cn } from "../../cn";
import { Skeleton } from "../../primitives/skeleton";

// Widths vary a little per row, so the list reads as text, not a grid.
const subjectWidths = ["w-3/5", "w-2/5", "w-1/2", "w-2/3", "w-1/3"];
const folderWidths = ["w-16", "w-20", "w-12", "w-24", "w-14"];

export interface ListSkeletonProps {
  rows?: number;
  /** "message": inbox rows (default). "folder": sidebar rows. */
  shape?: "message" | "folder";
  /** What is loading, for screen readers. */
  label?: string;
  className?: string;
}

/** Placeholder message rows (--row-height), or folder rows (--sidebar-row-height). */
export function ListSkeleton({
  rows = 8,
  shape = "message",
  label = "Loading messages",
  className,
}: ListSkeletonProps) {
  if (shape === "folder") {
    return <FolderSkeleton rows={rows} label={label} className={className} />;
  }
  return (
    <div
      data-slot="list-skeleton"
      role="status"
      aria-label={label}
      aria-busy
      className={cn("flex flex-col", className)}
    >
      {Array.from({ length: rows }, (_, i) => (
        <MessageSkeletonRow key={i} index={i} />
      ))}
    </div>
  );
}

/**
 * One placeholder message row. The virtual list draws these for rows whose
 * page hasn't arrived yet; `index` varies the subject width.
 */
export function MessageSkeletonRow({ index }: { index: number }) {
  return (
    <div
      data-slot="list-skeleton-row"
      aria-hidden
      className="flex h-(--row-height) items-center gap-3 px-4"
    >
      <span className="size-4 shrink-0" />
      <Skeleton className="h-3 w-32 shrink-0" />
      <Skeleton className={cn("h-3", subjectWidths[index % subjectWidths.length])} />
      <Skeleton className="ml-auto h-3 w-10 shrink-0" />
    </div>
  );
}

function FolderSkeleton({
  rows,
  label,
  className,
}: Required<Pick<ListSkeletonProps, "rows" | "label">> & { className?: string | undefined }) {
  return (
    <div
      data-slot="list-skeleton"
      data-shape="folder"
      role="status"
      aria-label={label}
      aria-busy
      className={cn("flex flex-col gap-0.5", className)}
    >
      {Array.from({ length: rows }, (_, i) => (
        <div
          key={i}
          data-slot="list-skeleton-row"
          className="flex h-(--sidebar-row-height) items-center gap-3 px-4"
        >
          <Skeleton className="size-5 shrink-0" />
          <Skeleton className={cn("h-3", folderWidths[i % folderWidths.length])} />
        </div>
      ))}
    </div>
  );
}
