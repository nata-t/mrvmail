import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

/** `bench/baseline.json` at the repository root: the first number for each budget. */
export const BASELINE = path.resolve(import.meta.dirname, "../../../../bench/baseline.json");

/** Replaces one budget's entry, keeping the others. */
export function recordBaseline(budget: string, entry: Record<string, unknown>): void {
  const current: Record<string, unknown> = existsSync(BASELINE)
    ? (JSON.parse(readFileSync(BASELINE, "utf8")) as Record<string, unknown>)
    : {};
  current[budget] = entry;
  mkdirSync(path.dirname(BASELINE), { recursive: true });
  writeFileSync(BASELINE, `${JSON.stringify(current, null, 2)}\n`);
}
