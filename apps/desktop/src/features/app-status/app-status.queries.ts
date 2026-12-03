/** TanStack Query keys for the status card. */
export const appStatusKeys = {
  all: ["app-status"] as const,
  coreInfo: () => [...appStatusKeys.all, "core-info"] as const,
};
