import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useMemo } from "react";
import type { z } from "zod";

import { toCoreError } from "../core-error";
import type { JsonValue } from "../transport";
import { useTransport } from "../transport-context";
import { parseSetting } from "./setting-parse.logic";
import { settingsKeys } from "./settings.queries";

export interface SettingStatus {
  /** True until the stored value has been read once. */
  isLoading: boolean;
}

// ANCHOR: use_setting
/**
 * One app setting as React state: `[value, setValue, status]`.
 * - The value is the stored JSON parsed with `schema`, or `fallback` when it
 *   is missing, unreadable or doesn't fit (with a console warning).
 * - `setValue` updates the cache first, so the UI moves at once, then saves
 *   through the core. If saving fails, the cache is refetched from the core.
 * Define `schema` and `fallback` once at module level: new ones on every
 * render re-parse the value and hand back a new object each time.
 */
export function useSetting<T>(
  key: string,
  schema: z.ZodType<T>,
  fallback: T,
): readonly [T, (next: T) => void, SettingStatus] {
  const transport = useTransport();
  const queryClient = useQueryClient();
  const query = useQuery({
    queryKey: settingsKeys.value("app", key),
    queryFn: () => transport.settingsGet("app", key),
  });
  const parsed = useMemo(
    () => parseSetting(query.data, schema, fallback),
    [query.data, schema, fallback],
  );
  const problem = query.error ? toCoreError(query.error).message : parsed.problem;
  useEffect(() => {
    if (problem) console.warn(`setting ${key}: using the default (${problem})`);
  }, [key, problem]);
  const setValue = useCallback(
    (next: T) => {
      const queryKey = settingsKeys.value("app", key);
      const json = next as unknown as JsonValue;
      queryClient.setQueryData(queryKey, json);
      transport.settingsSet("app", key, json).catch((error: unknown) => {
        console.warn(`setting ${key}: not saved (${toCoreError(error).message})`);
        void queryClient.invalidateQueries({ queryKey });
      });
    },
    [key, queryClient, transport],
  );
  const value = query.error ? fallback : parsed.value;
  return [value, setValue, { isLoading: query.isPending }] as const;
}
// ANCHOR_END: use_setting
