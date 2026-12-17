import { useQuery } from "@tanstack/react-query";

import { useTransport } from "@/shared/core-client";

import { readerKeys } from "./reader.queries";

/**
 * One message's header fields, body choice and attachments. `enabled` false
 * waits (a conversation card behind the picked one), using the cache only.
 */
export function useMessageDetail(id: number, enabled = true) {
  const transport = useTransport();
  return useQuery({
    queryKey: readerKeys.detail(id),
    queryFn: () => transport.getMessage(id),
    enabled,
  });
}
