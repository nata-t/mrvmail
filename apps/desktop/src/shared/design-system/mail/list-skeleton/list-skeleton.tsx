// design-ref: loading-state, inbox-row | inbox-list__default__light__01 row layout (dot slot, sender ≈ 340, subject, date; rows --row-height) as still placeholder blocks
import { cn } from "../../cn";
import { Skeleton } from "../../primitives/skeleton";

// Widths vary a little per row, so the list reads as text, not a grid.
const subjectWidths = ["w-3/5", "w-2/5", "w-1/2", "w-2/3", "w-1/3"];

export interface ListSkeletonProps {
  rows?: number;
  /** What is loading, for screen readers. */
  label?: string;
  className?: string;
}

/** Placeholder message rows, each the height of an inbox row (--row-height). */
export function ListSkeleton({
  rows = 8,
  label = "Loading messages",
  className,
}: ListSkeletonProps) {
  return (
    <div
      data-slot="list-skeleton"
      role="status"
      aria-label={label}
      aria-busy
      className={cn("flex flex-col", className)}
    >
      {Array.from({ length: rows }, (_, i) => (
        <div
          key={i}
          data-slot="list-skeleton-row"
          className="flex h-(--row-height) items-center gap-3 px-4"
        >
          <span className="size-4 shrink-0" />
          <Skeleton className="h-3 w-32 shrink-0" />
          <Skeleton className={cn("h-3", subjectWidths[i % subjectWidths.length])} />
          <Skeleton className="ml-auto h-3 w-10 shrink-0" />
        </div>
      ))}
    </div>
  );
}
