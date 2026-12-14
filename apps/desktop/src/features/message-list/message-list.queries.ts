import {
  defineQueryKeys,
  registerInvalidation,
  type ViewHandle,
  type ViewOptions,
} from "@/shared/core-client";

export const messageListKeys = defineQueryKeys("messageList", {
  /** One page of rows; a page is `WINDOW_SIZE` rows. */
  window: (handle: ViewHandle, page: number) => [handle, page],
  count: (handle: ViewHandle) => [handle],
});

/** Rows per window. The first window only, until virtualization (4.8.3). */
export const WINDOW_SIZE = 200;

/** Panorama's defaults (`LiveView.h`): newest first, not threaded. */
export const defaultViewOptions: ViewOptions = {
  sort: "Date",
  descending: true,
  grouping: "Unthreaded",
};

// ANCHOR: messages_changed_rule
// A view changed: refetch its windows (every page) and its count.
registerInvalidation("MessagesChanged", (event, queryClient) => {
  for (const handle of event.view_ids) {
    const windows = [...messageListKeys.all, "window", handle];
    void queryClient.invalidateQueries({ queryKey: windows });
    void queryClient.invalidateQueries({ queryKey: messageListKeys.count(handle) });
  }
});
// ANCHOR_END: messages_changed_rule
