// design-ref: app-frame | U4 fig:Ml8zBe:1:132 (page canvas and column only, Phase 1); the frame itself is AppShell
import { Providers } from "@/app/providers";
import { AppShell } from "@/features/app-shell";
import { AppStatus } from "@/features/app-status";
import { DesignPreview, wantsDesignPreview } from "@/features/design-preview";
import { Reader } from "@/features/reader";
import { Button, Icon } from "@/shared/design-system";

import { MailWorkspace } from "./mail-workspace";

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
          {/* The status card sits under the reader's empty state until it
              moves to Settings → About in 3.7.5. */}
          <MailWorkspace
            reader={(message) =>
              message ? (
                <Reader message={message} />
              ) : (
                <div className="flex h-full flex-col overflow-y-auto">
                  <Reader message={null} />
                  <div className="mx-auto w-full max-w-3xl px-6 pb-8">
                    <AppStatus />
                  </div>
                </div>
              )
            }
          />
          {import.meta.env.DEV && <DevPreviewButton />}
        </AppShell>
      )}
    </Providers>
  );
}
