// design-ref: app-frame | U4 fig:Ml8zBe:1:132 (page canvas and column only, Phase 1); the frame itself is AppShell
import { Providers } from "@/app/providers";
import { AppShell } from "@/features/app-shell";
import { AppStatus } from "@/features/app-status";
import { defaultPaneLayout, ThreePane } from "@/features/three-pane";
import { DesignPreview, wantsDesignPreview } from "@/features/design-preview";
import { Button, Icon } from "@/shared/design-system";

// ANCHOR: preview_route
// The Design Preview is a dev tool: only `vite` dev builds can open it. It
// becomes a tab type in Phase 3.
const showPreview = import.meta.env.DEV && wantsDesignPreview(window.location.search);
// ANCHOR_END: preview_route

function DevPreviewButton() {
  return (
    <Button asChild variant="ghost" size="sm" className="fixed right-4 bottom-4">
      <a href="?view=design-preview">
        <Icon name="views" size="sm" />
        Design preview
      </a>
    </Button>
  );
}

export function App() {
  return (
    <Providers>
      {showPreview ? (
        <DesignPreview />
      ) : (
        <AppShell>
          {/* Slots fill in 3.3 (sidebar) and 3.4 (list, reader); the status card
              moves to Settings → About in 3.7.5. */}
          <ThreePane
            layout={defaultPaneLayout}
            sidebar={null}
            list={null}
            reader={
              <div className="mx-auto max-w-3xl px-6 pt-16">
                <AppStatus />
              </div>
            }
          />
          {import.meta.env.DEV && <DevPreviewButton />}
        </AppShell>
      )}
    </Providers>
  );
}
