// design-ref: loading-state, error-state, sidebar | list-skeleton.tsx (folder rows) and error-state.tsx (inline size, sync-error drawing from U2) inside the sidebar's padding (8 at the sides, 16 top and bottom)
import { ErrorState, ListSkeleton } from "@/shared/design-system";

/** The sidebar while the folder tree loads. */
export function FoldersLoading() {
  return <ListSkeleton shape="folder" rows={8} label="Loading folders" className="px-2 py-4" />;
}

/** The sidebar when the folder tree failed to load; "Try again" refetches. */
export function FoldersError({ message, onRetry }: { message: string; onRetry: () => void }) {
  return (
    <div className="px-2 py-4">
      <ErrorState size="inline" title="Folders didn't load" body={message} onRetry={onRetry} />
    </div>
  );
}
