// design-ref: import-wizard, loading-state | fig:SMhKvO:2:20909 hero (a Club drawing above the heading); U2 Office Club "project-development" (illustration-uses: importing); progress primitive
import { Button, DialogFooter, Illustration, Progress } from "@/shared/design-system";

import { formatBytes, percent } from "./import-dialog.logic";

export interface ImportProgressProps {
  done: number;
  total: number;
  onCancel: () => void;
}

/** The running import: how far, in bytes of the source, and a way to stop. */
export function ImportProgress({ done, total, onCancel }: ImportProgressProps) {
  const value = percent(done, total);
  return (
    <div className="flex flex-col gap-4">
      <Illustration name="importing" size="md" className="self-center" />
      <div className="flex flex-col gap-2">
        <Progress value={value} aria-label="Import progress" />
        <p className="text-xs text-text-muted">
          {total > 0 ? `${formatBytes(done)} of ${formatBytes(total)}` : "Reading the folders…"}
        </p>
      </div>
      <p className="text-sm text-text-muted">
        You can close this window; the import carries on, and stopping keeps what is done.
      </p>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={onCancel}>
          Stop import
        </Button>
      </DialogFooter>
    </div>
  );
}
