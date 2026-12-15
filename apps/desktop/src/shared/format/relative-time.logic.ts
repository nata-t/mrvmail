export interface TimeFormat {
  /** BCP 47 locale; the user's when left out. */
  locale?: string | undefined;
  /** IANA time zone; the system's when left out. */
  timeZone?: string | undefined;
}

const formatters = new Map<string, Intl.DateTimeFormat>();

// ANCHOR: cached_formatter
/**
 * One `Intl.DateTimeFormat` per locale and options, made once. Creating one
 * costs about 0.1 ms, and a scrolling list formats hundreds of dates a second
 * (B4, 4.8.1).
 */
function formatter(locale: string | undefined, options: Intl.DateTimeFormatOptions) {
  const key = JSON.stringify([locale ?? "", options]);
  let cached = formatters.get(key);
  if (!cached) {
    cached = new Intl.DateTimeFormat(locale, options);
    formatters.set(key, cached);
  }
  return cached;
}
// ANCHOR_END: cached_formatter

function dayOf(epochMs: number, format: TimeFormat): string {
  const options: Intl.DateTimeFormatOptions = {
    timeZone: format.timeZone,
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  };
  return formatter("en-CA", options).format(epochMs);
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
    return formatter(locale, { timeZone, hour: "numeric", minute: "2-digit" }).format(epochMs);
  }
  const thisYear = yearOf(epochMs, format) === yearOf(nowMs, format);
  const date: Intl.DateTimeFormatOptions = thisYear
    ? { timeZone, month: "short", day: "numeric" }
    : { timeZone, month: "short", day: "numeric", year: "numeric" };
  return formatter(locale, date).format(epochMs);
}
// ANCHOR_END: relative_time

/** The full date and time, for a tooltip or a screen reader. */
export function fullTime(epochMs: number, format: TimeFormat = {}): string {
  const { locale, timeZone } = format;
  return formatter(locale, { timeZone, dateStyle: "full", timeStyle: "short" }).format(epochMs);
}
