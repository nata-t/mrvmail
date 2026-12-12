import { QueryClientProvider } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import {
  CoreEventBridge,
  createQueryClient,
  createTransport,
  TransportProvider,
} from "@/shared/core-client";
import { ThemeProvider, Toaster } from "@/shared/design-system";

/**
 * App-wide context: the theme, the core transport, the TanStack Query cache
 * with the core-event bridge that keeps it fresh, and the toaster.
 */
export function Providers({ children }: { children: ReactNode }) {
  const [queryClient] = useState(createQueryClient);
  const [transport] = useState(createTransport);
  return (
    <ThemeProvider>
      <TransportProvider transport={transport}>
        <QueryClientProvider client={queryClient}>
          <CoreEventBridge />
          {children}
        </QueryClientProvider>
        <Toaster />
      </TransportProvider>
    </ThemeProvider>
  );
}
