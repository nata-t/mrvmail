import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import { createTransport, TransportProvider, type Transport } from "@/shared/core-client";

interface ProvidersProps {
  children: ReactNode;
  /** Tests pass a mock transport; the app picks one from VITE_TRANSPORT. */
  transport?: Transport;
}

/**
 * Every query reads the local core, never the network (decision 0006), so a
 * failure won't fix itself on retry: show it at once instead of after three tries.
 */
function createQueryClient(): QueryClient {
  return new QueryClient({ defaultOptions: { queries: { retry: false } } });
}

/** App-wide context: the core transport and the TanStack Query cache. */
export function Providers({ children, transport }: ProvidersProps) {
  const [queryClient] = useState(createQueryClient);
  const [activeTransport] = useState(() => transport ?? createTransport());
  return (
    <TransportProvider transport={activeTransport}>
      <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
    </TransportProvider>
  );
}
