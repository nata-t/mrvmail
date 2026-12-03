# Phase 34: Plugin API

> Part K: Parity extras · Previous: [Phase 33](phase-33-news-feeds.md) · Next: [Phase 35](phase-35-ai-foundations.md)

## Goal and visible result

**Goal:** Let third-party code extend mrvmail safely. Plugins run in sandboxed
frames with no direct access to the app or the core; they talk to a small,
permission-checked API shaped after Thunderbird's WebExtension schemas, and
contribute message actions, menu items, composer buttons, read-only message
panels, custom tabs and cloud attachment providers.

**Visible result:**

1. Settings → Plugins → **Install from file…** → pick
   `copy-as-markdown.mrvplugin`. A dialog lists what it may do ("Read your
   email messages", "Write to the clipboard"). Accept.
2. Hover a message row: a new **Copy as Markdown** action appears (also in the
   right-click menu). Click it, paste into a text editor: subject, sender, date
   and the body in Markdown.
3. Install `insert-date.mrvplugin`. The composer toolbar gets an **Insert
   date** button; clicking it inserts today's date in your language at the
   cursor.
4. Install `filelink-nextcloud.mrvplugin` and point it at a Nextcloud
   account. Attach a 20 MB file: the composer offers **Share as link**; the
   file uploads and a link block appears in the message instead of the
   attachment.
5. Disable a plugin → its buttons vanish at once. Remove it → its data is gone.

## Pre-phase checklist

- [ ] Phase 33 is marked done in `plan/README.md`.
- [ ] The composer extension points from Phase 13.4.4 (`useComposerApi` returning `ComposerApi { insertText, replaceSelection, getContext }`, from `features/composer/index.ts`) and `registerReaderPanel` from Phase 5.8.3 exist.
- [ ] The Phase 14.8 big-attachment check exists (threshold setting).
- [ ] **User decision (made in 34.2.1):** the sandbox model, decision 0077.
- [ ] **User decision (made in 34.1.1):** the API surface and permission names, decision 0078.
- [ ] **User decision:** whether "Load unpacked plugin" (developer mode) is available in release builds. Default: behind a setting, off.
- [ ] **User action (optional, for manual check 4):** a Nextcloud account for the FileLink example. The user enters its app password in the plugin's options page; agents never do.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 34` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/components/extensions/schemas/messages.json` | `MessageHeader` fields; `list`/`continueList`/`abortList` paging with `MessageList`; `get`, `getFull`, `getRaw`, `query`, `update`, `move`, `copy`, `delete`; events `onNewMailReceived`, `onUpdated`; permissions `messagesRead`, `messagesUpdate`, `messagesMove`, `messagesDelete`, `messagesTags` | **Copy** the shapes and names for `messages.*`. **Skip** `delete`, `import`, `sendMessage` and attachment deletion in v1 (high risk, low need) |
| `TB/mail/components/extensions/schemas/compose.json` | `ComposeDetails`, `beginNew`/`beginReply`/`beginForward`, `getComposeDetails`, `setComposeDetails`, `addAttachment`, events `onBeforeSend`, `onAfterSend`; permissions `compose`, `compose.send`, `compose.save` | **Copy** `getComposeDetails`, `setComposeDetails`, `begin*`; add our `insertText`. **Skip** `onBeforeSend` (can silently change or block mail) and `compose.send` in v1 |
| `TB/mail/components/extensions/schemas/folders.json` | `query`, `get`, `getFolderInfo`, `getSubFolders`; permission `accountsRead` | **Copy** read-only folder access. **Skip** create, rename, delete |
| `TB/mail/components/extensions/schemas/mailTabs.json` | `getCurrent`, `getSelectedMessages`, `onSelectedMessagesChanged`, `onDisplayedFolderChanged` | **Copy** the selection read API |
| `TB/mail/components/extensions/schemas/menus.json` | `create`/`update`/`remove`, `onClicked`, `onShown`; `ContextType` values (`message_list`, `folder_pane`, `compose_body`, `selection`, `message_display_action`, `tools_menu`, …); `OnClickData.selectedMessages`; permission `menus` | **Copy** a subset of contexts; `tools_menu` maps to command palette entries |
| `TB/mail/components/extensions/schemas/messageDisplay.json` | `getDisplayedMessage`, `onMessageDisplayed`; permission `messagesRead` | **Copy** |
| `TB/mail/components/extensions/schemas/messageDisplayAction.json`, `composeAction.json` | Manifest-declared buttons with title, icon, badge, `enable`/`disable`, `onClicked` | **Copy** as `message_actions` and `compose_actions`; **Skip** popups and badges in v1 |
| `TB/mail/components/extensions/schemas/extensionScripts.json` | `messageDisplayScripts.register` needs `messagesModify` because scripts run inside the message | **Skip** content scripts: our reader frame runs no scripts (Phase 5). We offer a read-only panel instead |
| `TB/mail/components/extensions/schemas/cloudFile.json` | `cloud_file` manifest key; `onFileUpload` returning `{ url }`, `{ aborted }` or `{ error }`; `onFileDeleted`, `onFileRename`; account events | **Copy** `onFileUpload` and `onFileDeleted` |
| `TB/mail/components/extensions/ExtensionMessages.sys.mjs` | `MessageTracker` (stable numeric IDs handed to extensions), `MessageList` (`messagesPerPage`, pages, `continueList`), `MessageManager.convert` | **Copy** paging; **Simplify** IDs: our `MessageId` is already stable |
| `TB/mail/components/extensions/parent/ext-cloudFile.js` | `CloudFileAccount.uploadFile`: quota (`remainingFileSpace`) and size limit (`fileUploadSizeLimit`) checks before upload, abort mapping, error mapping; `deleteFile`, `urlForFile` | **Copy** the checks and error kinds |
| `TB/mail/components/cloudfile/cloudFileAccounts.sys.mjs` | Provider registry, `createAccount`, `removeAccount`, error `constants` (`uploadWouldExceedQuota`, `uploadExceedsFileLimit`, `uploadCancelled`) | **Copy** the error kinds; **Simplify** accounts into plugin storage |
| `TB/mail/components/compose/content/cloudAttachmentLinkManager.js` | `_insertHeader`, `_generateLink`, `_findInsertionPoint`: the link block inserted into the body | **Copy** the block layout (name, size, link, provider) |
| `TB/mail/app/profile/all-thunderbird.js` | `mail.compose.big_attachments.threshold_kb` (5120), `.notify` | **Copy**: offer the link provider above the threshold |
| `TB/mail/locales/en-US/messenger/extensionPermissions.ftl` | One plain sentence per permission (`webext-perms-description-messagesRead2` …) | **Copy** the wording style into our Fluent strings |
| `TB/mail/modules/ExtensionsUI.sys.mjs` | `showPermissionsPrompt` on install; `showUpdate` asks again when an update adds permissions; `_checkForSideloaded` keeps side-loaded add-ons disabled until confirmed | **Copy** all three rules |

**Thunderbird tests to port:** scenarios (not code) from `TB/mail/components/extensions/test/xpcshell/test_ext_messages.js` (paging and header shape) and `test_ext_folders.js` (read-only folder queries); `TB/mail/components/extensions/test/browser/browser_ext_menus_context_message_panes.js` (menu context data), `browser_ext_composeAction.js` (button click), `browser_ext_cloudFile.js` (upload, abort, error).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `settings-modal`, `settings-row`, `integrations-list` | 34.4.1 | Plugins page: integration cards and connect flow (usage row U12), switches, options, remove |
| `dialog` | 34.4.2 | Install and update permission prompts |
| `row-hover-actions`, `context-menu` | 34.3.2, 34.3.3 | Plugin message actions and menu items |
| `message-header` | 34.3.2, 34.3.5 | Actions in the reader; plugin panel below the header |
| `composer-toolbar` | 34.3.4 | Plugin compose buttons |
| `composer-attachments` | 34.5.4 | "Share as link" offer and upload progress |
| `tab-bar` | 34.3.6 | Plugin page tabs |
| `command-palette` | 34.3.3 | `tools` menu items as palette commands |
| `toast`, `error-state` | 34.3.7, 34.4.1 | Plugin feedback; crashed or misbehaving plugin |

Plugin-provided icons and pages are the plugin's own; the frame around them
follows these surfaces.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 34` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U6** right side panel (Page 2); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U12** integrations (Connection, Make Integration); **U14** help lists (Guides).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/3401_plugins.sql`:

```sql
CREATE TABLE plugins (
  id INTEGER PRIMARY KEY,
  plugin_key TEXT NOT NULL UNIQUE,        -- manifest id, e.g. 'org.example.copy-as-markdown'
  name TEXT NOT NULL, version TEXT NOT NULL,
  manifest TEXT NOT NULL,                 -- validated JSON
  install_path TEXT NOT NULL,             -- <data_dir>/plugins/<plugin_key>/<version>/
  source TEXT NOT NULL,                   -- 'file' | 'unpacked'
  enabled INTEGER NOT NULL DEFAULT 0,
  installed_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
CREATE TABLE plugin_grants (
  plugin_id INTEGER NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
  permission TEXT NOT NULL,               -- 'messagesRead' | … | 'host:https://cloud.example.org/*'
  granted_at INTEGER NOT NULL,
  PRIMARY KEY(plugin_id, permission));
CREATE TABLE plugin_storage (
  plugin_id INTEGER NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
  key TEXT NOT NULL, value TEXT NOT NULL, -- JSON; 5 MB total per plugin
  PRIMARY KEY(plugin_id, key));
```

Plugin secrets (for example a cloud password) go in the system keychain as
`mrvmail-plugin:<plugin_key>:<name>`, never in `plugin_storage`. All three tables
are new to [06-data-model.md](../foundations/06-data-model.md) and are reported
for that file.

## Sub-phases and steps

### 34.1 API design from Thunderbird's WebExtension schemas

**Outcome:** A written, versioned API spec with a permission for every method,
and a machine-readable copy that both sides check against.

- [ ] **34.1.1 Record decision 0078 (API surface and permissions).** Read the six schemas above and list for each namespace what v1 keeps, renames or skips, with the reason. Permissions reuse Thunderbird's names where the meaning matches (`messagesRead`, `messagesUpdate`, `messagesMove`, `messagesTags`, `accountsRead`, `compose`, `menus`, `sensitiveDataUpload`) and add `clipboardWrite`, `storage`, `secrets`, `cloudFile`, plus `host:<pattern>` grants for `net.fetch`. Nothing in v1 can delete mail, send mail or change server state except through `messages.update` and `messages.move` (both go through `pending_ops`, so undo works). Write `plan/decisions/0078-plugin-api-and-permissions.md`.
  **Check:** decision accepted by the user.
- [ ] **34.1.2 Write the spec file.** `crates/mrv-plugins/api/v1.json`: one entry per method and event with params, result, required permission, and whether it runs in the UI host or the core. Add `crates/mrv-plugins/src/api/spec.rs` that loads it (`include_str!`) and a test that every method in the dispatch table (34.2.6) appears in the spec and the other way round.
  **Check:** `cargo nextest run -p mrv-plugins spec`.
- [ ] **34.1.3 Define the manifest.** `crates/mrv-plugins/src/manifest/manifest.rs`: `PluginManifest { manifest_version: 1, id, name, version, description, author, permissions, optional_host_permissions, background: Option<Page>, message_actions, compose_actions, message_display_panel: Option<Page>, options_page, cloud_file: Option<CloudFileProvider>, icons }`. `manifest/validate.rs`: id pattern (reverse-domain), semver version, known permissions only, page paths inside the package, icon size limits.
  **Check:** unit tests with valid and invalid manifests.
- [ ] **34.1.4 Write the TypeScript SDK types.** `packages/plugin-sdk/` (new workspace package `@mrvmail/plugin-sdk`; add `packages/*` to `pnpm-workspace.yaml`): `src/types.ts` generated from `v1.json` by `tools/plugins/gen-sdk-types.mjs`, and `src/index.ts` exposing `mrv.messages`, `mrv.folders`, `mrv.mailTabs`, `mrv.messageDisplay`, `mrv.compose`, `mrv.menus`, `mrv.messageActions`, `mrv.composeActions`, `mrv.tabs`, `mrv.storage`, `mrv.secrets`, `mrv.net`, `mrv.clipboard`, `mrv.ui`, `mrv.runtime`, `mrv.cloudFile`, each a thin wrapper over the port transport (34.2.4).
  **Check:** `pnpm -C packages/plugin-sdk exec tsc --noEmit`; a test that regenerating types gives no diff.
- [ ] **34.1.5 Commit.** `feat(plugins): api spec, manifest and sdk types`.

### 34.2 Sandbox and permissions

**Outcome:** Plugin code runs in an opaque-origin sandboxed frame that cannot
reach Tauri IPC, the network or the app DOM; every call is permission-checked in
the core.

- [ ] **34.2.1 Record decision 0077 (sandbox model).** Options: sandboxed `<iframe>` with an opaque origin served from a custom scheme with a strict CSP; a Web Worker (no DOM for pages, and it shares the app origin); a JS engine in Rust (QuickJS, strongest isolation, no UI pages, more work); one Tauri webview per plugin (heavy). Recommended: sandboxed iframes, proven by the escape spike in 34.2.3. Write `plan/decisions/0077-plugin-sandbox.md`.
  **Check:** decision accepted.
- [ ] **34.2.2 Serve plugin files.** `src-tauri/src/features/plugins/protocol.rs`: `mrv-plugin://<plugin_key>/<path>` serves files from `install_path` with path normalization (no `..`, no symlinks out), correct MIME types, and headers `Content-Security-Policy: default-src 'none'; script-src mrv-plugin://<plugin_key>; style-src mrv-plugin://<plugin_key> 'unsafe-inline'; img-src mrv-plugin://<plugin_key> data:; connect-src 'none'; frame-ancestors <app origin>` and `X-Content-Type-Options: nosniff`. It also serves the SDK bundle at `/__sdk.js`. Disabled plugins get 404.
  **Check:** `protocol.rs` tests (traversal, symlink, CSP header present, disabled plugin).
- [ ] **34.2.3 Prove the sandbox with an escape spike.** `examples/plugins/escape-probe/` (test-only, never shipped) tries: `window.__TAURI_INTERNALS__`, `window.parent.document`, `top.location = …`, `fetch("ipc://localhost/…")`, `fetch("https://example.org")`, `new Worker`, `window.open`, form submit, `localStorage`, `document.cookie`, and posting forged messages to `window.parent`. `apps/desktop/e2e-desktop/plugin-sandbox.spec.ts` loads it in the real Tauri app and asserts every attempt fails. Also confirm in `src-tauri/capabilities/default.json` that IPC is allowed only from the app's own origin. If any attempt succeeds, stop and revise decision 0077 with the user.
  **Check:** the spec passes in the desktop app.
- [ ] **34.2.4 Build the message channel.** `apps/desktop/src/features/plugins/host/`:
  - `plugin-frame.tsx`: `<iframe sandbox="allow-scripts" src="mrv-plugin://<key>/<page>" title=…>`; no `allow-same-origin`, no popups, no forms, no top navigation.
  - `channel.logic.ts`: on frame load, create a `MessageChannel`, post `{ type: "mrv:init", protocol: 1 }` with `port2` to that frame's `contentWindow`, and from then on read only from `port1`. Envelope: `{ id, method, params }` → `{ id, result }` or `{ id, error: { code, message } }`; events `{ event, payload }`. Limits: 100 calls in flight, 8 MB per message (25 MB for cloud uploads), 30 s timeout.
  - The plugin key is attached by the host from the frame it created, never read from the message.

  **Check:** `channel.logic.test.ts` (envelope, limits, timeout, forged `plugin` field ignored).
- [ ] **34.2.5 Create the `mrv-plugins` crate.** `crates/mrv-plugins/src/`: `permissions/permission.rs` (enum and parsing), `permissions/host_pattern.rs` (match `https://cloud.example.org/*`; no wildcards across schemes), `permissions/check.rs` (`fn require(grants: &Grants, method: &MethodSpec) -> Result<(), PluginError>`), `error.rs`. New crate: report it for 02-architecture (below `mrv-core`, above `mrv-mailbox`, `mrv-net`, `mrv-store`).
  **Check:** unit tests, including host patterns.
- [ ] **34.2.6 Add the core dispatcher.** `crates/mrv-plugins/src/api/dispatch.rs`: a table from method name to handler; each handler is one small file in `api/handlers/` (`messages_list.rs`, `messages_get.rs`, `messages_get_full.rs`, `messages_query.rs`, `messages_update.rs`, `messages_move.rs`, `folders_query.rs`, `storage.rs`, `secrets.rs`, `net_fetch.rs`). Paging follows `MessageList`: 100 per page, `continue_list(list_id)`, lists expire after 5 minutes. `messages.update` and `move` create `pending_ops` with an `undo_group`. `net_fetch` uses the `mrv-net` client, checks `host:` grants, sends no cookies, caps the body at 25 MB. `messages.getFull` returns sanitized HTML and text parts; raw bytes need `sensitiveDataUpload` too if the plugin also has any `host:` grant. Every call is logged with plugin key and method, never with content.
  **Check:** `crates/mrv-plugins/tests/dispatch.rs`: each method denied without its permission and allowed with it.
- [ ] **34.2.7 Wire the service and command.** `crates/mrv-core/src/plugins/service.rs` (`PluginService`: `call(plugin_id, method, params)`, `grants(plugin_id)`, lifecycle from 34.4). Tauri command `plugin_call` in `src-tauri/src/features/plugins/commands.rs`, plus `CoreEvent::PluginEvent { plugin_id, event, payload }` for subscribed events (`messages.onNewMailReceived`, `onUpdated`), filtered by grants in the core.
  **Check:** `crates/mrv-core/tests/plugin_call.rs`.
- [ ] **34.2.8 Run background pages.** `features/plugins/host/plugin-host.tsx` (mounted once in `app/app.tsx`) keeps one hidden `plugin-frame` per enabled plugin with a `background` page. A frame that throws 10 unhandled errors in a minute or exceeds the call limits is unloaded and marked "stopped" with a toast.
  **Design refs:** `toast`, `error-state`.
  **Check:** `plugin-host.test.tsx`.
- [ ] **34.2.9 Commit.** `feat(plugins): sandboxed frames, message channel and permission-checked dispatch`.

### 34.3 Extension points (menus, actions, compose)

**Outcome:** Plugins can add UI in six well-defined places, and nothing else.

- [ ] **34.3.1 Add the contributions store.** `features/plugins/contributions/contributions.store.ts` (Zustand): message actions, menu items by context, compose actions, display panels, plugin tabs, cloud providers, each keyed by plugin. Disabling a plugin removes its entries in the same tick. Exports from `features/plugins/index.ts`: `usePluginMessageActions()`, `usePluginMenuItems(context)`, `usePluginComposeActions()`, `usePluginDisplayPanels()`, `useCloudFileProviders()`.
  **Check:** `contributions.store.test.ts`.
- [ ] **34.3.2 Message actions.** Manifest `message_actions` (title, icon) show in `row-hover-actions` (overflow menu when more than two) and in the reader header. Click → event `messageActions.onClicked { actionId, messageIds }` (headers included only with `messagesRead`). `messageActions.setEnabled` and `setTitle` update the store.
  **Design refs:** `row-hover-actions`, `message-header`.
  **Check:** `message-actions.test.tsx`.
- [ ] **34.3.3 Menus.** `menus.create/update/remove` for contexts `message_list`, `folder_pane`, `message_display`, `compose_body`, `selection` and `tools` (shown as command palette entries with the plugin's name). `onClicked` carries `OnClickData`-style fields: `selectedMessages` (IDs, plus headers with `messagesRead`), `selectedFolder`, `selectionText`. Max 20 items per plugin, 1 nesting level.
  **Design refs:** `context-menu`, `command-palette`.
  **Check:** `menus.test.tsx`, port of `browser_ext_menus_context_message_panes.js` scenarios.
- [ ] **34.3.4 Composer buttons and compose API.** Manifest `compose_actions` add buttons to the composer toolbar; click → `composeActions.onClicked { composeTabId }`. `compose.getComposeDetails`, `setComposeDetails` (subject, recipients, body only through the editor API) and `compose.insertText(tabId, text)` route to the Phase 13.4 composer extension points; `beginNew`/`beginReply` open composers. All need `compose`.
  **Design refs:** `composer-toolbar`.
  **Check:** `compose-actions.test.tsx`, port of `browser_ext_composeAction.js`.
- [ ] **34.3.5 Read-only message display panels.** Manifest `message_display_panel` shows the plugin page in a visible `plugin-frame` in the reader's side-panel slot through `registerReaderPanel` (5.8.3) (or below the header when the slot is closed), max height set by the host. The panel gets `messageDisplay.onMessageDisplayed(header)` and may call `messages.getFull`. It cannot touch the message frame; that is the read-only rule (Thunderbird's `messageDisplayScripts` inject into the message, which our script-free reader forbids).
  **Design refs:** `message-header`, `thread-view`.
  **Check:** `display-panel.test.tsx`.
- [ ] **34.3.6 Custom tabs.** `tabs.create({ url })` with a page inside the plugin opens a tab of type `plugin-page` (a `TabTypeDefinition` registered in `app/tab-types.ts` (3.5.1, 3.5.5)) hosting a visible `plugin-frame`; the tab survives restarts like other tabs while the plugin stays enabled. `mailTabs.getSelectedMessages` and `onSelectedMessagesChanged` read the active mail tab.
  **Design refs:** `tab-bar`.
  **Check:** `plugin-tabs.test.tsx`.
- [ ] **34.3.7 Small UI helpers.** `ui.showToast(text)` (rate-limited, prefixed with the plugin name), `clipboard.writeText` (`clipboardWrite`; done by the host because sandboxed frames cannot use the clipboard), `runtime.getUILocale()` and `runtime.getManifest()`.
  **Design refs:** `toast`.
  **Check:** unit tests.
- [ ] **34.3.8 Commit.** `feat(plugins): message actions, menus, compose buttons, panels and tabs`.

### 34.4 Plugin manager and lifecycle

**Outcome:** Users install, review, enable, update and remove plugins from
Settings.

- [ ] **34.4.1 Build the Plugins settings page.** `features/plugins/manager/`: list with icon, name, version, enabled switch, "Permissions" disclosure (Fluent descriptions in the style of `extensionPermissions.ftl`), "Options" (opens `options_page` in a dialog frame), "Remove"; "Install from file…"; "Load unpacked…" only when developer mode is on. Stopped plugins show an error state with "Restart".
  **Design refs:** `settings-modal`, `settings-row`, `error-state`.
  **Check:** `plugin-manager.test.tsx`.
- [ ] **34.4.2 Install and update with prompts.** `crates/mrv-plugins/src/install/`: `unpack.rs` (zip; reject absolute paths, `..`, symlinks, more than 2,000 files or 50 MB), `install.rs` (validate manifest, copy to `plugins/<key>/<version>/`, insert rows disabled), `update.rs` (same key, higher version; if it asks for new permissions, keep the old version active until the user accepts, as `ExtensionsUI.showUpdate`), `uninstall.rs` (delete files, rows, storage and keychain secrets). Plugins found in the plugins folder without a DB row are listed but disabled until confirmed (`_checkForSideloaded`). The install dialog lists permissions; "Add" stores grants and enables.
  **Design refs:** `dialog`.
  **Check:** `crates/mrv-plugins/tests/install.rs` (malicious zips, update with new permission, uninstall leaves nothing).
- [ ] **34.4.3 Optional host permissions.** `permissions.request({ origins })` from a plugin page shows a prompt naming the host; granted origins become `host:` grants; `permissions.remove` drops them.
  **Design refs:** `dialog`.
  **Check:** `permissions-request.test.tsx`.
- [ ] **34.4.4 Commit.** `feat(plugins): plugin manager, install prompts and updates`.

### 34.5 Sample plugins

**Outcome:** Three real plugins, built from the SDK, prove each extension
point, and serve as templates.

- [ ] **34.5.1 Add the build tooling.** `tools/plugins/pack.mjs <dir>` bundles `src/` with esbuild, copies `manifest.json` and assets, and writes `<id>-<version>.mrvplugin` (zip). Recipe `just plugin-pack <dir>`. Examples live in `examples/plugins/` (new folder) as workspace packages.
  **Check:** packing a minimal example gives a zip that installs.
- [ ] **34.5.2 "Copy as Markdown".** `examples/plugins/copy-as-markdown/`: permissions `messagesRead`, `clipboardWrite`, `menus`; one message action and one `message_list` menu item. `src/background.ts` gets the message with `messages.getFull`, prefers the text part, converts HTML with a bundled `turndown`, writes `# Subject`, `**From:**`, `**Date:**` (in the UI locale) and the body, then `clipboard.writeText` and a toast. `src/to-markdown.logic.ts` is unit-tested.
  **Check:** `pnpm -C examples/plugins/copy-as-markdown test`; `apps/desktop/e2e-desktop/plugins-copy-markdown.spec.ts` installs it and reads the clipboard.
- [ ] **34.5.3 "Insert date".** `examples/plugins/insert-date/`: permission `compose`; one compose action. On click: `compose.insertText(tabId, new Intl.DateTimeFormat(await runtime.getUILocale(), { dateStyle: "long" }).format(new Date()))`.
  **Check:** `apps/desktop/e2e-desktop/plugins-insert-date.spec.ts`.
- [ ] **34.5.4 Cloud attachments in the composer.** In `features/composer/composer-attachments/` (13.6.3): when an attachment is above `compose.big_attachment_kb` (Phase 14.8.2 setting) and at least one cloud provider is enabled, offer "Share as link via <provider>". The host checks the provider's `max_file_size` and quota first (as `CloudFileAccount.uploadFile`), sends `cloudFile.onFileUpload { id, name, size, data }`, shows progress and Cancel (→ aborted), and on `{ url }` replaces the attachment with a link block built like `cloudAttachmentLinkManager._insertHeader` (file name, size, link, provider name). Removing the block calls `onFileDeleted`. Error kinds: `QuotaExceeded`, `FileTooLarge`, `Cancelled`, `UploadFailed(message)`.
  **Design refs:** `composer-attachments`, `toast`.
  **Check:** `cloud-attachment.test.tsx` with a fake provider; port of `browser_ext_cloudFile.js` scenarios (upload, abort, error).
- [ ] **34.5.5 "FileLink for Nextcloud".** `examples/plugins/filelink-nextcloud/`: permissions `cloudFile`, `storage`, `secrets`, optional host permission requested for the server the user enters. Options page: server URL, user name, app password (saved with `secrets.set`). Upload: WebDAV `PUT` to `remote.php/dav/files/<user>/mrvmail/<name>`, then an OCS share (`ocs/v2.php/apps/files_sharing/api/v1/shares`, `shareType=3`) for the public link. Tests run against `examples/plugins/filelink-nextcloud/test/fake-nextcloud.mjs`.
  **Check:** `pnpm -C examples/plugins/filelink-nextcloud test`; manual check 4 with a real account (optional).
- [ ] **34.5.6 Write the plugin author guide.** `examples/plugins/README.md`: manifest reference, permissions table, the SDK, the sandbox rules (no network except `net.fetch`, no clipboard except `clipboard.writeText`), packing and installing. Generated sections come from `v1.json`.
  **Check:** the guide's examples compile (`tsc` over code blocks extracted by `tools/plugins/check-guide.mjs`).
- [ ] **34.5.7 Commit.** `feat(plugins): copy-as-markdown, insert-date and nextcloud filelink examples`.

## Learning site pages

Site: `learn/phase-34/`. Walkthrough topics:

1. `04-walkthrough/01-from-webextension-schemas.md`: what we kept from `messages.json`, `compose.json`, `menus.json` and why; excerpts of `v1.json`.
2. `04-walkthrough/02-the-manifest.md`: `PluginManifest` and validation; anchor `plugin_manifest`.
3. `04-walkthrough/03-the-sandbox.md`: opaque-origin iframes, the custom scheme and CSP, and the escape spike results; anchor `plugin_csp`.
4. `04-walkthrough/04-message-channel.md`: `channel.logic.ts` and why the plugin key never comes from the message; anchor `open_channel`.
5. `04-walkthrough/05-permission-checks-in-the-core.md`: `require` and the dispatch table; anchors `require_permission`, `dispatch_table`.
6. `04-walkthrough/06-extension-points.md`: the contributions store and how features read it.
7. `04-walkthrough/07-install-and-update.md`: unpacking safely, prompts, update with new permissions, side-loaded plugins.
8. `04-walkthrough/08-writing-a-plugin.md`: the Copy as Markdown plugin end to end.
9. `04-walkthrough/09-cloud-attachments.md`: the upload flow vs `ext-cloudFile.js` and the link block.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Spec coverage | `crates/mrv-plugins/src/api/spec.rs` | Spec and dispatch table match |
| Manifest | `crates/mrv-plugins/src/manifest/validate.rs` | Valid and invalid manifests |
| Permissions | `crates/mrv-plugins/src/permissions/*.rs` | Grants, host patterns |
| Dispatch | `crates/mrv-plugins/tests/dispatch.rs` | Each method denied without its permission |
| Install | `crates/mrv-plugins/tests/install.rs` | Malicious zips, update prompts, clean uninstall |
| Plugin protocol | `apps/desktop/src-tauri/src/features/plugins/protocol.rs` | Traversal, CSP, disabled plugins |
| Sandbox escape | `apps/desktop/e2e-desktop/plugin-sandbox.spec.ts` | Every escape attempt fails in the real app |
| Channel | `apps/desktop/src/features/plugins/host/channel.logic.test.ts` | Envelope, limits, forged IDs |
| Extension points | `apps/desktop/src/features/plugins/**/*.test.tsx` | Actions, menus, compose buttons, panels, tabs |
| Cloud attachments | `apps/desktop/src/features/composer/composer-attachments/cloud-attachment.test.tsx` | Upload, abort, quota, link block |
| Samples | `examples/plugins/*/` tests and `apps/desktop/e2e-desktop/plugins-*.spec.ts` | Real plugins end to end |

Command: `just test` (plus `just e2e`, and the desktop e2e suite)

**Manual checks**

1. Settings → Plugins → Install from file → `copy-as-markdown.mrvplugin` → the prompt lists "Read your email messages" and "Write to the clipboard" → Add.
2. Hover a row → "Copy as Markdown" → paste in a text editor → Markdown with subject, sender, date and body.
3. Right-click a row → the plugin's menu item is there; Ctrl+K → "Copy as Markdown" is listed with the plugin name.
4. Install `insert-date` → open a composer → click Insert date → today's date appears at the cursor; switch the app to the second language → the date format follows.
5. Install the FileLink plugin, set up the server in Options, attach a large file → "Share as link" → the upload shows progress → a link block appears and the file is not attached.
6. Disable Copy as Markdown → the row action and menu item vanish without a restart.
7. Install an update of a plugin that adds `messagesMove` → a prompt asks; Cancel → the old version keeps running.
8. Remove a plugin → its folder under `plugins/` and its storage rows are gone.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] The sandbox escape spec passes in the real desktop app, and every API method has a "denied without permission" test.
- [ ] With three plugins enabled, Phase 30 budgets still pass (`just bench-report`); background frames start after first rows (Phase 30 `StartupScheduler` `Idle` phase).
- [ ] Decisions 0077 and 0078 are recorded.
- [ ] The learning site `learn/phase-34/` builds with `just learn-phase 34`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step). The escape-probe plugin stays test-only.
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (new crate `mrv-plugins`, new folders `packages/` and `examples/plugins/`, new tables).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references for the plugin manager and prompts).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-34/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 34`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
