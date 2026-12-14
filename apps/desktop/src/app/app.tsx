// design-ref: app-frame | app-shell.tsx with the tab strip in the title-bar strip and the tabs below
import { Providers } from "@/app/providers";
import { AppShell } from "@/features/app-shell";
import { TabBar, TabHost } from "@/features/tabs";

import { openFirstMailTab, registerAppTabTypes } from "./tab-types";

registerAppTabTypes();
// TODO(phase-3.5.6): restore the saved session instead.
openFirstMailTab();

export function App() {
  return (
    <Providers>
      <AppShell tabBar={<TabBar />}>
        <TabHost />
      </AppShell>
    </Providers>
  );
}
