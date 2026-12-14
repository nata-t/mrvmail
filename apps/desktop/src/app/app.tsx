// design-ref: app-frame | U4 fig:Ml8zBe:1:132 (page canvas and column only, Phase 1); the frame itself is AppShell
import { Providers } from "@/app/providers";
import { AppShell } from "@/features/app-shell";
import { AppStatus } from "@/features/app-status";
import { DesignPreview, wantsDesignPreview } from "@/features/design-preview";
import { MessagePane } from "@/features/message-list";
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
          {/* The reader fills in 3.4.5; the status card moves to Settings →
              About in 3.7.5. */}
          <MailWorkspace
            list={(folder) => <MessagePane folder={folder} />}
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
