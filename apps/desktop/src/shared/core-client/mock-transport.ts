import { defaultMockFixtures, type MockFixtures } from "./mock-fixtures";
import type { Transport } from "./transport";

/** Answers from fixtures: browser mode, Vitest, Playwright and the design preview. */
export function createMockTransport(overrides: Partial<MockFixtures> = {}): Transport {
  const fixtures = { ...defaultMockFixtures, ...overrides };
  return {
    coreInfo: () => Promise.resolve(fixtures.coreInfo),
  };
}
