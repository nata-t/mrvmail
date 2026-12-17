// Sizes as Thunderbird's `messenger.formatFileSize` shows them: bytes below
// 1 KB, then KB, MB, GB with one decimal below 10.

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
