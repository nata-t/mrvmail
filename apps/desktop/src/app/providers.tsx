import type { ReactNode } from "react";

// The query client, theme and core-client providers are added here as the
// steps that need them land (1.3.7 adds TanStack Query).
export function Providers({ children }: { children: ReactNode }) {
  return <>{children}</>;
}
