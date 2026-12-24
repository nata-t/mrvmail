import { describe, expect, it, vi } from "vitest";

import type { SetupStage } from "./bindings";
import { createMockTransport, type MockTransport } from "./mock-transport";

function stagesOf(transport: MockTransport): SetupStage[] {
  const stages: SetupStage[] = [];
  transport.onEvent((event) => {
    if (event.kind === "AccountSetupProgress") stages.push(event.stage);
  });
  return stages;
}

async function found(transport: MockTransport, email: string) {
  const stages = stagesOf(transport);
  const id = await transport.accountSetupStart(email, "Bo");
  await vi.waitFor(() => {
    expect(stages.at(-1)?.kind).toBe("found");
  });
  return { id, stages };
}

describe("the mock browser sign-in", () => {
  it("offers Google for a Gmail address and verifies after the browser", async () => {
    const transport = createMockTransport({ setupStepMs: 0 });
    const { id, stages } = await found(transport, "bo@gmail.com");
    expect(await transport.accountSetupOAuthProvider(id)).toBe("google");
    await transport.accountSetupOAuthStart(id, null);
    await vi.waitFor(() => {
      expect(stages.at(-1)?.kind).toBe("verified");
    });
    expect(stages).toContainEqual({
      kind: "waitingForBrowser",
      provider: "google",
      reopen_after_ms: 3000,
    });
    await expect(transport.accountSetupFinish(id)).resolves.toBeGreaterThan(0);
  });

  it("offers no provider for a password config", async () => {
    const transport = createMockTransport({ setupStepMs: 0 });
    const { id } = await found(transport, "bo@example.com");
    expect(await transport.accountSetupOAuthProvider(id)).toBeNull();
    await expect(transport.accountSetupOAuthStart(id, null)).rejects.toThrow();
  });

  it("reports a denied consent", async () => {
    const transport = createMockTransport({ setupStepMs: 0 });
    const { id, stages } = await found(transport, "denied@outlook.com");
    expect(await transport.accountSetupOAuthProvider(id)).toBe("microsoft");
    await transport.accountSetupOAuthStart(id, null);
    await vi.waitFor(() => {
      expect(stages.at(-1)).toEqual({ kind: "oAuthFailed", failure: { kind: "denied" } });
    });
  });

  it("goes quiet after a cancel", async () => {
    const transport = createMockTransport({ setupStepMs: 5 });
    const { id, stages } = await found(transport, "bo@gmail.com");
    await transport.accountSetupOAuthStart(id, null);
    await transport.accountSetupOAuthCancel(id);
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(stages.at(-1)?.kind).toBe("waitingForBrowser");
  });
});
