// design-ref: app-frame | U4 fig:Ml8zBe:1:174 (Page 2: chrome on --sidebar against the --background canvas, 1px --border-subtle edge), app-frame__notion-page-2__light__01, reader-split__selected__light__01 (no in-app title bar: the window keeps its own decorations); tab-bar strip derived (missing-reference)
import type { ReactNode } from "react";

export interface AppShellProps {
  /** The tab strip (3.5.3). */
  tabBar?: ReactNode;
  /** The open tabs (3.5.4). */
  children: ReactNode;
}

// ANCHOR: app_shell
/**
 * The window frame: a title-bar strip that holds the tab bar, and the tab
 * host filling the rest. The system draws the window's own title bar, so
 * the strip only carries our chrome, on the sidebar's fill.
 */
export function AppShell({ tabBar, children }: AppShellProps) {
  return (
    <div className="flex h-screen flex-col overflow-hidden bg-background text-foreground">
      <header
        data-slot="title-bar"
        className="flex shrink-0 items-end border-b border-border-subtle bg-sidebar"
      >
        {tabBar}
      </header>
      <main data-slot="tab-host" className="relative min-h-0 flex-1">
        {children}
      </main>
    </div>
  );
}
// ANCHOR_END: app_shell
