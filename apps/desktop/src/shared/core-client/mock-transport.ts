import type { CoreEventPayload } from "./bindings";
import { reauthCalls } from "./mock-account-reauth-calls";
import { accountSettingsCalls } from "./mock-account-settings-calls";
import { accountCalls } from "./mock-account-setup-calls";
import { CoreRequestError } from "./core-error";
import { folderCalls, type SyncScript } from "./mock-folder-calls";
import { jobCalls, type MockJobs } from "./mock-job-calls";
import { arrivalCalls } from "./mock-arrival-calls";
import { createDemoMailSource, type DemoMailSource } from "./demo/demo-mail-source";
import { defaultMockFixtures, type MockFixtures } from "./mock-fixtures";
import { attachmentCalls, type MockAttachments } from "./mock-attachment-calls";
import { readerCalls } from "./mock-reader-calls";
import { windowCalls } from "./mock-window-calls";
import { createMockSettings } from "./mock-settings";
import { checkSetting } from "./setting-rules";
import type { Transport } from "./transport";

/** A transport tests can also push core events through. */
export interface MockTransport extends Transport {
  emit(event: CoreEventPayload): void;
  /** Files a new message in Work's Inbox and announces it, as a sync would. */
  deliverMessage(): void;
  /** The imports started and jobs cancelled so far. */
  jobs: MockJobs;
  /** The attachments opened and the paths saved to so far. */
  attachments: MockAttachments;
  /** The messages opened in reader windows so far. */
  windows: number[];
  /** The servers given a new password so far (the passwords are never kept). */
  savedPasswords: number[];
}

export interface MockTransportOptions extends Partial<MockFixtures> {
  /** Mirror settings to `localStorage`, so browser mode survives a reload. */
  persistSettings?: boolean;
  mail?: DemoMailSource;
  /** What the open dialog returns; `null` means the user closed it. */
  pickedPath?: string | null;
  /** The pause before each scripted Add Account stage, in ms (default 0). */
  setupStepMs?: number;
  /** What the sync status starts as: up to date (default), offline, or a folder error. */
  syncScript?: SyncScript;
  /** "Check mail now" also delivers a new message (browser mode's `?mail=arrives`). */
  mailArrives?: boolean;
}

/** Runs `fn` on a later tick, so a throw becomes a rejected promise. */
function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

type MailCalls = Pick<
  Transport,
  | "listFolders"
  | "openView"
  | "updateView"
  | "setThreadExpanded"
  | "setAllThreadsExpanded"
  | "viewWindow"
  | "viewCount"
  | "viewPosition"
  | "closeView"
>;

/** The folder and view calls, answered by the demo mailbox; removed accounts lose their root. */
function mailCalls(
  mail: DemoMailSource,
  removed: ReadonlySet<number>,
  renamed: ReadonlyMap<number, string>,
): MailCalls {
  return {
    listFolders: () =>
      later(() =>
        mail
          .listFolders()
          .filter((root) => !removed.has(root.account_id))
          .map((root) => ({ ...root, name: renamed.get(root.account_id) ?? root.name })),
      ),
    openView: (spec, viewOptions) => later(() => mail.openView(spec, viewOptions)),
    updateView: (handle, viewOptions) => later(() => mail.updateView(handle, viewOptions)),
    setThreadExpanded: (handle, thread, expanded) =>
      later(() => mail.setThreadExpanded(handle, thread, expanded)),
    setAllThreadsExpanded: (handle, expanded) =>
      later(() => mail.setAllThreadsExpanded(handle, expanded)),
    viewWindow: (handle, offset, limit) => later(() => mail.viewWindow(handle, offset, limit)),
    viewCount: (handle) => later(() => mail.viewCount(handle)),
    viewPosition: (handle, messageId) => later(() => mail.viewPosition(handle, messageId)),
    closeView: (handle) =>
      later(() => {
        mail.closeView(handle);
      }),
  };
}

/** Settings checked as the core checks them, announced after every write. */
function settingCalls(
  settings: ReturnType<typeof createMockSettings>,
  emit: (event: CoreEventPayload) => void,
): Pick<Transport, "settingsGet" | "settingsSet"> {
  return {
    settingsGet: (scope, key) =>
      later(() => {
        const problem = checkSetting(key);
        if (problem) throw new CoreRequestError(problem);
        return settings.get(scope, key);
      }),
    settingsSet: (scope, key, value) =>
      later(() => {
        const problem = checkSetting(key, value);
        if (problem) throw new CoreRequestError(problem);
        settings.set(scope, key, value);
        emit({ kind: "SettingChanged", scope, key });
      }),
  };
}

// ANCHOR: mock_transport
/** Answers from fixtures: browser mode, Vitest, Playwright and the design preview. */
export function createMockTransport(options: MockTransportOptions = {}): MockTransport {
  const fixtures = { ...defaultMockFixtures, ...options };
  const mail = options.mail ?? createDemoMailSource();
  const picked = options.pickedPath === undefined ? "/home/me/Archive" : options.pickedPath;
  const accounts = fixtures.accounts.map((account) => ({ ...account }));
  const removed = new Set<number>();
  const renamed = new Map<number, string>();
  const savedPasswords: number[] = [];
  const listeners = new Set<(event: CoreEventPayload) => void>();
  const emit = (event: CoreEventPayload) => {
    listeners.forEach((listener) => {
      listener(event);
    });
  };
  const folders = folderCalls({ emit, removed, syncScript: options.syncScript ?? "up_to_date" });
  const arrives = options.mailArrives ?? false;
  return {
    coreInfo: () => Promise.resolve(fixtures.coreInfo),
    ...settingCalls(createMockSettings(options.persistSettings ?? false), emit),
    ...accountCalls({ accounts, emit, stepMs: options.setupStepMs ?? 0 }),
    ...accountSettingsCalls({ accounts, emit, removed, renamed, savedPasswords }),
    ...reauthCalls({ accounts, emit }),
    onEvent: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    ...mailCalls(mail, removed, renamed),
    ...folders,
    ...arrivalCalls({ mail, emit, syncNowAll: folders.syncNowAll, arrives }),
    ...readerCalls(mail, emit),
    ...jobCalls(picked),
    ...attachmentCalls(picked),
    // Browser mode opens real tabs; tests only record.
    ...windowCalls(options.persistSettings ?? false),
    emit,
    savedPasswords,
  };
}
// ANCHOR_END: mock_transport
