import { useQuery } from "@tanstack/react-query";

import { useTransport, type ViewHandle } from "@/shared/core-client";

import { messageListKeys, WINDOW_SIZE } from "./message-list.queries";

/** The first window of rows of an open view. */
// TODO(phase-4.8.3): virtualize and fetch further windows as the list scrolls.
export function useMessageWindow(handle: ViewHandle | null) {
  const transport = useTransport();
  return useQuery({
    queryKey: messageListKeys.window(handle ?? -1, 0),
    queryFn: () => transport.viewWindow(handle ?? -1, 0, WINDOW_SIZE),
    enabled: handle !== null,
  });
}
