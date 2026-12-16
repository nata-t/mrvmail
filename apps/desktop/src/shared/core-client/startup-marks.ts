import type { Transport } from "./transport";

type Calls = {
  [K in keyof Transport]: Transport[K] extends (...args: never[]) => Promise<unknown> ? K : never;
}[keyof Transport];

const MARKED: readonly Calls[] = [
  "settingsGet",
  "listFolders",
  "openView",
  "viewCount",
  "viewWindow",
];

// ANCHOR: startup_marks
/**
 * Marks when the first call of each kind start-up depends on starts and
 * comes back (`mrv:start:listFolders`, `mrv:call:listFolders` and so on), so
 * the start-up benchmark (B1, B2) can
 * see where the time between the page loading and the first rows goes.
 * Later calls aren't marked: a mark is cheap, but only the first one counts.
 */
export function withStartupMarks(transport: Transport): Transport {
  const marked = { ...transport };
  for (const name of MARKED) {
    const call = (transport[name] as (...args: unknown[]) => Promise<unknown>).bind(transport);
    let first = true;
    (marked as Record<string, unknown>)[name] = async (...args: unknown[]) => {
      const isFirst = first;
      first = false;
      if (isFirst) performance.mark(`mrv:start:${name}`);
      // Every call leaves one of these, so the benchmark can count them.
      performance.mark(`mrv:each:${name}`);
      const result = await call(...args);
      if (isFirst) performance.mark(`mrv:call:${name}`);
      return result;
    };
  }
  return marked;
}
// ANCHOR_END: startup_marks
