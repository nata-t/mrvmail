import type { CoreInfo } from "@/shared/core-client";

export interface StatusRow {
  label: string;
  value: string;
}

const UNITS = ["KB", "MB", "GB", "TB"] as const;

/** `20480` → `"20 KB"`. Sizes under 1 KB stay in bytes. */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${String(bytes)} bytes`;
  }
  let size = bytes / 1024;
  let unit = 0;
  while (size >= 1024 && unit < UNITS.length - 1) {
    size /= 1024;
    unit += 1;
  }
  const rounded = size >= 10 ? Math.round(size) : Math.round(size * 10) / 10;
  return `${String(rounded)} ${UNITS[unit] ?? "TB"}`;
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
