// design-ref: attachment-chip, dialog, toast | attachment-chip__embed-cards__light__01 (Wikis cards in a wrapping row under a muted heading); U1 attachment icon; alert-dialog primitive for "open a program?"; sonner toast primitive for "Saved to …"
import type { AttachmentView } from "@/shared/core-client";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogTitle,
  Button,
  cn,
  Icon,
} from "@/shared/design-system";

import { useReaderInset } from "../reader-inset";
import { AttachmentChip } from "./attachment-chip";
import { listedAttachments, listSummary } from "./attachment-list.logic";
import { useAttachmentActions, type PendingOpen } from "./use-attachment-actions";

export interface AttachmentListProps {
  messageId: number;
  attachments: readonly AttachmentView[];
  thumbnailUrl: (id: number) => string;
}

// ANCHOR: attachment_list
/** The message's attachments under the body: a count and total size, Save all, and one chip each. */
export function AttachmentList({ messageId, attachments, thumbnailUrl }: AttachmentListProps) {
  const actions = useAttachmentActions(messageId);
  const listed = listedAttachments(attachments);
  const inset = useReaderInset();
  if (listed.length === 0) return null;
  return (
    <section
      aria-label="Attachments"
      className={cn("border-t border-divider pt-4", inset.mx, inset.attachmentsY)}
    >
      <div className="mb-3 flex items-center gap-2 text-sm text-text-muted">
        <Icon name="attachment" size="sm" />
        <span className="flex-1">{listSummary(listed)}</span>
        <Button variant="ghost" size="sm" onClick={() => void actions.saveAll()}>
          Save all
        </Button>
      </div>
      <ul className="flex flex-wrap gap-3">
        {listed.map((attachment) => (
          <li key={attachment.id}>
            <AttachmentChip
              attachment={attachment}
              thumbnailUrl={thumbnailUrl(attachment.id)}
              onOpen={() => void actions.open(attachment.id)}
              onSaveAs={() => void actions.saveAs(attachment)}
              onSaveAll={() => void actions.saveAll()}
            />
          </li>
        ))}
      </ul>
      <ConfirmOpen
        pending={actions.pending}
        onConfirm={actions.confirmPending}
        onCancel={actions.cancelPending}
      />
    </section>
  );
}
// ANCHOR_END: attachment_list

interface ConfirmOpenProps {
  pending: PendingOpen | null;
  onConfirm: () => void;
  onCancel: () => void;
}

function ConfirmOpen({ pending, onConfirm, onCancel }: ConfirmOpenProps) {
  return (
    <AlertDialog
      open={pending !== null}
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
    >
      <AlertDialogContent>
        <AlertDialogTitle>Open {pending?.fileName}?</AlertDialogTitle>
        <AlertDialogDescription>
          This file can run as a program on your computer. Open it only if you trust the sender.
        </AlertDialogDescription>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction variant="danger" onClick={onConfirm}>
            Open
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
