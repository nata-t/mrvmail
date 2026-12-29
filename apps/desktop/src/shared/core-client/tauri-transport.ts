import type { UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";

import { commands, events, type CoreEventPayload } from "./bindings";
import { attachmentPath, contentUrl, messageBodyPath } from "./content-url";
import { oauthCommands } from "./tauri-oauth-commands";
import { unwrap } from "./tauri-unwrap";
import type { Transport, Unsubscribe } from "./transport";

/** Tauri's `listen` is async; this returns a plain unsubscribe that also works before it settles. */
function listenToCoreEvents(listener: (event: CoreEventPayload) => void): Unsubscribe {
  let unlisten: UnlistenFn | undefined;
  let stopped = false;
  void events.coreEventPayload
    .listen((event) => {
      listener(event.payload);
    })
    .then((stop) => {
      if (stopped) stop();
      else unlisten = stop;
    });
  return () => {
    stopped = true;
    unlisten?.();
    unlisten = undefined;
  };
}

type AppCalls = Pick<Transport, "coreInfo" | "settingsGet" | "settingsSet" | "accountsList">;

/** The app-wide calls: core info, settings and the account list. */
function appCommands(): AppCalls {
  return {
    coreInfo: async () => unwrap(await commands.coreInfo()),
    settingsGet: async (scope, key) => unwrap(await commands.settingsGet(scope, key)),
    settingsSet: async (scope, key, value) => {
      unwrap(await commands.settingsSet(scope, key, value));
    },
    accountsList: async () => unwrap(await commands.accountsList()),
  };
}

// ANCHOR: tauri_transport
/** Calls the generated Tauri commands: every folder, view and job call goes to mrv-core. */
export function createTauriTransport(): Transport {
  return {
    ...appCommands(),
    onEvent: listenToCoreEvents,
    listFolders: async () => unwrap(await commands.listFolders()),
    ...folderCommands(),
    openView: async (spec, options) => unwrap(await commands.openView(spec, options)),
    updateView: async (handle, options) => unwrap(await commands.updateView(handle, options)),
    setThreadExpanded: async (handle, thread, expanded) =>
      unwrap(await commands.setThreadExpanded(handle, thread, expanded)),
    setAllThreadsExpanded: async (handle, expanded) =>
      unwrap(await commands.setAllThreadsExpanded(handle, expanded)),
    viewWindow: async (handle, offset, limit) =>
      unwrap(await commands.viewWindow(handle, offset, limit)),
    viewCount: async (handle) => unwrap(await commands.viewCount(handle)),
    closeView: async (handle) => {
      unwrap(await commands.closeView(handle));
    },
    startImport: async (source) => unwrap(await commands.startImport(source)),
    cancelJob: async (id) => unwrap(await commands.cancelJob(id)),
    listJobs: async (activeOnly) => unwrap(await commands.listJobs(activeOnly)),
    pickPath: ({ directory, title }) => open({ directory, multiple: false, title }),
    getMessage: async (id) => unwrap(await commands.getMessage(id)),
    getThread: async (id) => unwrap(await commands.getThread(id)),
    openReaderWindow: async (id) => {
      unwrap(await commands.openReaderWindow(id));
    },
    messageBodyUrl: (id, options) => contentUrl(messageBodyPath(id, options)),
    allowRemoteContent: async (id, scope) => {
      unwrap(await commands.allowRemoteContent(id, scope));
    },
    listRemotePermissions: async () => unwrap(await commands.listRemotePermissions()),
    removeRemotePermission: async (pattern) =>
      unwrap(await commands.removeRemotePermission(pattern)),
    ...attachmentCommands(),
    ...accountSetupCommands(),
    ...oauthCommands(),
    ...accountSettingsCommands(),
  };
}
// ANCHOR_END: tauri_transport

type AccountSetupCalls = Pick<
  Transport,
  | "accountSetupStart"
  | "accountSetupCancel"
  | "accountSetupConfig"
  | "accountSetupRetest"
  | "accountSetupVerify"
  | "accountSetupTrustCertificate"
  | "accountSetupFinish"
>;

/** The Add Account flow; the password goes straight to the core, which wraps it in a `Secret`. */
function accountSetupCommands(): AccountSetupCalls {
  return {
    accountSetupStart: async (email, realName) =>
      unwrap(await commands.accountSetupStart(email, realName)),
    accountSetupCancel: async (setupId) => {
      unwrap(await commands.accountSetupCancel(setupId));
    },
    accountSetupConfig: async (setupId) => unwrap(await commands.accountSetupConfig(setupId)),
    accountSetupRetest: async (setupId, partial) => {
      unwrap(await commands.accountSetupRetest(setupId, partial));
    },
    accountSetupVerify: async (setupId, edited, password) =>
      unwrap(await commands.accountSetupVerify(setupId, edited, password)),
    accountSetupTrustCertificate: async (setupId, sha256) => {
      unwrap(await commands.accountSetupTrustCertificate(setupId, sha256));
    },
    accountSetupFinish: async (setupId) => unwrap(await commands.accountSetupFinish(setupId)),
  };
}

/** One account's folder rows and the "Refresh folders" request (8.8.1). */
function folderCommands(): Pick<
  Transport,
  "foldersTree" | "syncRefreshFolders" | "syncSetUserIdle" | "syncStatus" | "syncNow" | "syncNowAll"
> {
  return {
    foldersTree: async (accountId) => unwrap(await commands.foldersTree(accountId)),
    syncRefreshFolders: async (accountId) => {
      unwrap(await commands.syncRefreshFolders(accountId));
    },
    syncSetUserIdle: async (idle) => {
      unwrap(await commands.syncSetUserIdle(idle));
    },
    syncStatus: async () => unwrap(await commands.syncStatus()),
    syncNow: async (accountId) => {
      unwrap(await commands.syncNow(accountId));
    },
    syncNowAll: async () => {
      unwrap(await commands.syncNowAll());
    },
  };
}

/** Opening and saving attachments, and the save dialog they need. */
function attachmentCommands(): Pick<
  Transport,
  "attachmentUrl" | "openAttachment" | "saveAttachment" | "saveAllAttachments" | "pickSavePath"
> {
  return {
    attachmentUrl: (id) => contentUrl(attachmentPath(id)),
    openAttachment: async (id, confirmed) => unwrap(await commands.openAttachment(id, confirmed)),
    saveAttachment: async (id, path) => {
      unwrap(await commands.saveAttachment(id, path));
    },
    saveAllAttachments: async (messageId, dir) =>
      unwrap(await commands.saveAllAttachments(messageId, dir)),
    pickSavePath: ({ title, defaultName }) => save({ title, defaultPath: defaultName }),
  };
}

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

/** Account settings and removal; a new password goes straight to the core's keychain. */
function accountSettingsCommands(): AccountSettingsCalls {
  return {
    accountDetails: async (id) => unwrap(await commands.accountDetails(id)),
    accountUpdateServer: async (patch) => {
      unwrap(await commands.accountUpdateServer(patch));
    },
    accountUpdateIdentity: async (patch) => {
      unwrap(await commands.accountUpdateIdentity(patch));
    },
    accountSettingSet: async (id, key, value) => {
      unwrap(await commands.accountSettingSet(id, key, value));
    },
    identitySettingSet: async (id, key, value) => {
      unwrap(await commands.identitySettingSet(id, key, value));
    },
    accountSetPassword: async (serverId, password) => {
      unwrap(await commands.accountSetPassword(serverId, password));
    },
    accountRemove: async (id, options) => {
      unwrap(await commands.accountRemove(id, options));
    },
    accountRename: async (id, name) => {
      unwrap(await commands.accountRename(id, name));
    },
  };
}
