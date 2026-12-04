/**
 * The text of a count: nothing for zero or less, the number up to `max`, then
 * "max+" (the sidebar shows "99+").
 */
export function formatCount(count: number, max = 99): string {
  if (!Number.isFinite(count) || count <= 0) {
    return "";
  }
  return count > max ? `${String(max)}+` : String(Math.floor(count));
}
