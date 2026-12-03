import { mockCoreInfo, type CoreInfo } from "@/shared/core-client";

/** A database a little over 1 MB, so the size formatting shows. */
export const coreInfoFixture: CoreInfo = {
  ...mockCoreInfo,
  version: "0.1.0",
  data_dir: "/home/test/.local/share/app.mrvmail.desktop",
  db_size_bytes: 1_258_291,
};
