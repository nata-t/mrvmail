import { createContext, useContext, type ReactNode } from "react";

import type { Transport } from "./transport";

const TransportContext = createContext<Transport | null>(null);

export function TransportProvider({
  transport,
  children,
}: {
  transport: Transport;
  children: ReactNode;
}) {
  return <TransportContext.Provider value={transport}>{children}</TransportContext.Provider>;
}

/** The transport, or null where none is provided (a list drawn from rows in memory). */
export function useOptionalTransport(): Transport | null {
  return useContext(TransportContext);
}

/** The transport the app (or a test) provided. */
export function useTransport(): Transport {
  const transport = useContext(TransportContext);
  if (!transport) {
    throw new Error("useTransport needs a <TransportProvider> above it");
  }
  return transport;
}
