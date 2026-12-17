// B6 (13-performance-budgets): selecting a message to its body on screen
// (`mrv:message-rendered`), for 50 messages of the Inbox, HTML and plain, with
// their bodies already in the local store. Run on the prepared corpus:
// `just bench-open-message`.
import { $$, browser } from "@wdio/globals";
import { execSync } from "node:child_process";

import { recordBaseline } from "./baseline";
import { powerState } from "./power";

const COUNT = Number(process.env.MRV_PERF_MESSAGES ?? 50);
const BUDGET_MS = 80;

interface Opened {
  id: number;
  ms: number;
}

/** Selects the next row with ArrowDown, then times it to its own rendered mark. */
async function openNext(): Promise<Opened> {
  return browser.execute(async () => {
    const rendered = (id: number, after: number) =>
      performance
        .getEntriesByName("mrv:message-rendered")
        .find(
          (m) =>
            m.startTime > after &&
            (m as unknown as { detail: { id?: number } | null }).detail?.id === id,
        );
    const start = performance.now();
    document.activeElement?.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ArrowDown", bubbles: true }),
    );
    for (;;) {
      await new Promise((resolve) => requestAnimationFrame(resolve));
      const selected = document.querySelector<HTMLElement>(
        '[role="option"][aria-selected="true"][data-message-id]',
      );
      const id = Number(selected?.dataset.messageId);
      const mark = rendered(id, start);
      if (mark) return { id, ms: Math.round((mark.startTime - start) * 10) / 10 };
      if (performance.now() - start > 10_000) return { id, ms: -1 };
    }
  });
}

/** The body kind of each message, asked of the core. */
async function bodyKinds(ids: number[]): Promise<Record<number, string>> {
  return browser.execute(async (list: number[]) => {
    const invoke = (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke: (c: string, a: unknown) => Promise<{ body: { kind: string } }>;
        };
      }
    ).__TAURI_INTERNALS__.invoke;
    const kinds: Record<number, string> = {};
    for (const id of list) kinds[id] = (await invoke("get_message", { id })).body.kind;
    return kinds;
  }, ids);
}

function percentile(sorted: number[], p: number): number {
  return sorted[Math.min(sorted.length - 1, Math.floor((sorted.length * p) / 100))] ?? -1;
}

describe("B6: opening a message", () => {
  it(`selects ${String(COUNT)} Inbox messages and times each to rendered`, async () => {
    const rows = '[role="listbox"] [role="option"][data-message-id]';
    await browser.waitUntil(async () => (await $$(rows).length) > 0, { timeout: 60_000 });
    const first = $$(rows)[0];
    await first.click(); // Warms the reader; not counted.
    await browser.waitUntil(
      () => browser.execute(() => performance.getEntriesByName("mrv:message-rendered").length > 0),
      { timeout: 30_000 },
    );
    const opened: Opened[] = [];
    for (let i = 0; i < COUNT; i += 1) opened.push(await openNext());
    if (opened.some((o) => o.ms < 0))
      throw new Error(`a body never rendered: ${JSON.stringify(opened)}`);
    const kinds = await bodyKinds(opened.map((o) => o.id));
    const sorted = opened.map((o) => o.ms).sort((a, b) => a - b);
    const median = percentile(sorted, 50);
    const p95 = percentile(sorted, 95);
    const byKind = (kind: string) => opened.filter((o) => kinds[o.id] === kind).length;
    console.log(`B6: median ${String(median)} ms, p95 ${String(p95)} ms over ${String(COUNT)}`);
    console.log(`B6 times: ${JSON.stringify(opened)}`);
    recordBaseline("B6", {
      budget: `open a message (cached body) to rendered, median <= ${String(BUDGET_MS)} ms`,
      source: `${process.env.MRV_PERF_FOLDER ?? "seeded fixtures"}, ArrowDown through the Inbox to mrv:message-rendered, ${process.env.MRV_PERF_RELEASE === "1" ? "release" : "debug"} app, WebKitGTK, conversation view on (the default)`,
      measured: new Date().toISOString().slice(0, 10),
      commit: execSync("git rev-parse --short HEAD").toString().trim(),
      power: powerState(),
      messages: COUNT,
      html: byKind("html"),
      plain: byKind("plain"),
      median_ms: median,
      p95_ms: p95,
      min_ms: sorted[0],
      max_ms: sorted.at(-1),
      met: median <= BUDGET_MS,
    });
  });
});
