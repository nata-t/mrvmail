import type { AccountSummary, CoreInfo } from "./bindings";
import { DEMO_ACCOUNTS } from "./demo/demo-folders";

/** Values browser mode shows, recognisably fake so nobody mistakes them for real data. */
export const mockCoreInfo: CoreInfo = {
  version: "0.1.0-mock",
  data_dir: "/mock/app.mrvmail.desktop",
  schema_version: 1,
  db_size_bytes: 20_480,
};

/** The demo mailbox's accounts, as IMAP accounts named by their address. */
export const mockAccounts: AccountSummary[] = DEMO_ACCOUNTS.map((account) => ({
  id: account.id,
  kind: "imap",
  display_name: account.email,
  email: account.email,
}));

export interface MockFixtures {
  coreInfo: CoreInfo;
  /** What `accountsList` returns; `[]` shows the first-run welcome screen. */
  accounts: AccountSummary[];
}

export const defaultMockFixtures: MockFixtures = { coreInfo: mockCoreInfo, accounts: mockAccounts };
