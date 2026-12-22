import type {
  AccountDetails,
  AccountSummary,
  CoreEventPayload,
  IdentityView,
  ServerView,
  Value,
} from "./bindings";
import { CoreRequestError } from "./core-error";
import {
  MOCK_UNREACHABLE_HOST_SUFFIX,
  mockAccountDetails,
  mockAccountSettings,
  mockIdentitySettings,
} from "./mock-account-settings.fixtures";
import type { Transport } from "./transport";

type AccountSettingsCalls = Pick<
  Transport,
  | "accountDetails"
  | "accountUpdateServer"
  | "accountUpdateIdentity"
  | "accountSettingSet"
  | "identitySettingSet"
  | "accountSetPassword"
  | "accountRemove"
  | "accountRename"
>;

/** The longest account name the core takes (`MAX_ACCOUNT_NAME`). */
const MAX_ACCOUNT_NAME = 100;

export interface MockAccountSettingsOptions {
  /** The account list `accountsList` answers from; a removal takes the account out. */
  accounts: AccountSummary[];
  emit: (event: CoreEventPayload) => void;
  /** Accounts removed so far, so the folder tree drops their roots as the core's cascade does. */
  removed: Set<number>;
  /** Accounts renamed so far, so the folder tree's roots carry the new names. */
  renamed: Map<number, string>;
  /** The servers whose password was changed; the passwords themselves are never kept. */
  savedPasswords: number[];
}

/** The mock's accounts as the core would read them, built on first use. */
interface Book {
  options: MockAccountSettingsOptions;
  details: Map<number, AccountDetails>;
  account: (id: number) => AccountDetails;
  identity: (id: number) => { account: AccountDetails; identity: IdentityView };
  server: (id: number) => ServerView;
  changed: () => void;
}

function invalid(message: string): never {
  throw new CoreRequestError({ kind: "InvalidInput", message });
}

function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

/** The value has the same JSON type as the default (a folder may also be text). */
function sameKind(value: Value, fallback: Value): boolean {
  if (fallback === null) return value === null || (typeof value === "string" && value !== "");
  if (typeof fallback === "number") return Number.isInteger(value) && Number(value) >= 1;
  return typeof value === typeof fallback;
}

function createBook(options: MockAccountSettingsOptions): Book {
  const details = new Map<number, AccountDetails>();
  const account = (id: number): AccountDetails => {
    const found = options.accounts.find((a) => a.id === id);
    if (!found) invalid(`no account AccountId(${String(id)})`);
    if (found.kind === "local") invalid(`account AccountId(${String(id)}) has no Incoming server`);
    const known = details.get(id) ?? mockAccountDetails(found);
    details.set(id, known);
    return known;
  };
  const all = () => options.accounts.filter((a) => a.kind !== "local").map((a) => account(a.id));
  return {
    options,
    details,
    account,
    identity: (id) => {
      const owner = all().find((d) => d.identities.some((i) => i.id === id));
      const identity = owner?.identities.find((i) => i.id === id);
      if (!owner || !identity) invalid(`no identity IdentityId(${String(id)})`);
      return { account: owner, identity };
    },
    server: (id) =>
      all()
        .flatMap((d) => [d.incoming, d.outgoing])
        .find((s) => s.id === id) ?? invalid(`no server ServerId(${String(id)})`),
    changed: () => {
      options.emit({ kind: "AccountsChanged" });
    },
  };
}

function editCalls(book: Book): Pick<Transport, "accountUpdateServer" | "accountUpdateIdentity"> {
  return {
    accountUpdateServer: (patch) =>
      later(() => {
        const server = book.server(patch.server_id);
        const host = patch.host.trim().toLowerCase();
        if (host === "" || patch.port === 0) invalid("the server settings are incomplete");
        if (host.endsWith(MOCK_UNREACHABLE_HOST_SUFFIX)) {
          const side = server.role === "incoming" ? "Incoming" : "Outgoing";
          invalid(`${side} server: couldn't talk to the server: no such host`);
        }
        const { port, security, auth } = patch;
        Object.assign(server, { host, port, security, auth, username: patch.username.trim() });
        book.changed();
      }),
    accountUpdateIdentity: (patch) =>
      later(() => {
        const { account, identity } = book.identity(patch.identity_id);
        const email = patch.email.trim();
        if (!/^[^@\s]+@[^@\s]+$/.test(email)) invalid(`not an email address: "${email}"`);
        identity.name = patch.name.trim();
        identity.email = email;
        identity.reply_to = patch.reply_to.trim();
        identity.organization = patch.organization.trim();
        const summary = book.options.accounts.find((a) => a.id === account.id);
        if (summary && identity.is_default) summary.email = account.email = email;
        book.changed();
      }),
  };
}

function settingCalls(
  book: Book,
): Pick<Transport, "accountSettingSet" | "identitySettingSet" | "accountSetPassword"> {
  return {
    accountSettingSet: (id, key, value) =>
      later(() => {
        const account = book.account(id);
        if (!sameKind(value, mockAccountSettings[key])) invalid(`${key} doesn't take this value`);
        Object.assign(account.settings, { [key]: value });
        book.changed();
      }),
    identitySettingSet: (id, key, value) =>
      later(() => {
        const { identity } = book.identity(id);
        if (!sameKind(value, mockIdentitySettings[key])) invalid(`${key} doesn't take this value`);
        Object.assign(identity.settings, { [key]: value });
        book.changed();
      }),
    accountSetPassword: (serverId) =>
      later(() => {
        book.server(serverId).has_password = true;
        book.options.savedPasswords.push(serverId);
      }),
  };
}

// ANCHOR: mock_account_settings
/** Account settings and removal over the mock account list, as the core answers them. */
export function accountSettingsCalls(options: MockAccountSettingsOptions): AccountSettingsCalls {
  const book = createBook(options);
  return {
    accountDetails: (id) => later(() => structuredClone(book.account(id))),
    ...editCalls(book),
    ...settingCalls(book),
    accountRemove: (id) =>
      later(() => {
        book.account(id);
        options.accounts.splice(
          options.accounts.findIndex((a) => a.id === id),
          1,
        );
        book.details.delete(id);
        options.removed.add(id);
        book.changed();
      }),
    accountRename: (id, name) =>
      later(() => {
        const summary = options.accounts.find((a) => a.id === id);
        if (!summary) invalid(`no account AccountId(${String(id)})`);
        const trimmed = name.trim();
        if (Array.from(trimmed).length > MAX_ACCOUNT_NAME) {
          invalid(`the account name is longer than ${String(MAX_ACCOUNT_NAME)} characters`);
        }
        const next = trimmed || (summary.email ?? "Local Folders");
        summary.display_name = next;
        const known = book.details.get(id);
        if (known) known.display_name = next;
        options.renamed.set(id, next);
        book.changed();
      }),
  };
}
// ANCHOR_END: mock_account_settings
