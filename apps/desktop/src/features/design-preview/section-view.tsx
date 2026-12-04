// design-ref: app-frame | U4, U5 (Page 1 document column)
import type { PreviewSection } from "./design-preview.logic";
import { IconGallery } from "./galleries/icon-gallery";
import { IllustrationGallery } from "./galleries/illustration-gallery";
import { LibraryBrowser } from "./library/library-browser";
import { MailBlocksSection } from "./mail-blocks/mail-blocks-section";
import { PrimitivesSection } from "./primitives/primitives-section";

export interface SectionViewProps {
  section: PreviewSection;
  /** Opens a picture in the reference overlay. */
  onOpenReference: (key: string, url: string) => void;
}

/** The open section's content; sections not built yet name the step that fills them. */
export function SectionView({ section, onOpenReference }: SectionViewProps) {
  switch (section.id) {
    case "icons":
      return <IconGallery />;
    case "illustrations":
      return <IllustrationGallery />;
    case "primitives":
      return <PrimitivesSection />;
    case "mail-blocks":
      return <MailBlocksSection />;
    case "library":
      return <LibraryBrowser onOpen={onOpenReference} />;
    default:
      return (
        <p className="text-sm text-text-muted">
          {section.label} arrives in step {section.step}.
        </p>
      );
  }
}
