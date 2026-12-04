import { QueryClient } from "@tanstack/react-query";

/**
 * Every query reads the local core, never the network (decision 0006), so a
 * failure won't fix itself on retry: show it at once instead of after three tries.
 */
export function createQueryClient(): QueryClient {
  return new QueryClient({ defaultOptions: { queries: { retry: false } } });
}
