import { expect, test } from "nsh/test";
import { formatCalendarDate, formatLocalTimestamp } from "./dateFormat";

test("dateFormat helper formats timestamps and calendar dates across all 8 presets without UTC day shift", () => {
  expect(formatCalendarDate("2024-02-29", "YYYY-MM-DD", "en")).toBe("2024-02-29");
  expect(formatCalendarDate("2024-02-29", "DD.MM.YYYY", "en")).toBe("29.02.2024");
  expect(formatCalendarDate("2024-02-29", "DD.MM.YY", "en")).toBe("29.02.24");
  expect(formatCalendarDate("2024-02-29", "MM/DD/YYYY", "en")).toBe("02/29/2024");
  expect(formatCalendarDate("2024-02-29", "MM/DD/YY", "en")).toBe("02/29/24");
  expect(formatCalendarDate("2024-02-29", "MM.DD.YYYY", "en")).toBe("02.29.2024");
  expect(formatCalendarDate("2024-02-29", "MM.DD.YY", "en")).toBe("02.29.24");
  expect(formatCalendarDate("2024-02-29", "auto", "de-DE")).toBe("29.02.2024");
  expect(formatCalendarDate("2024-02-29", "auto", "zh-Hans")).toBe("2024-02-29");
  expect(formatCalendarDate("2024-02-29", "auto", "en-US")).toBe("02/29/2024");

  // Timezone-less strings stay verbatim; explicit-TZ timestamps format to local date + time.
  expect(formatLocalTimestamp("2026-11-28 10:00:00", "DD.MM.YYYY", "en")).toBe("2026-11-28 10:00:00");
  expect(formatLocalTimestamp("2026-11-28T12:00:00.123Z", "DD.MM.YYYY", "en"))
    .toMatch(/^\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}:\d{2}\.123$/);
});
