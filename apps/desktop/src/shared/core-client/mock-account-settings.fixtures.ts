import type {
  AccountDetails,
  AccountSettings,
  AccountSummary,
  IdentitySettings,
  ServerView,
} from "./bindings";
import { mockOAuthProvider } from "./mock-account-setup.fixtures";

/** A host that fails the re-check when a server is saved: as if nothing answered there. */
export const MOCK_UNREACHABLE_HOST_SUFFIX = ".invalid";

/** The core's defaults (`mrv-accounts` `settings/keys.rs`), which follow Thunderbird's. */
export const mockAccountSettings: AccountSettings = {
  "server.check_on_startup": true,
  "server.check_every_minutes": 10,
  "imap.use_idle": true,
  "imap.delete_model": "move_to_trash",
  "imap.trash_folder": "Trash",
  "imap.use_subscription": true,
  "imap.max_connections": 5,
  "imap.cleanup_inbox_on_exit": false,
  "server.empty_trash_on_exit": false,
  "smtp.description": "",
  "sync.prefetch_enabled": true,
  "sync.prefetch_max_age_days": 0,
  "sync.prefetch_max_message_kb": 0,
  "sync.full_fetch_max_kb": 2048,
};

/** The core's identity defaults (`settings/identity_keys.rs`). */
export const mockIdentitySettings: IdentitySettings = {
  "copies.fcc_enabled": true,
  "copies.fcc_folder": null,
  "copies.fcc_reply_follows_parent": false,
  "copies.drafts_folder": null,
  "copies.templates_folder": null,
  "copies.archive_enabled": true,
  "copies.archives_folder": null,
  "copies.bcc_self": false,
  "copies.bcc_list": "",
  "copies.cc_list": "",
};

function server(account: AccountSummary, role: ServerView["role"], email: string): ServerView {
  const domain = email.split("@")[1] ?? "example.com";
  const incoming = role === "incoming";
  return {
    id: account.id * 10 + (incoming ? 1 : 2),
    role,
    protocol: incoming ? "imap" : "smtp",
    host: `${incoming ? "imap" : "smtp"}.${domain}`,
    port: incoming ? 993 : 587,
    security: incoming ? "tls" : "starttls",
    // Gmail and Outlook addresses sign in through the browser, as in setup.
    auth: mockOAuthProvider(email) ? "oauth2" : "password",
    username: email,
    has_password: !mockOAuthProvider(email),
  };
}

/** What `accountDetails` answers for a listed mail account before any edit. */
export function mockAccountDetails(account: AccountSummary): AccountDetails {
  const email = account.email ?? account.display_name;
  return {
    id: account.id,
    kind: account.kind,
    display_name: account.display_name,
    email: account.email,
    incoming: server(account, "incoming", email),
    outgoing: server(account, "outgoing", email),
    identities: [
      {
        id: account.id * 10,
        name: "Demo User",
        email,
        reply_to: "",
        organization: "",
        is_default: true,
        settings: { ...mockIdentitySettings },
      },
    ],
    settings: { ...mockAccountSettings },
  };
}
