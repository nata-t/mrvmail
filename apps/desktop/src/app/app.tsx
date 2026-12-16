// design-ref: app-frame, loading-state | app-shell.tsx with the tab strip in the title-bar strip and the tabs below; list-skeleton while the session loads
import { Providers } from "@/app/providers";
import { AppShell } from "@/features/app-shell";
import { CommandPalette } from "@/features/command-palette";
import { ImportDialog } from "@/features/import";
import { ShortcutsSheet } from "@/features/shortcuts-sheet";
import { TabBar, TabHost, useSessionPersistence } from "@/features/tabs";
import { ListSkeleton } from "@/shared/design-system";
import { shortcutRegistry } from "@/shared/keyboard";

import type { Boot } from "./boot";
import { registerAppCommands, ThemeCommands } from "./register-commands";
import { firstTab, registerAppTabTypes } from "./tab-types";

registerAppTabTypes();
registerAppCommands();
shortcutRegistry.assertNoConflicts();

/** The window's tabs, restored from the last session before they show. */
function Tabs() {
  const ready = useSessionPersistence({ first: firstTab });
  return (
    <AppShell tabBar={ready ? <TabBar /> : null}>
      {ready ? <TabHost /> : <ListSkeleton label="Restoring your tabs" className="p-3" />}
      {ready && <CommandPalette />}
      {ready && <ShortcutsSheet />}
      {ready && <ImportDialog />}
    </AppShell>
  );
}

export function App({ boot }: { boot?: Boot }) {
  return (
    <Providers transport={boot?.transport} queryClient={boot?.queryClient} theme={boot?.theme}>
      <ThemeCommands />
      <Tabs />
    </Providers>
  );
}
