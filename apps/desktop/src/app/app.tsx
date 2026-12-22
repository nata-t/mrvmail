// design-ref: app-frame, loading-state, onboarding-welcome | app-shell.tsx with the tab strip in the title-bar strip and the tabs below; list-skeleton while the session loads; welcome-screen.tsx in place of the tabs on the first run
import { Providers } from "@/app/providers";
import { useWelcome, WelcomeScreen } from "@/features/account-setup";
import { AppShell } from "@/features/app-shell";
import { CommandPalette } from "@/features/command-palette";
import { ImportDialog } from "@/features/import";
import { ShortcutsSheet } from "@/features/shortcuts-sheet";
import { TabBar, TabHost, useSessionPersistence } from "@/features/tabs";
import { ListSkeleton } from "@/shared/design-system";
import { shortcutRegistry } from "@/shared/keyboard";

import type { Boot } from "./boot";
import { registerAppCommands, ThemeCommands } from "./register-commands";
import { registerAppSettingsPages } from "./settings-pages";
import { firstTab, registerAppTabTypes } from "./tab-types";

registerAppTabTypes();
registerAppSettingsPages();
registerAppCommands();
shortcutRegistry.assertNoConflicts();

/** The tab host, or the first-run welcome while there is no mail account. */
function Content({ ready, welcome }: { ready: boolean; welcome: ReturnType<typeof useWelcome> }) {
  if (!ready || welcome.pending) {
    return <ListSkeleton label="Restoring your tabs" className="p-3" />;
  }
  if (welcome.show) {
    return (
      <WelcomeScreen
        onAddAccount={welcome.addAccount}
        onUseLocalFolders={welcome.useLocalFolders}
      />
    );
  }
  return <TabHost />;
}

/** The window's tabs, restored from the last session before they show. */
function Tabs() {
  const ready = useSessionPersistence({ first: firstTab });
  const welcome = useWelcome();
  const showTabs = ready && !welcome.pending && !welcome.show;
  return (
    <AppShell tabBar={showTabs ? <TabBar /> : null}>
      <Content ready={ready} welcome={welcome} />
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
