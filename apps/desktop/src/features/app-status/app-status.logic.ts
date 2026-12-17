import type { CoreInfo } from "@/shared/core-client";
import { formatBytes } from "@/shared/format";

export interface StatusRow {
  label: string;
  value: string;
}

/** The four rows the Core status card shows, in order. */
export function statusRows(info: CoreInfo): StatusRow[] {
  return [
    { label: "Version", value: info.version },
    { label: "Data folder", value: info.data_dir },
    { label: "Schema version", value: String(info.schema_version) },
    { label: "Database size", value: formatBytes(info.db_size_bytes) },
  ];
}
