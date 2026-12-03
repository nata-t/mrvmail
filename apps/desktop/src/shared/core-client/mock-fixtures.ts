import type { CoreInfo } from "./bindings";

/** Values browser mode shows, recognisably fake so nobody mistakes them for real data. */
export const mockCoreInfo: CoreInfo = {
  version: "0.1.0-mock",
  data_dir: "/mock/app.mrvmail.desktop",
  schema_version: 1,
  db_size_bytes: 20_480,
};

export interface MockFixtures {
  coreInfo: CoreInfo;
}

export const defaultMockFixtures: MockFixtures = { coreInfo: mockCoreInfo };
