import { useQuery } from "@tanstack/react-query";

import { useTransport } from "@/shared/core-client";

import { readerKeys } from "./reader.queries";

/** One message's header fields, body choice and attachments. */
export function useMessageDetail(id: number) {
  const transport = useTransport();
  return useQuery({
    queryKey: readerKeys.detail(id),
    queryFn: () => transport.getMessage(id),
  });
}
