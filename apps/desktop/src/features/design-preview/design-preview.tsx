// design-ref: app-frame, sidebar, thread-view | U4, U5 (Page 1 layout, fig:Ml8zBe:1:132)
import { previewSections } from "./design-preview.logic";
import { PreviewNav } from "./nav/preview-nav";
import { OverlayControls } from "./overlay/overlay-controls";
import { OverlayStage } from "./overlay/overlay-stage";
import { useOverlay } from "./overlay/use-overlay";
import { SectionView } from "./section-view";
import { PreviewToolbar } from "./toolbar/preview-toolbar";
import { useDesignPreview } from "./use-design-preview";

/** Dev-only screen showing the whole design system (Phase 2.6). */
export function DesignPreview() {
  const { section, select } = useDesignPreview();
  const overlay = useOverlay();
  return (
    <div className="flex h-screen overflow-hidden bg-surface-base text-text-primary">
      <PreviewNav sections={previewSections} current={section.id} onSelect={select} />
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <PreviewToolbar
          title={section.label}
          overlayOn={overlay.enabled}
          onToggleOverlay={() => {
            overlay.setEnabled(!overlay.enabled);
          }}
        />
        {overlay.enabled && <OverlayControls overlay={overlay} />}
        <main aria-label={section.label} className="min-h-0 flex-1 overflow-auto p-6">
          <OverlayStage overlay={overlay}>
            <SectionView
              section={section}
              onOpenReference={(key, url) => {
                overlay.chooseImage(key, url);
                overlay.setEnabled(true);
              }}
            />
          </OverlayStage>
        </main>
      </div>
    </div>
  );
}
