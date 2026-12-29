// design-ref: sync-status | no UI: tests the "Check mail now" command (F5)
import { render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { createMockTransport, TransportProvider } from "@/shared/core-client";
import { createCommandRegistry } from "@/shared/keyboard";

import { CheckMailCommand, registerCheckMailCommands } from "./check-mail.commands";

describe("mail.getNewMessages", () => {
  it("asks every account to check now once the provider is mounted", () => {
    const transport = createMockTransport();
    const syncNowAll = vi.spyOn(transport, "syncNowAll");
    const commands = createCommandRegistry();
    registerCheckMailCommands(commands);
    const context = { contexts: ["global"] } as const;
    expect(commands.get("mail.getNewMessages")?.isEnabled?.(context)).toBe(false);
    render(
      <TransportProvider transport={transport}>
        <CheckMailCommand />
      </TransportProvider>,
    );
    expect(commands.run("mail.getNewMessages", context)).toBe(true);
    expect(syncNowAll).toHaveBeenCalledTimes(1);
  });
});
