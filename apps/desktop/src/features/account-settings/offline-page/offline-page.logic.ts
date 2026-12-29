import type { Option } from "../setting-controls/setting-controls";

/** "Don't download messages older than" choices; 0 is no limit (decision 0028). */
export function ageOptions(current: number): Option<string>[] {
  const days = [0, 30, 90, 180, 365, 730];
  const listed = days.includes(current) ? days : [...days, current].sort((a, b) => a - b);
  return listed.map((n) => ({ value: String(n), label: ageLabel(n) }));
}

function ageLabel(days: number): string {
  if (days === 0) return "Keep all messages";
  if (days % 365 === 0) {
    const years = days / 365;
    return years === 1 ? "1 year" : `${String(years)} years`;
  }
  return `${String(days)} days`;
}

/** "Don't download messages larger than" choices in KiB; 0 is no limit. */
export function sizeOptions(current: number): Option<string>[] {
  const kib = [0, 100, 500, 1024, 5120, 20480];
  const listed = kib.includes(current) ? kib : [...kib, current].sort((a, b) => a - b);
  return listed.map((n) => ({ value: String(n), label: sizeLabel(n) }));
}

function sizeLabel(kib: number): string {
  if (kib === 0) return "Any size";
  if (kib % 1024 === 0) return `${String(kib / 1024)} MB`;
  return `${String(kib)} KB`;
}
