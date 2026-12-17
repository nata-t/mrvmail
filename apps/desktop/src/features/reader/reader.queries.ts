import { defineQueryKeys, registerInvalidation } from "@/shared/core-client";

export const readerKeys = defineQueryKeys("reader", {
  detail: (id: number) => [id],
});

// The header fields shown and the body chosen follow the `reading.*` settings.
registerInvalidation("SettingChanged", (event, queryClient) => {
  if (event.key.startsWith("reading.")) {
    void queryClient.invalidateQueries({ queryKey: readerKeys.all });
  }
});
