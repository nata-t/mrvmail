// design-ref: import-wizard, dialog, error-state | the design system's dialog at the palette's width; fig:SMhKvO:2:21042 heading with a short muted line under it ("Import from Evernote, instantly"); ErrorState for a failed import
import { useCallback } from "react";

import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  ErrorState,
} from "@/shared/design-system";

import { ImportForm } from "./import-form";
import { ImportProgress } from "./import-progress";
import { useImportDialogStore } from "./import.store";
import { useImportJob } from "./use-import-job";

const DESCRIPTION = {
  choose: "Messages are copied into Local Folders. Nothing is changed at the source.",
  running: "Copying messages into Local Folders.",
  failed: "Nothing more was copied. Messages imported before the problem stay.",
  resumed: "The app closed during this import, so it carries on where it stopped.",
} as const;

// ANCHOR: import_dialog
/** Mounted once: an import keeps running, and still ends with a toast, while it is closed. */
export function ImportDialog() {
  const { open, setOpen } = useImportDialogStore();
  const close = useCallback(() => {
    setOpen(false);
  }, [setOpen]);
  const job = useImportJob(close);
  const { phase } = job;
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent className="max-w-(--command-palette-width)">
        <div className="flex flex-col gap-1">
          <DialogTitle>Import mail</DialogTitle>
          <DialogDescription>
            {DESCRIPTION[phase.step === "running" && phase.resumed ? "resumed" : phase.step]}
          </DialogDescription>
        </div>
        {phase.step === "choose" && <ImportForm onStart={(source) => void job.start(source)} />}
        {phase.step === "running" && (
          <ImportProgress done={phase.done} total={phase.total} onCancel={job.cancel} />
        )}
        {phase.step === "failed" && (
          <ErrorState
            size="inline"
            title="The import stopped"
            body={phase.message}
            onRetry={job.reset}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}
// ANCHOR_END: import_dialog
