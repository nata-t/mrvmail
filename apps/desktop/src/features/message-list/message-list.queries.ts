import type { QueryClient } from "@tanstack/react-query";

import {
  defineQueryKeys,
  registerInvalidation,
  type ViewHandle,
  type ViewOptions,
} from "@/shared/core-client";

export const messageListKeys = defineQueryKeys("messageList", {
  /** One page of rows (`PAGE_SIZE` rows, virtual-rows.logic.ts). */
  window: (handle: ViewHandle, page: number) => [handle, page],
  count: (handle: ViewHandle) => [handle],
});

/** Panorama's defaults (`LiveView.h`): newest first, not threaded. */
export const defaultViewOptions: ViewOptions = {
  sort: "Date",
  descending: true,
  grouping: "Unthreaded",
};

/** Refetches a view's pages (every one) and its count. */
export function invalidateView(queryClient: QueryClient, handle: ViewHandle): void {
  const windows = [...messageListKeys.all, "window", handle];
  void queryClient.invalidateQueries({ queryKey: windows });
  void queryClient.invalidateQueries({ queryKey: messageListKeys.count(handle) });
}

// ANCHOR: messages_changed_rule
// A view changed: refetch its windows (every page) and its count.
registerInvalidation("MessagesChanged", (event, queryClient) => {
  for (const handle of event.view_ids) invalidateView(queryClient, handle);
});
// ANCHOR_END: messages_changed_rule
