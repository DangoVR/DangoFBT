export const DATE_FORMATS = [
  "auto",
  "YYYY-MM-DD",
  "DD.MM.YYYY",
  "DD.MM.YY",
  "MM/DD/YYYY",
  "MM/DD/YY",
  "MM.DD.YYYY",
  "MM.DD.YY",
] as const;

export type DateFormatPreference = (typeof DATE_FORMATS)[number];
export type ResolvedDateFormat = Exclude<DateFormatPreference, "auto">;

const DOT_DMY_LOCALES = new Set([
  "cs",
  "da",
  "de",
  "el",
  "et",
  "fi",
  "fr",
  "hr",
  "it",
  "nb",
  "nl",
  "pl",
  "pt",
  "ru",
  "sv",
  "tr",
  "uk",
]);

function pad2(n: number): string {
  return n < 10 ? `0${n}` : String(n);
}

function pad3(n: number): string {
  return n < 10 ? `00${n}` : n < 100 ? `0${n}` : String(n);
}

export function isDateFormatPreference(value: unknown): value is DateFormatPreference {
  return typeof value === "string" && (DATE_FORMATS as readonly string[]).includes(value);
}

export function resolveEffectiveDateFormat(
  preference: DateFormatPreference,
  locale = "en",
): ResolvedDateFormat {
  if (preference !== "auto") return preference;
  const normalized = locale.trim();
  const lower = normalized.toLowerCase();
  if (lower.startsWith("zh") || lower.startsWith("ja") || lower.startsWith("ko") || lower.startsWith("lt")) {
    return "YYYY-MM-DD";
  }
  if (lower === "en-us" || lower === "en") {
    return "MM/DD/YYYY";
  }
  if (lower.startsWith("en-")) {
    return "DD.MM.YYYY";
  }
  const base = lower.split("-")[0] ?? "";
  if (DOT_DMY_LOCALES.has(base)) {
    return "DD.MM.YYYY";
  }
  return "YYYY-MM-DD";
}

/** Formats already-extracted calendar parts `(year, month 1..12, day 1..31)` without timezone conversion. */
export function formatCalendarParts(
  year: number,
  month: number,
  day: number,
  preference: DateFormatPreference = "YYYY-MM-DD",
  locale = "en",
): string {
  const fmt = resolveEffectiveDateFormat(preference, locale);
  const yyyy = String(year).padStart(4, "0");
  const yy = pad2(((year % 100) + 100) % 100);
  const mm = pad2(month);
  const dd = pad2(day);
  switch (fmt) {
    case "YYYY-MM-DD":
      return `${yyyy}-${mm}-${dd}`;
    case "DD.MM.YYYY":
      return `${dd}.${mm}.${yyyy}`;
    case "DD.MM.YY":
      return `${dd}.${mm}.${yy}`;
    case "MM/DD/YYYY":
      return `${mm}/${dd}/${yyyy}`;
    case "MM/DD/YY":
      return `${mm}/${dd}/${yy}`;
    case "MM.DD.YYYY":
      return `${mm}.${dd}.${yyyy}`;
    case "MM.DD.YY":
      return `${mm}.${dd}.${yy}`;
  }
}

/**
 * Formats a pure calendar date (`YYYY-MM-DD`) by splitting numeric fields directly,
 * avoiding `new Date("YYYY-MM-DD")` UTC-midnight shifts in negative timezone offsets.
 * Unmatched strings are returned verbatim.
 */
export function formatCalendarDate(
  raw: string,
  preference: DateFormatPreference = "YYYY-MM-DD",
  locale = "en",
): string {
  const trimmed = raw.trim();
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed);
  if (!match) return raw;
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > 31) return raw;
  return formatCalendarParts(year, month, day, preference, locale);
}

/**
 * Formats an explicit-timezone UTC/offset timestamp into local date/time using the
 * selected date format. Timezone-less or unparseable timestamps are returned unchanged.
 */
export function formatLocalTimestamp(
  raw: string,
  preference: DateFormatPreference = "YYYY-MM-DD",
  locale = "en",
  includeMs = true,
): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  const match = /^(\d{4}-\d{2}-\d{2})[T ](\d{2}:\d{2}:\d{2})(?:\.(\d+))?(Z|[+-]\d{2}:?\d{2})$/i.exec(trimmed);
  if (!match) return raw;
  const datePart = match[1]!;
  const timePart = match[2]!;
  const frac = match[3] ? `.${match[3].slice(0, 3).padEnd(3, "0")}` : "";
  const tzRaw = match[4]!;
  const tz = tzRaw.toUpperCase() === "Z"
    ? "Z"
    : tzRaw.length === 5
      ? `${tzRaw.slice(0, 3)}:${tzRaw.slice(3)}`
      : tzRaw;
  const parsed = new Date(`${datePart}T${timePart}${frac}${tz}`);
  const base = formatLocalDateTime(parsed, preference, locale);
  if (!base) return raw;
  return includeMs && match[3] !== undefined ? `${base}.${pad3(parsed.getMilliseconds())}` : base;
}

export function formatLocalDateTime(parsed: Date, preference: DateFormatPreference, locale: string): string {
  if (Number.isNaN(parsed.getTime())) return "";
  const dateStr = formatCalendarParts(
    parsed.getFullYear(),
    parsed.getMonth() + 1,
    parsed.getDate(),
    preference,
    locale,
  );
  const timeStr = `${pad2(parsed.getHours())}:${pad2(parsed.getMinutes())}:${pad2(parsed.getSeconds())}`;
  return `${dateStr} ${timeStr}`;
}
