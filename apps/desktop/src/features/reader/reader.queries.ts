import { defineQueryKeys, registerInvalidation } from "@/shared/core-client";

export const readerKeys = defineQueryKeys("reader", {
  detail: (id: number) => [id],
  thread: (id: number) => [id],
});

// The header fields shown and the body chosen follow the `reading.*` settings;
// the remote-content banner follows `privacy.remote_content.*`.
registerInvalidation("SettingChanged", (event, queryClient) => {
  if (event.key.startsWith("reading.") || event.key.startsWith("privacy.remote_content.")) {
    void queryClient.invalidateQueries({ queryKey: readerKeys.all });
  }
});

// Allowing or removing remote content changes the detail's banner.
registerInvalidation("RemoteContentChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: readerKeys.all });
});

// A body that just arrived replaces the stored envelope with the full
// header (To, Cc, …) and the real part outline (9.7, 10.4.5). Only that
// message: the prefetch job reports thousands.
registerInvalidation("MessageBodyReady", (event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: readerKeys.detail(event.id) });
});
