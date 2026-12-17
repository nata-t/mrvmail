// design-ref: thread-view, loading-state, error-state | the reader alone in its window (TB messageWindow.xhtml); list-skeleton while it loads; ErrorState with the U2 sync-error drawing when the message can't be found
import { toCoreError } from "@/shared/core-client";
import { ErrorState, ListSkeleton } from "@/shared/design-system";

import { Reader } from "../reader";
import { useMessageDetail } from "../use-message-detail";
import { rowFromDetail } from "./row-from-detail.logic";

// ANCHOR: reader_window
/** A message in its own window: the reader, showing only that message. */
export function ReaderWindow({ messageId }: { messageId: number }) {
  const detail = useMessageDetail(messageId);
  if (detail.isPending) return <ListSkeleton label="Opening the message" className="p-6" />;
  if (detail.isError) {
    return (
      <ErrorState title="This message can't be opened" body={toCoreError(detail.error).message} />
    );
  }
  return (
    <main className="h-screen bg-background">
      <Reader message={rowFromDetail(detail.data)} show="message" />
    </main>
  );
}
// ANCHOR_END: reader_window
