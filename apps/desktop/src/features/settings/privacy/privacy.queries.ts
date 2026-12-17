import { defineQueryKeys, registerInvalidation } from "@/shared/core-client";

export const privacyKeys = defineQueryKeys("privacy", {
  remotePermissions: () => [],
});

// Allowing remote content from the reader adds a row here.
registerInvalidation("RemoteContentChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: privacyKeys.all });
});
