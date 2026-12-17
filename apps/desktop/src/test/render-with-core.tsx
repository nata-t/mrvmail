import { QueryClientProvider } from "@tanstack/react-query";
import { render, type RenderResult } from "@testing-library/react";
import type { ReactElement, ReactNode } from "react";

import {
  CoreEventBridge,
  createMockTransport,
  createQueryClient,
  TransportProvider,
  type Transport,
} from "@/shared/core-client";
import { ThemeProvider } from "@/shared/design-system";

/**
 * Renders `ui` with the same providers as the app, over a mock transport.
 * The providers are a `wrapper`, so `rerender` keeps them and their cache.
 */
export function renderWithCore(
  ui: ReactElement,
  transport: Transport = createMockTransport(),
): RenderResult {
  const queryClient = createQueryClient();
  const wrapper = ({ children }: { children: ReactNode }) => (
    <TransportProvider transport={transport}>
      <QueryClientProvider client={queryClient}>
        <CoreEventBridge />
        <ThemeProvider>{children}</ThemeProvider>
      </QueryClientProvider>
    </TransportProvider>
  );
  return render(ui, { wrapper });
}
