// design-ref: settings-modal | no UI: opens the Accounts page on one account tab in component tests
import { fireEvent, screen } from "@testing-library/react";

import { createMockTransport, type MockTransport } from "@/shared/core-client";
import { renderWithCore } from "@/test/render-with-core";

import { AccountsPage } from "./accounts-page/accounts-page";
import { useSelectedAccount } from "./selected-account.store";

/** Renders the Accounts page on the first demo account, on `tab` once it has loaded. */
export async function openAccountTab(
  tab: string,
  transport: MockTransport = createMockTransport(),
): Promise<MockTransport> {
  useSelectedAccount.getState().select(1);
  renderWithCore(<AccountsPage />, transport);
  const trigger = await screen.findByRole("tab", { name: tab });
  fireEvent.mouseDown(trigger, { button: 0 });
  fireEvent.click(trigger);
  return transport;
}
