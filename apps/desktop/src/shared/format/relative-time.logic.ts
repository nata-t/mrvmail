export interface TimeFormat {
  /** BCP 47 locale; the user's when left out. */
  locale?: string | undefined;
  /** IANA time zone; the system's when left out. */
  timeZone?: string | undefined;
}

function dayOf(epochMs: number, format: TimeFormat): string {
  const parts = new Intl.DateTimeFormat("en-CA", {
    timeZone: format.timeZone,
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  });
  return parts.format(epochMs);
}

function yearOf(epochMs: number, format: TimeFormat): string {
  return dayOf(epochMs, format).slice(0, 4);
}

// ANCHOR: relative_time
/**
 * A message's time as the list shows it: the time for today ("9:41 AM"), day
 * and month for this year ("Apr 9"), the full date before that ("Apr 9, 2025").
 */
export function relativeTime(epochMs: number, nowMs: number, format: TimeFormat = {}): string {
  const { locale, timeZone } = format;
  if (dayOf(epochMs, format) === dayOf(nowMs, format)) {
    return new Intl.DateTimeFormat(locale, { timeZone, hour: "numeric", minute: "2-digit" }).format(
      epochMs,
    );
  }
  const thisYear = yearOf(epochMs, format) === yearOf(nowMs, format);
  const date: Intl.DateTimeFormatOptions = thisYear
    ? { timeZone, month: "short", day: "numeric" }
    : { timeZone, month: "short", day: "numeric", year: "numeric" };
  return new Intl.DateTimeFormat(locale, date).format(epochMs);
}
// ANCHOR_END: relative_time

/** The full date and time, for a tooltip or a screen reader. */
export function fullTime(epochMs: number, format: TimeFormat = {}): string {
  const { locale, timeZone } = format;
  return new Intl.DateTimeFormat(locale, {
    timeZone,
    dateStyle: "full",
    timeStyle: "short",
  }).format(epochMs);
}
