import { QueryClientProvider } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import { createQueryClient, createTransport, TransportProvider } from "@/shared/core-client";
import { ThemeProvider } from "@/shared/design-system";

/** App-wide context: the theme, the core transport and the TanStack Query cache. */
export function Providers({ children }: { children: ReactNode }) {
  const [queryClient] = useState(createQueryClient);
  const [transport] = useState(createTransport);
  return (
    <ThemeProvider>
      <TransportProvider transport={transport}>
        <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
      </TransportProvider>
    </ThemeProvider>
  );
}
