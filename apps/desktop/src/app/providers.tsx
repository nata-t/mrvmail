import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import {
  CoreEventBridge,
  createQueryClient,
  createTransport,
  TransportProvider,
  type Transport,
} from "@/shared/core-client";
import { CheckMailCommand, UserIdleReporter } from "@/features/sync-status";
import { Toaster, type ThemeSettings } from "@/shared/design-system";

import { PersistedThemeProvider } from "./persisted-theme";

export interface ProvidersProps {
  children: ReactNode;
  /** From `boot()`; a new one when left out (the preview page). */
  transport?: Transport | undefined;
  /** The query cache, from `boot()`, which may have started filling it. */
  queryClient?: QueryClient | undefined;
  /** The saved theme, from `boot()`. */
  theme?: Partial<ThemeSettings> | undefined;
}

/**
 * App-wide context: the core transport, the TanStack Query cache with the
 * core-event bridge that keeps it fresh, the saved theme, and the toaster.
 */
export function Providers({
  children,
  transport: given,
  queryClient: givenClient,
  theme = {},
}: ProvidersProps) {
  const [queryClient] = useState(() => givenClient ?? createQueryClient());
  const [transport] = useState(() => given ?? createTransport());
  return (
    <TransportProvider transport={transport}>
      <QueryClientProvider client={queryClient}>
        <PersistedThemeProvider initial={theme}>
          <CoreEventBridge />
          <UserIdleReporter />
          <CheckMailCommand />
          {children}
          <Toaster />
        </PersistedThemeProvider>
      </QueryClientProvider>
    </TransportProvider>
  );
}
