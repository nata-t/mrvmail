// design-ref: thread-view | U5 (Page 1 document column: blocks 56 apart)
import { LabelPillPreview, SenderAvatarPreview } from "@/shared/design-system";

import { PreviewEntry } from "../primitives/preview-grid";

/** Every mail building block (shared/design-system/mail/), each in both themes. */
export function MailBlocksSection() {
  return (
    <div className="flex flex-col gap-14">
      <PreviewEntry title="Sender avatar">
        <SenderAvatarPreview />
      </PreviewEntry>
      <PreviewEntry title="Label pill">
        <LabelPillPreview />
      </PreviewEntry>
    </div>
  );
}
