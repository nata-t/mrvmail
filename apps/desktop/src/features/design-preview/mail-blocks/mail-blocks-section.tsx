// design-ref: thread-view | U5 (Page 1 document column: blocks 56 apart)
import {
  CountBadgePreview,
  EmptyStatePreview,
  ErrorStatePreview,
  IconButtonPreview,
  KbdHintPreview,
  LabelPillPreview,
  ListSkeletonPreview,
  SenderAvatarPreview,
  UnreadDotPreview,
} from "@/shared/design-system";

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
      <PreviewEntry title="Unread dot">
        <UnreadDotPreview />
      </PreviewEntry>
      <PreviewEntry title="Count badge">
        <CountBadgePreview />
      </PreviewEntry>
      <PreviewEntry title="Keyboard hint">
        <KbdHintPreview />
      </PreviewEntry>
      <PreviewEntry title="Empty state">
        <EmptyStatePreview />
      </PreviewEntry>
      <PreviewEntry title="Error state">
        <ErrorStatePreview />
      </PreviewEntry>
      <PreviewEntry title="List skeleton">
        <ListSkeletonPreview />
      </PreviewEntry>
      <PreviewEntry title="Icon button">
        <IconButtonPreview />
      </PreviewEntry>
    </div>
  );
}
