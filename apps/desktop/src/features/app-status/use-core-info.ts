import { useQuery } from "@tanstack/react-query";

import { useTransport } from "@/shared/core-client";

import { appStatusKeys } from "./app-status.queries";

// ANCHOR: use_core_info
/** The core's version, data folder, schema version and database size. */
export function useCoreInfo() {
  const transport = useTransport();
  return useQuery({
    queryKey: appStatusKeys.coreInfo(),
    queryFn: () => transport.coreInfo(),
  });
}
// ANCHOR_END: use_core_info
