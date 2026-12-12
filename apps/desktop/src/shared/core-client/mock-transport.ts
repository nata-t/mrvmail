import type { CoreEventPayload } from "./bindings";
import { CoreRequestError } from "./core-error";
import { createDemoMailSource, type DemoMailSource } from "./demo/demo-mail-source";
import { defaultMockFixtures, type MockFixtures } from "./mock-fixtures";
import { createMockSettings } from "./mock-settings";
import { checkSetting } from "./setting-rules";
import type { Transport } from "./transport";

/** A transport tests can also push core events through. */
export interface MockTransport extends Transport {
  emit(event: CoreEventPayload): void;
}

export interface MockTransportOptions extends Partial<MockFixtures> {
  /** Mirror settings to `localStorage`, so browser mode survives a reload. */
  persistSettings?: boolean;
  mail?: DemoMailSource;
}

/** Runs `fn` on a later tick, so a throw becomes a rejected promise. */
function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

// ANCHOR: mock_transport
/** Answers from fixtures: browser mode, Vitest, Playwright and the design preview. */
export function createMockTransport(options: MockTransportOptions = {}): MockTransport {
  const fixtures = { ...defaultMockFixtures, ...options };
  const settings = createMockSettings(options.persistSettings ?? false);
  const mail = options.mail ?? createDemoMailSource();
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
    onEvent: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    listFolders: () => later(() => mail.listFolders()),
    openView: (spec, viewOptions) => later(() => mail.openView(spec, viewOptions)),
    viewWindow: (handle, offset, limit) => later(() => mail.viewWindow(handle, offset, limit)),
    viewCount: (handle) => later(() => mail.viewCount(handle)),
    closeView: (handle) =>
      later(() => {
        mail.closeView(handle);
      }),
    emit,
  };
}
// ANCHOR_END: mock_transport
