import { folderKeys } from "@/features/folder-tree";
import { registerInvalidation } from "@/shared/core-client";

/** The `job_kind` of an import. */
export const IMPORT_JOB = "import_mailbox";

// ANCHOR: import_finished_rule
// An import adds folders and messages, so its end refetches the folder tree,
// even when it failed or was cancelled midway: committed batches stay.
registerInvalidation("JobFinished", (event, queryClient) => {
  if (event.job_kind === IMPORT_JOB) {
    void queryClient.invalidateQueries({ queryKey: folderKeys.all });
  }
});
// ANCHOR_END: import_finished_rule
