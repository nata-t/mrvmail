import type { QueryClient } from "@tanstack/react-query";

import { accountKeys } from "@/features/account-setup";
import { folderKeys } from "@/features/folder-tree";
import {
  createQueryClient,
  createTransport,
  settingsKeys,
  type JsonValue,
  type Transport,
} from "@/shared/core-client";
import type { ThemeSettings } from "@/shared/design-system";

import { themeFromSetting } from "./theme-setting";
import type { WindowRoute } from "./window-route";

export interface Boot {
  transport: Transport;
  queryClient: QueryClient;
  theme: Partial<ThemeSettings>;
}

/**
 * The settings the first screen reads: the theme, the open tabs (tabs),
 * the pane sizes (three-pane) and the first-run choice (account-setup). Read here, at once, they don't wait for one
 * another as each component mounts.
 */
const FIRST_SCREEN_SETTINGS = ["ui.theme", "ui.tabs", "ui.panes", "ui.welcome"] as const;

// ANCHOR: boot
/**
 * What the window needs before its first render: the transport, the query
 * cache and the saved theme. The folder list and the first screen's settings
 * are asked for at once, side by side, and land in the cache the components
 * read from, so the Inbox can open without waiting on a chain of round trips
 * (B1, B2).
 */
export async function boot(window: WindowRoute["kind"] = "main"): Promise<Boot> {
  const transport = createTransport();
  const queryClient = createQueryClient();
  // A reader window shows no folders, and may not ask for them (reader-window.json).
  if (window === "main") {
    // The welcome screen shows instead of the tabs when there is no mail
    // account; each account's tree follows at once. A failure here is left
    // for the component's own query to show.
    queryClient
      .query({ queryKey: accountKeys.list(), queryFn: () => transport.accountsList() })
      .then((accounts) => {
        for (const account of accounts) {
          queryClient
            .query({
              queryKey: folderKeys.account(account.id),
              queryFn: () => transport.foldersTree(account.id),
            })
            .catch(() => undefined);
        }
      })
      .catch(() => undefined);
  }
  const [theme] = FIRST_SCREEN_SETTINGS.map((key) =>
    queryClient
      .query({
        queryKey: settingsKeys.value("app", key),
        queryFn: () => transport.settingsGet("app", key),
      })
      .catch((): JsonValue | null => null),
  );
  return { transport, queryClient, theme: themeFromSetting(await theme) };
}
// ANCHOR_END: boot
