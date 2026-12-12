import type { UnlistenFn } from "@tauri-apps/api/event";

import { commands, events, type CoreEventPayload } from "./bindings";
import { CoreRequestError, type CoreError } from "./core-error";
import { createDemoMailSource } from "./demo/demo-mail-source";
import type { Transport, Unsubscribe } from "./transport";

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CoreError };

function unwrap<T>(result: CommandResult<T>): T {
  if (result.status === "error") {
    throw new CoreRequestError(result.error);
  }
  return result.data;
}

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

/** Calls the generated Tauri commands. */
export function createTauriTransport(): Transport {
  // TODO(phase-4.6.7): send folder and view calls to the core's mailbox commands.
  const mail = createDemoMailSource();
  const later = <T>(fn: () => T): Promise<T> => Promise.resolve().then(fn);
  return {
    coreInfo: async () => unwrap(await commands.coreInfo()),
    settingsGet: async (scope, key) => unwrap(await commands.settingsGet(scope, key)),
    settingsSet: async (scope, key, value) => {
      unwrap(await commands.settingsSet(scope, key, value));
    },
    onEvent: listenToCoreEvents,
    listFolders: () => later(() => mail.listFolders()),
    openView: (spec, options) => later(() => mail.openView(spec, options)),
    viewWindow: (handle, offset, limit) => later(() => mail.viewWindow(handle, offset, limit)),
    viewCount: (handle) => later(() => mail.viewCount(handle)),
    closeView: (handle) =>
      later(() => {
        mail.closeView(handle);
      }),
  };
}
