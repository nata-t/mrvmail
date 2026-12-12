import type { JsonValue, SettingScope } from "./transport";

const STORAGE_PREFIX = "mrvmail.mock.settings:";

/** Settings kept in memory, and in `localStorage` when `persist` is on (browser mode). */
export interface MockSettings {
  get(scope: SettingScope, key: string): JsonValue | null;
  set(scope: SettingScope, key: string, value: JsonValue): void;
}

function readStorage(id: string): JsonValue | null {
  try {
    const text = globalThis.localStorage.getItem(STORAGE_PREFIX + id);
    return text === null ? null : (JSON.parse(text) as JsonValue);
  } catch {
    return null; // unreadable or unavailable storage counts as "not set"
  }
}

function writeStorage(id: string, json: string): void {
  try {
    globalThis.localStorage.setItem(STORAGE_PREFIX + id, json);
  } catch {
    // Storage full or blocked: the in-memory copy still serves this session.
  }
}

export function createMockSettings(persist: boolean): MockSettings {
  const values = new Map<string, string>();
  return {
    get: (scope, key) => {
      const id = `${scope}|${key}`;
      const json = values.get(id);
      if (json !== undefined) {
        return JSON.parse(json) as JsonValue;
      }
      return persist ? readStorage(id) : null;
    },
    set: (scope, key, value) => {
      const id = `${scope}|${key}`;
      // Stored as JSON text, like the core, so callers never share an object with it.
      const json = JSON.stringify(value);
      values.set(id, json);
      if (persist) {
        writeStorage(id, json);
      }
    },
  };
}
