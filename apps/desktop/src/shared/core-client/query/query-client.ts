import { QueryClient } from "@tanstack/react-query";

// ANCHOR: query_client
/**
 * Every query reads the local core, never the network (decision 0006):
 * - `staleTime: Infinity`: data changes only when the core says so, and core
 *   events mark it stale (`registerInvalidation`), not timers.
 * - `retry: false`: a failure won't fix itself on retry, so show it at once.
 */
export function createQueryClient(): QueryClient {
  return new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: Infinity } } });
}
// ANCHOR_END: query_client
