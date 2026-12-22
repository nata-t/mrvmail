import type { CoreEventPayload } from "./bindings";
import { accountCalls } from "./mock-account-setup-calls";
import { CoreRequestError } from "./core-error";
import { jobCalls, type MockJobs } from "./mock-job-calls";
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
  /** The imports started and jobs cancelled so far. */
  jobs: MockJobs;
  /** The attachments opened and the paths saved to so far. */
  attachments: MockAttachments;
  /** The messages opened in reader windows so far. */
  windows: number[];
}

export interface MockTransportOptions extends Partial<MockFixtures> {
  /** Mirror settings to `localStorage`, so browser mode survives a reload. */
  persistSettings?: boolean;
  mail?: DemoMailSource;
  /** What the open dialog returns; `null` means the user closed it. */
  pickedPath?: string | null;
  /** The pause before each scripted Add Account stage, in ms (default 0). */
  setupStepMs?: number;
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
  | "closeView"
>;

/** The folder and view calls, answered by the demo mailbox. */
function mailCalls(mail: DemoMailSource): MailCalls {
  return {
    listFolders: () => later(() => mail.listFolders()),
    openView: (spec, viewOptions) => later(() => mail.openView(spec, viewOptions)),
    updateView: (handle, viewOptions) => later(() => mail.updateView(handle, viewOptions)),
    setThreadExpanded: (handle, thread, expanded) =>
      later(() => mail.setThreadExpanded(handle, thread, expanded)),
    setAllThreadsExpanded: (handle, expanded) =>
      later(() => mail.setAllThreadsExpanded(handle, expanded)),
    viewWindow: (handle, offset, limit) => later(() => mail.viewWindow(handle, offset, limit)),
    viewCount: (handle) => later(() => mail.viewCount(handle)),
    closeView: (handle) =>
      later(() => {
        mail.closeView(handle);
      }),
  };
}

// ANCHOR: mock_transport
/** Answers from fixtures: browser mode, Vitest, Playwright and the design preview. */
export function createMockTransport(options: MockTransportOptions = {}): MockTransport {
  const fixtures = { ...defaultMockFixtures, ...options };
  const settings = createMockSettings(options.persistSettings ?? false);
  const mail = options.mail ?? createDemoMailSource();
  const picked = options.pickedPath === undefined ? "/home/me/Archive" : options.pickedPath;
  const listeners = new Set<(event: CoreEventPayload) => void>();
  const emit = (event: CoreEventPayload) => {
    listeners.forEach((listener) => {
      listener(event);
    });
  };
  return {
    coreInfo: () => Promise.resolve(fixtures.coreInfo),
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
    ...accountCalls({ accounts: fixtures.accounts, emit, stepMs: options.setupStepMs ?? 0 }),
    onEvent: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    ...mailCalls(mail),
    ...readerCalls(mail, emit),
    ...jobCalls(picked),
    ...attachmentCalls(picked),
    // Browser mode opens real tabs; tests only record.
    ...windowCalls(options.persistSettings ?? false),
    emit,
  };
}
// ANCHOR_END: mock_transport
