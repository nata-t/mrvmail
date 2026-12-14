import { useQuery } from "@tanstack/react-query";

import { useTransport } from "@/shared/core-client";

import { sortAccountFolders } from "./folder-tree.logic";
import { folderKeys } from "./folder-tree.queries";

/** Every account's root node, in the core's account order, each with its folders sorted. */
export function useFolderTree() {
  const transport = useTransport();
  return useQuery({
    queryKey: folderKeys.tree(),
    queryFn: () => transport.listFolders(),
    select: sortAccountFolders,
  });
}
