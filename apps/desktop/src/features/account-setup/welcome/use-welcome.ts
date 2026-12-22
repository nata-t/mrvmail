import { useCallback } from "react";
import { z } from "zod";

import { useTabsStore } from "@/features/tabs";
import { useSetting } from "@/shared/core-client";

import { accountSetupTabType } from "../account-setup-tab.definition";
import { useAccounts } from "../accounts.queries";
import { openAccountSetup } from "../open-account-setup";
import { showsWelcome } from "./welcome.logic";

/** `ui.welcome`: the user chose to keep mail in Local Folders only. */
const welcomeSchema = z.object({ localFoldersOnly: z.boolean() });
const notChosen = { localFoldersOnly: false };

export interface Welcome {
  /** Still reading the accounts or the setting: show neither the welcome nor the tabs. */
  pending: boolean;
  show: boolean;
  addAccount: () => void;
  useLocalFolders: () => void;
}

/** Whether the first-run welcome shows, and its two choices. */
export function useWelcome(): Welcome {
  const accounts = useAccounts();
  const [setting, save, status] = useSetting("ui.welcome", welcomeSchema, notChosen);
  const addingAccount = useTabsStore((state) =>
    state.tabs.some((tab) => tab.type === accountSetupTabType.type),
  );
  const useLocalFolders = useCallback(() => {
    save({ localFoldersOnly: true });
  }, [save]);
  const pending = accounts.isPending || status.isLoading;
  const show =
    !pending &&
    accounts.isSuccess &&
    showsWelcome({ accounts: accounts.data, ...setting, addingAccount });
  const addAccount = useCallback(() => {
    openAccountSetup();
  }, []);
  return { pending, show, addAccount, useLocalFolders };
}
