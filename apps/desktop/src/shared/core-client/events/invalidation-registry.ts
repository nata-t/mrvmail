import type { QueryClient } from "@tanstack/react-query";

import type { CoreEventPayload } from "../bindings";

export type CoreEventKind = CoreEventPayload["kind"];
export type CoreEventOf<K extends CoreEventKind> = Extract<CoreEventPayload, { kind: K }>;
export type InvalidationRule<K extends CoreEventKind> = (
  event: CoreEventOf<K>,
  queryClient: QueryClient,
) => void;

type AnyRule = (event: CoreEventPayload, queryClient: QueryClient) => void;

const rules = new Map<CoreEventKind, Set<AnyRule>>();

// ANCHOR: register_invalidation
/**
 * Says which queries a core event makes stale. Features call this from their
 * own `*.queries.ts`, so the knowledge of what to refetch lives next to the
 * query. Returns a function that removes the rule (for tests).
 */
export function registerInvalidation<K extends CoreEventKind>(
  kind: K,
  rule: InvalidationRule<K>,
): () => void {
  const anyRule = rule as AnyRule;
  const forKind = rules.get(kind) ?? new Set<AnyRule>();
  forKind.add(anyRule);
  rules.set(kind, forKind);
  return () => forKind.delete(anyRule);
}
// ANCHOR_END: register_invalidation

/** Runs every rule registered for this event's kind. */
export function runInvalidations(event: CoreEventPayload, queryClient: QueryClient): void {
  rules.get(event.kind)?.forEach((rule) => {
    rule(event, queryClient);
  });
}
