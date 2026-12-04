// design-ref: app-frame, sidebar, thread-view | U4, U5 (Page 1 layout, fig:Ml8zBe:1:132)
import { previewSections, type PreviewSection } from "./design-preview.logic";
import { PreviewNav } from "./nav/preview-nav";
import { PreviewToolbar } from "./toolbar/preview-toolbar";
import { useDesignPreview } from "./use-design-preview";

// Sections not built yet say which step fills them in.
function SectionPending({ section }: { section: PreviewSection }) {
  return (
    <p className="text-sm text-text-muted">
      {section.label} arrives in step {section.step}.
    </p>
  );
}

/** Dev-only screen showing the whole design system (Phase 2.6). */
export function DesignPreview() {
  const { section, select } = useDesignPreview();
  return (
    <div className="flex min-h-screen bg-surface-base text-text-primary">
      <PreviewNav sections={previewSections} current={section.id} onSelect={select} />
      <div className="flex min-w-0 flex-1 flex-col">
        <PreviewToolbar title={section.label} />
        <main aria-label={section.label} className="flex-1 overflow-auto p-6">
          <SectionPending section={section} />
        </main>
      </div>
    </div>
  );
}
