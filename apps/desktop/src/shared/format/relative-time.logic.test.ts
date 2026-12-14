import { describe, expect, it } from "vitest";

import { fullTime, relativeTime } from "./relative-time.logic";

const utc = { locale: "en-US", timeZone: "UTC" };
const now = Date.UTC(2026, 11, 1, 15, 30); // Tue Dec 1 2026, 15:30 UTC

describe("relativeTime", () => {
  it("shows the time for today", () => {
    expect(relativeTime(Date.UTC(2026, 11, 1, 9, 41), now, utc)).toBe("9:41 AM");
    expect(relativeTime(Date.UTC(2026, 11, 1, 0, 0), now, utc)).toBe("12:00 AM");
  });

  it("shows day and month earlier this year", () => {
    expect(relativeTime(Date.UTC(2026, 10, 30, 23, 59), now, utc)).toBe("Nov 30");
    expect(relativeTime(Date.UTC(2026, 3, 9, 8, 0), now, utc)).toBe("Apr 9");
  });

  it("shows the full date before this year", () => {
    expect(relativeTime(Date.UTC(2025, 11, 31, 22, 0), now, utc)).toBe("Dec 31, 2025");
  });

  it("decides 'today' in the given time zone", () => {
    const lateLastNight = Date.UTC(2026, 11, 1, 2, 0); // Nov 30 in New York
    expect(
      relativeTime(lateLastNight, now, { locale: "en-US", timeZone: "America/New_York" }),
    ).toBe("Nov 30");
    expect(relativeTime(lateLastNight, now, utc)).toBe("2:00 AM");
  });

  it("follows the locale", () => {
    expect(relativeTime(Date.UTC(2026, 3, 9), now, { locale: "de-DE", timeZone: "UTC" })).toBe(
      "9. Apr.",
    );
  });
});

describe("fullTime", () => {
  it("spells out the date and time", () => {
    expect(fullTime(Date.UTC(2026, 3, 9, 8, 5), utc)).toBe("Thursday, April 9, 2026 at 8:05 AM");
  });
});
