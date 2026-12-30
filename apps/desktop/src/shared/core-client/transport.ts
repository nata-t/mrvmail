import type {
  AccountConfig,
  AccountDetails,
  AccountId,
  AccountSettingKey,
  AccountSyncStatus,
  AccountSummary,
  CoreEventPayload,
  CoreInfo,
  FolderNode,
  FolderNodeDto,
  IdentityId,
  IdentityPatch,
  IdentitySettingKey,
  ImportSource,
  OAuthProvider,
  JobId,
  JobSummary,
  MessageDetail,
  OpenAttachmentOutcome,
  RemotePermissionView,
  RemoteScope,
  RemoveOptions,
  SavedAttachments,
  ServerId,
  ServerPatch,
  ThreadDetail,
  SetupId,
  ThreadId,
  Value,
  ViewHandle,
  ViewOptions,
  ViewSpec,
  ViewWindow,
} from "./bindings";
import type { BodyUrlOptions } from "./content-url";

/** Stops a listener. Calling it twice is harmless. */
export type Unsubscribe = () => void;

/** A stored setting: any JSON value. */
export type JsonValue = Value;

/** What the open-file dialog asks for. */
export interface PickPathOptions {
  /** Pick a folder instead of a file. */
  directory: boolean;
  title: string;
}

/** What the save dialog asks for. */
export interface PickSavePathOptions {
  title: string;
  /** The file name the dialog suggests. */
  defaultName: string;
}

/** Where a setting lives: `app`, one account as `account:<id>`, or one identity as `identity:<id>`. */
export type SettingScope = "app" | `account:${number}` | `identity:${number}`;

// ANCHOR: transport_interface
/**
 * Everything the UI can ask of mrv-core, plus the one platform dialog it needs. It grows by one method per command.
 * The desktop app talks to Rust through Tauri; browser mode, tests and the
 * design preview use fixtures. Features never know which one they have.
 */
