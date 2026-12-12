import type { z } from "zod";

export type ParsedSetting<T> = { value: T; problem: string | null };

/**
 * Reads a stored value through `schema`. Missing (`null` or not loaded yet)
 * gives the fallback quietly; a value that doesn't fit gives the fallback and
 * says why. Never throws: bad saved state means "no state"
 * (Thunderbird's `test_bad_session_file_simple`).
 */
export function parseSetting<T>(raw: unknown, schema: z.ZodType<T>, fallback: T): ParsedSetting<T> {
  if (raw === undefined || raw === null) {
    return { value: fallback, problem: null };
  }
  const result = schema.safeParse(raw);
  if (result.success) {
    return { value: result.data, problem: null };
  }
  const issue = result.error.issues[0];
  const where = issue?.path.length ? ` at ${issue.path.join(".")}` : "";
  return { value: fallback, problem: `${issue?.message ?? "invalid value"}${where}` };
}
