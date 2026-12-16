import { useEffect } from "react";

import { useTransport, type JobId, type JobSummary } from "@/shared/core-client";

import { totalMessages } from "./import-dialog.logic";
import { IMPORT_JOB } from "./import.queries";
import { useImportDialogStore } from "./import.store";

/**
 * Shows a job's progress in the dialog; `before` is the message count to
 * toast against, and `progress` is given for a job resumed at start-up.
 */
export type Follow = (jobId: JobId, before: number, progress?: JobSummary) => Promise<void>;

/** An import still queued or running: one the core picked up again at start-up. */
export function unfinishedImport(jobs: readonly JobSummary[]): JobSummary | undefined {
  return jobs.find(
    (job) => job.kind === IMPORT_JOB && (job.state === "Queued" || job.state === "Running"),
  );
}

// ANCHOR: use_resumed_import
/**
 * Once, when the app opens: an import interrupted by quitting resumes by
 * itself in the core, so the dialog opens on its progress. Without this the
 * Inbox would just grow with nothing on screen. The ending toast counts what
 * arrived after the app opened.
 */
export function useResumedImport(follow: Follow): void {
  const transport = useTransport();
  useEffect(() => {
    let mounted = true;
    void transport
      .listJobs(true)
      .then((jobs) => {
        const job = unfinishedImport(jobs);
        if (!mounted || !job) return;
        return transport.listFolders().then(async (folders) => {
          await follow(job.id, totalMessages(folders), job);
          useImportDialogStore.getState().setOpen(true);
        });
      })
      // Not knowing about a resumed import only loses its progress bar; the
      // import itself goes on, and its end still refetches the folders.
      .catch(() => undefined);
    return () => {
      mounted = false;
    };
  }, [transport, follow]);
}
// ANCHOR_END: use_resumed_import
