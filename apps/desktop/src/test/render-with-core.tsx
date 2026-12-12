import { QueryClientProvider } from "@tanstack/react-query";
import { render, type RenderResult } from "@testing-library/react";
import type { ReactElement } from "react";

import {
  CoreEventBridge,
  createMockTransport,
  createQueryClient,
  TransportProvider,
  type Transport,
} from "@/shared/core-client";

/** Renders `ui` with the same providers as the app, over a mock transport. */
export function renderWithCore(
  ui: ReactElement,
  transport: Transport = createMockTransport(),
): RenderResult {
  return render(
    <TransportProvider transport={transport}>
      <QueryClientProvider client={createQueryClient()}>
        <CoreEventBridge />
        {ui}
      </QueryClientProvider>
    </TransportProvider>,
  );
}