export interface Transport {
  coreInfo(): Promise<CoreInfo>;
  /** The stored value, or `null` if it was never set. */
  settingsGet(scope: SettingScope, key: string): Promise<JsonValue | null>;
  /** Stores a value; the core then emits `SettingChanged`. */
  settingsSet(scope: SettingScope, key: string, value: JsonValue): Promise<void>;
  /** Every account, Local Folders included, in sidebar order; refetch on `AccountsChanged`. */
  accountsList(): Promise<AccountSummary[]>;
  /** Starts adding `email`; the lookup runs on and reports `AccountSetupProgress` stages. */
  accountSetupStart(email: string, realName: string): Promise<SetupId>;
  /** Stops a setup and forgets it. */
  accountSetupCancel(setupId: SetupId): Promise<void>;
  /** What the lookup found or guessed, or the last edit; `null` when nothing was found. */
  accountSetupConfig(setupId: SetupId): Promise<AccountConfig | null>;
  /** Guesses again from the manual form (port 0 = detect); stages follow as after `accountSetupStart`. */
  accountSetupRetest(setupId: SetupId, partial: AccountConfig): Promise<void>;
  /** Signs in to both servers; a failure also arrives as a `failed` stage. */
  accountSetupVerify(
    setupId: SetupId,
    edited: AccountConfig | null,
    password: string,
  ): Promise<AccountConfig>;
  /** Trusts the refused certificate by its colon-hex SHA-256; verify again afterwards. */
  accountSetupTrustCertificate(setupId: SetupId, sha256: string): Promise<void>;
  /** Saves the verified account; `AccountsChanged` follows. */
  accountSetupFinish(setupId: SetupId): Promise<AccountId>;
  /** The provider whose sign-in button the config shows, or `null` (no `OAuth2`, or no client in this build). */
  accountSetupOAuthProvider(setupId: SetupId): Promise<OAuthProvider | null>;
  /** Opens the provider's sign-in page; `waitingForBrowser`, then `verifying` and `verified` or `failed`, or `oAuthFailed`. */
  accountSetupOAuthStart(setupId: SetupId, edited: AccountConfig | null): Promise<void>;
  /** Stops a waiting browser sign-in. */
  accountSetupOAuthCancel(setupId: SetupId): Promise<void>;
  /** "Sign in again" in the browser; resolves once the new grant is kept, then `AccountsChanged`. */
  accountReauth(accountId: AccountId): Promise<void>;
  /** "Test connection": both logins with what is stored; a refused grant also emits `AccountNeedsAuth`. */
  accountCheckLogin(accountId: AccountId): Promise<void>;
  /** The accounts whose sign-in stopped working; refetch on `AccountNeedsAuth` and `AccountsChanged`. */
  accountsNeedingAuth(): Promise<AccountId[]>;
  /** One account's servers, identities and settings, defaults filled in. */
  accountDetails(accountId: AccountId): Promise<AccountDetails>;
  /** Saves a server; a changed login is signed in to first, and a failure keeps the old values. */
  accountUpdateServer(patch: ServerPatch): Promise<void>;
  accountUpdateIdentity(patch: IdentityPatch): Promise<void>;
  accountSettingSet(accountId: AccountId, key: AccountSettingKey, value: JsonValue): Promise<void>;
  identitySettingSet(
    identityId: IdentityId,
    key: IdentitySettingKey,
    value: JsonValue,
  ): Promise<void>;
  /** "Change password": straight to the keychain, never kept in the UI. */
  accountSetPassword(serverId: ServerId, password: string): Promise<void>;
  /** Removes an account, and its unshared saved passwords when asked; `AccountsChanged` follows. */
  accountRemove(accountId: AccountId, options: RemoveOptions): Promise<void>;
  /** Renames an account (an empty name goes back to its address); `AccountsChanged` follows. */
  accountRename(accountId: AccountId, name: string): Promise<void>;
  /** Hears every core event until the returned function is called. */
  onEvent(listener: (event: CoreEventPayload) => void): Unsubscribe;
  /** One root node per account, named after it, with its folders as children. */
  listFolders(): Promise<FolderNode[]>;
  /** One account's folders as flat rows (parent, flags, counts, subscription, sort order); refetch on `FolderTreeChanged` and `FolderCountsChanged`. */
  foldersTree(accountId: AccountId): Promise<FolderNodeDto[]>;
  /** "Refresh folders": lists the server again; the tree arrives as `FolderTreeChanged`. */
  syncRefreshFolders(accountId: AccountId): Promise<void>;
  /** Tells the core whether the user is idle; body prefetch runs only while idle (9.8). */
  syncSetUserIdle(idle: boolean): Promise<void>;
  /** Every running account's sync state (9.9); refetch on `SyncProgress` and `AccountStatusChanged`. */
  syncStatus(): Promise<AccountSyncStatus[]>;
  /** "Sync now": a full pass over the account, awaited. */
  syncNow(accountId: AccountId): Promise<void>;
  /** "Check mail now" (F5): every account polls at once; nothing waits for it (10.2.4). */
  syncNowAll(): Promise<void>;
  openView(spec: ViewSpec, options: ViewOptions): Promise<ViewHandle>;
  /** New sort or grouping; resolves to the view's new row count. */
  updateView(handle: ViewHandle, options: ViewOptions): Promise<number>;
  /** Opens or closes one thread; resolves to the new row count. */
  setThreadExpanded(handle: ViewHandle, thread: ThreadId, expanded: boolean): Promise<number>;
  /** Opens or closes every thread; resolves to the new row count. */
  setAllThreadsExpanded(handle: ViewHandle, expanded: boolean): Promise<number>;
  /** Up to `limit` rows starting at `offset`. */
  viewWindow(handle: ViewHandle, offset: number, limit: number): Promise<ViewWindow>;
  viewCount(handle: ViewHandle): Promise<number>;
  /** Where a message's row is now (the list's scroll anchor), or null if none shows it. */
  viewPosition(handle: ViewHandle, messageId: number): Promise<number | null>;
  closeView(handle: ViewHandle): Promise<void>;
  /** Queues an import into Local Folders; `JobProgress` and `JobFinished` follow. */
  startImport(source: ImportSource): Promise<JobId>;
  /** Resolves to whether there was anything to cancel. */
  cancelJob(id: JobId): Promise<boolean>;
  listJobs(activeOnly: boolean): Promise<JobSummary[]>;
  /** The system's open dialog (not mrv-core, but platform all the same); `null` if closed. */
  pickPath(options: PickPathOptions): Promise<string | null>;
  /** One message's header fields, body choice, attachments and part outline. */
  getMessage(id: number): Promise<MessageDetail>;
  /** One conversation: its subject and every message, from every folder, oldest first. */
  getThread(id: ThreadId): Promise<ThreadDetail>;
  /** Where the message frame loads the body: `mrv://` in the app, a fixture page elsewhere. */
  messageBodyUrl(id: number, options: BodyUrlOptions): string;
  /** Lets a message load remote content once, or always for its sender or domain. */
  allowRemoteContent(id: number, scope: RemoteScope): Promise<void>;
  listRemotePermissions(): Promise<RemotePermissionView[]>;
  /** Resolves to whether there was such a permission. */
  removeRemotePermission(pattern: string): Promise<boolean>;
  /** Where a chip loads an image attachment's thumbnail. */
  attachmentUrl(id: number): string;
  /** Opens an attachment in the system app; a program needs `confirmed` first. */
  openAttachment(id: number, confirmed: boolean): Promise<OpenAttachmentOutcome>;
  saveAttachment(id: number, path: string): Promise<void>;
  /** Saves a message's listed attachments into `dir`, never replacing a file. */
  saveAllAttachments(messageId: number, dir: string): Promise<SavedAttachments>;
  /** The system's save dialog; `null` if closed. */
  pickSavePath(options: PickSavePathOptions): Promise<string | null>;
  /** Opens a message in its own window, or focuses the one it has. */
  openReaderWindow(messageId: number): Promise<void>;
  /** The main window is closing: resolves `true` if it was hidden to the tray instead. */
  closeToTray(): Promise<boolean>;
}
// ANCHOR_END: transport_interface
