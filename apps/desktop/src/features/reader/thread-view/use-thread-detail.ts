import { useQuery } from "@tanstack/react-query";

import { useTransport } from "@/shared/core-client";

import { readerKeys } from "../reader.queries";

/** One conversation's subject and messages, oldest first. */
export function useThreadDetail(id: number) {
  const transport = useTransport();
  return useQuery({
    queryKey: readerKeys.thread(id),
    queryFn: () => transport.getThread(id),
  });
}
