import { useState } from "react";

import { toCoreError, useTransport, type AttachmentView } from "@/shared/core-client";
import { toast } from "@/shared/design-system";

/** An attachment that could run as a program, waiting for the user's yes. */
export interface PendingOpen {
  id: number;
  fileName: string;
}

// ANCHOR: use_attachment_actions
/**
 * Open, Save as… and Save all for one message's attachments, with a toast
 * for each result. Opening a program waits in `pending` until confirmed.
 */
export function useAttachmentActions(messageId: number) {
  const transport = useTransport();
  const [pending, setPending] = useState<PendingOpen | null>(null);
  /** Runs one action; a failure becomes a toast with the core's message. */
  const run = (work: () => Promise<void>) =>
    work().catch((thrown: unknown) => {
      toast(toCoreError(thrown).message);
    });

  const open = (id: number, confirmed = false) =>
    run(async () => {
      const outcome = await transport.openAttachment(id, confirmed);
      if (outcome.kind === "needs_confirmation") setPending({ id, fileName: outcome.file_name });
    });
  const saveAs = (attachment: AttachmentView) =>
    run(async () => {
      const title = "Save attachment";
      const path = await transport.pickSavePath({ title, defaultName: attachment.file_name });
      if (path === null) return;
      await transport.saveAttachment(attachment.id, path);
      toast(`Saved to ${path}`);
    });
  const saveAll = () =>
    run(async () => {
      const dir = await transport.pickPath({ directory: true, title: "Save all attachments" });
      if (dir === null) return;
      await transport.saveAllAttachments(messageId, dir);
      toast(`Saved to ${dir}`);
    });
  const confirmPending = () => {
    if (pending) void open(pending.id, true);
    setPending(null);
  };
  const cancelPending = () => {
    setPending(null);
  };
  return { open, saveAs, saveAll, pending, confirmPending, cancelPending };
}
// ANCHOR_END: use_attachment_actions
