// design-ref: app-frame | U4, U5 (Page 1 document column)
import type { ReactElement } from "react";

import type { PreviewSection } from "./design-preview.logic";
import { IconGallery } from "./galleries/icon-gallery";
import { IllustrationGallery } from "./galleries/illustration-gallery";
import { LibraryBrowser } from "./library/library-browser";
import { MailBlocksSection } from "./mail-blocks/mail-blocks-section";
import { PrimitivesSection } from "./primitives/primitives-section";
import { ColorsSection } from "./tokens-colors/colors-section";
import { MotionSection } from "./tokens-motion/motion-section";
import { RadiusShadowSection } from "./tokens-radius-shadow/radius-shadow-section";
import { SpaceSection } from "./tokens-space/space-section";
import { TypeSection } from "./tokens-type/type-section";

// The sections that need no props, by id.
const sections: Partial<Record<string, () => ReactElement>> = {
  colors: ColorsSection,
  type: TypeSection,
  space: SpaceSection,
  "radius-shadow": RadiusShadowSection,
  motion: MotionSection,
  icons: IconGallery,
  illustrations: IllustrationGallery,
  primitives: PrimitivesSection,
  "mail-blocks": MailBlocksSection,
};

export interface SectionViewProps {
  section: PreviewSection;
  /** Opens a picture in the reference overlay. */
  onOpenReference: (key: string, url: string) => void;
}

/** The open section's content; sections not built yet name the step that fills them. */
export function SectionView({ section, onOpenReference }: SectionViewProps) {
  const Section = sections[section.id];
  if (section.id === "library") {
    return <LibraryBrowser onOpen={onOpenReference} />;
  }
  if (Section) {
    return <Section />;
  }
  return (
    <p className="text-sm text-text-muted">
      {section.label} arrives in step {section.step}.
    </p>
  );
}
