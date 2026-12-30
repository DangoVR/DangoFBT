import { Storage } from "nsh";
import type {
  AnnouncementCategory,
  AnnouncementItem,
  AnnouncementsSessionAdapter,
  AnnouncementsSnapshot,
} from "./announcements";

export const ANNOUNCEMENTS_SCHEMA_VERSION = 1;
export const MAX_ANNOUNCEMENTS_BYTES = 256 * 1024;
export const MAX_SIGNATURE_BYTES = 4096;
export const MAX_ANNOUNCEMENTS_ITEMS = 100;
export const MAX_READ_IDS = 500;
export const MAX_ITEM_ID_LEN = 128;
export const MAX_TIMESTAMP_LEN = 64;
export const MAX_ANNOUNCEMENTS_REDIRECTS = 5;
export const ANNOUNCEMENTS_FETCH_TIMEOUT_MS = 30_000;

export const ANNOUNCEMENTS_CACHE_STORAGE_KEY = "dangofbt.announcements.cache";
export const ANNOUNCEMENTS_READ_IDS_STORAGE_KEY = "dangofbt.announcements.readIds";

const DOMAIN_SEPARATOR = new TextEncoder().encode("nsh-updater-manifest\0");
const UTF8_ENCODER = new TextEncoder();
const UTF8_DECODER_FATAL = new TextDecoder("utf-8", { fatal: true });
const MAX_U64 = 18_446_744_073_709_551_615n;

const BASE64_DECODE_TABLE = (() => {
  const table = new Int8Array(128).fill(-1);
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  for (let i = 0; i < alphabet.length; i += 1) {
    table[alphabet.charCodeAt(i)] = i;
  }
  return table;
})();

export interface AnnouncementsEndpoint {
  readonly feedUrl: string;
  readonly publicKey: string;
}

export interface AnnouncementsStorageAdapter {
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
  removeItem(key: string): Promise<void>;
}

export interface LegacyAnnouncementsData {
  readonly stateJson: string | null;
  readonly cacheJson: string | null;
}

export interface AnnouncementsLegacyStore {
  read(): Promise<unknown>;
  retire(targets: { readonly state: boolean; readonly cache: boolean }): Promise<void>;
}

export type AnnouncementsFetch = (
  input: string,
  init?: RequestInit,
) => Promise<Response>;

export interface AnnouncementsFeedClientOptions {
  readonly endpoint: AnnouncementsEndpoint | null;
  readonly expectedAppId: string;
  readonly appVersion: string;
  readonly fetch?: AnnouncementsFetch;
  readonly storage?: AnnouncementsStorageAdapter;
  readonly legacyStore?: AnnouncementsLegacyStore;
  readonly now?: () => number;
  readonly timeoutMs?: number;
}

export interface AnnouncementsFeedClient extends AnnouncementsSessionAdapter {
  announcementsSnapshot(locale: string, channel: string): Promise<AnnouncementsSnapshot>;
  announcementsRefresh(locale: string, channel: string): Promise<AnnouncementsSnapshot>;
  announcementsMarkRead(id: string, locale: string, channel: string): Promise<AnnouncementsSnapshot>;
  announcementsMarkAllRead(locale: string, channel: string): Promise<AnnouncementsSnapshot>;
  announcementsClearReadState(locale: string, channel: string): Promise<AnnouncementsSnapshot>;
  reloadFromStorage(locale: string, channel: string): Promise<AnnouncementsSnapshot>;
}

export type SemVerPreIdent =
  | { readonly kind: "numeric"; readonly value: bigint }
  | { readonly kind: "alphanum"; readonly value: string };

export interface SimpleSemVer {
  readonly major: bigint;
  readonly minor: bigint;
  readonly patch: bigint;
  readonly pre: readonly SemVerPreIdent[];
}

export interface ValidatedAnnouncement {
  readonly id: string;
  readonly category: AnnouncementCategory;
  readonly publishedAt: string;
  readonly publishedUnixNanos: bigint;
  readonly pinned: boolean;
  readonly channels: readonly string[];
  readonly minVersion: SimpleSemVer | null;
  readonly maxVersion: SimpleSemVer | null;
  readonly title: ReadonlyArray<readonly [string, string]>;
  readonly body: ReadonlyArray<readonly [string, string]>;
}

export interface ValidatedAnnouncementFeed {
  readonly items: readonly ValidatedAnnouncement[];
}

interface CachedFeedStorageRecord {
  readonly schemaVersion: number;
  readonly fetchedAtMs: number;
  readonly feedUrl?: string;
  readonly feedJson: string;
  readonly signature: string;
}

interface ReadStateStorageRecord {
  readonly schemaVersion: number;
  readonly readIds: readonly string[];
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function isAsciiString(raw: string): boolean {
  for (let i = 0; i < raw.length; i += 1) {
    if (raw.charCodeAt(i) > 0x7f) return false;
  }
  return true;
}

function isAsciiDigit(code: number): boolean {
  return code >= 0x30 && code <= 0x39;
}

function isAsciiAlphaNumOrHyphen(code: number): boolean {
  return (
    isAsciiDigit(code)
    || (code >= 0x41 && code <= 0x5a)
    || (code >= 0x61 && code <= 0x7a)
    || code === 0x2d
  );
}

function splitOnce(raw: string, delimiter: string): readonly [string, string] | null {
  const index = raw.indexOf(delimiter);
  if (index === -1) return null;
  return [raw.slice(0, index), raw.slice(index + delimiter.length)];
}

function compareAsciiLex(a: string, b: string): number {
  if (a === b) return 0;
  return a < b ? -1 : 1;
}

/** Strict RFC 4648 standard Base64 decoder (matches Rust `base64::STANDARD`). */
export function decodeBase64Strict(raw: string): Uint8Array | null {
  const text = raw.trim();
  if (text.length === 0 || text.length % 4 !== 0) return null;

  let padding = 0;
  if (text.endsWith("==")) {
    padding = 2;
  } else if (text.endsWith("=")) {
    padding = 1;
  }

  const outLen = (text.length / 4) * 3 - padding;
  const out = new Uint8Array(outLen);
  const fullChunks = padding === 0 ? text.length : text.length - 4;
  let outIdx = 0;

  for (let i = 0; i < fullChunks; i += 4) {
    const c0 = text.charCodeAt(i);
    const c1 = text.charCodeAt(i + 1);
    const c2 = text.charCodeAt(i + 2);
    const c3 = text.charCodeAt(i + 3);
    if (c0 > 127 || c1 > 127 || c2 > 127 || c3 > 127) return null;
    const v0 = BASE64_DECODE_TABLE[c0]!;
    const v1 = BASE64_DECODE_TABLE[c1]!;
    const v2 = BASE64_DECODE_TABLE[c2]!;
    const v3 = BASE64_DECODE_TABLE[c3]!;
    if (v0 < 0 || v1 < 0 || v2 < 0 || v3 < 0) return null;
    out[outIdx++] = (v0 << 2) | (v1 >> 4);
    out[outIdx++] = ((v1 & 0x0f) << 4) | (v2 >> 2);
    out[outIdx++] = ((v2 & 0x03) << 6) | v3;
  }

  if (padding > 0) {
    const i = text.length - 4;
    const c0 = text.charCodeAt(i);
    const c1 = text.charCodeAt(i + 1);
    if (c0 > 127 || c1 > 127) return null;
    const v0 = BASE64_DECODE_TABLE[c0]!;
    const v1 = BASE64_DECODE_TABLE[c1]!;
    if (v0 < 0 || v1 < 0) return null;
    if (padding === 2) {
      if ((v1 & 0x0f) !== 0) return null;
      out[outIdx++] = (v0 << 2) | (v1 >> 4);
    } else {
      const c2 = text.charCodeAt(i + 2);
      if (c2 > 127) return null;
      const v2 = BASE64_DECODE_TABLE[c2]!;
      if (v2 < 0 || (v2 & 0x03) !== 0) return null;
      out[outIdx++] = (v0 << 2) | (v1 >> 4);
      out[outIdx++] = ((v1 & 0x0f) << 4) | (v2 >> 2);
    }
  }

  return out;
}

/** Strips query strings, fragments, and authority credentials before logging or returning URLs in errors. */
export function redactUrl(url: string): string {
  let end = url.length;
  const qIdx = url.indexOf("?");
  if (qIdx !== -1 && qIdx < end) end = qIdx;
  const hIdx = url.indexOf("#");
  if (hIdx !== -1 && hIdx < end) end = hIdx;
  const withoutQuery = url.slice(0, end);
  const split = splitOnce(withoutQuery, "://");
  if (!split) return withoutQuery;
  const [scheme, rest] = split;
  const slashIdx = rest.indexOf("/");
  const authorityEnd = slashIdx === -1 ? rest.length : slashIdx;
  const authority = rest.slice(0, authorityEnd);
  const path = rest.slice(authorityEnd);
  const atIdx = authority.lastIndexOf("@");
  if (atIdx !== -1) {
    return `${scheme}://<redacted>@${authority.slice(atIdx + 1)}${path}`;
  }
  return withoutQuery;
}

function authorityOf(url: string): { readonly scheme: string; readonly authority: string } | null {
  const split = splitOnce(url, "://");
  if (!split) return null;
  const [scheme, rest] = split;
  let end = rest.length;
  for (const delim of ["/", "?", "#"]) {
    const idx = rest.indexOf(delim);
    if (idx !== -1 && idx < end) end = idx;
  }
  const authority = rest.slice(0, end);
  if (scheme.length === 0 || authority.length === 0 || authority.includes("\\")) {
    return null;
  }
  return {
    scheme: scheme.toLowerCase(),
    authority: authority.toLowerCase(),
  };
}

function parseOptionalPort(port: string): boolean {
  if (port.length === 0) return true;
  if (!/^\d+$/.test(port)) return false;
  const num = Number(port);
  return Number.isInteger(num) && num >= 0 && num <= 65535;
}

function hostOf(authority: string): string | null {
  if (authority.startsWith("[")) {
    const close = authority.indexOf("]");
    if (close === -1) return null;
    const inner = authority.slice(1, close);
    if (inner.length === 0 || inner.includes("[")) return null;
    const tail = authority.slice(close + 1);
    if (tail.length > 0) {
      if (!tail.startsWith(":")) return null;
      if (!parseOptionalPort(tail.slice(1))) return null;
    }
    return authority.slice(0, close + 1);
  }
  const colon = authority.indexOf(":");
  if (colon !== -1) {
    const host = authority.slice(0, colon);
    const port = authority.slice(colon + 1);
    if (host.length === 0 || host.includes("[") || host.includes("]")) return null;
    if (!parseOptionalPort(port)) return null;
    return host;
  }
  if (authority.includes("[") || authority.includes("]")) return null;
  return authority;
}

function isLoopbackHost(host: string): boolean {
  return host === "127.0.0.1" || host === "localhost" || host === "[::1]";
}

export function isHttpsUrl(url: string): boolean {
  return authorityOf(url)?.scheme === "https";
}

export function isLoopbackHttpUrl(url: string): boolean {
  const parsed = authorityOf(url);
  if (!parsed || parsed.scheme !== "http" || parsed.authority.includes("@")) {
    return false;
  }
  const host = hostOf(parsed.authority);
  return host !== null && isLoopbackHost(host);
}

export function validateAnnouncementsUrl(url: string, allowLoopbackHttp: boolean): void {
  const safeDisplay = redactUrl(url);
  const parsed = authorityOf(url);
  if (!parsed) {
    throw new Error(`invalid announcements URL: "${safeDisplay}"`);
  }
  if (parsed.authority.includes("@")) {
    throw new Error(`announcements URL must not carry credentials: "${safeDisplay}"`);
  }
  const host = hostOf(parsed.authority);
  if (!host) {
    throw new Error(`invalid host in announcements URL: "${safeDisplay}"`);
  }
  const loopback = allowLoopbackHttp && parsed.scheme === "http" && isLoopbackHost(host);
  if (parsed.scheme !== "https" && !loopback) {
    throw new Error(`announcements URL must use https:// (got "${safeDisplay}")`);
  }
}

export function resolveRedirectUrl(
  base: string,
  location: string,
  allowLoopbackHttp: boolean,
): string {
  const trimmed = location.trim();
  if (trimmed.length === 0) {
    throw new Error("redirect response contained an empty Location header");
  }

  let resolved: string;
  const schemeSplit = splitOnce(trimmed, "://");
  if (schemeSplit && /^[A-Za-z0-9+.-]+$/.test(schemeSplit[0])) {
    resolved = trimmed;
  } else {
    let pathEnd = base.length;
    const qIdx = base.indexOf("?");
    if (qIdx !== -1 && qIdx < pathEnd) pathEnd = qIdx;
    const hIdx = base.indexOf("#");
    if (hIdx !== -1 && hIdx < pathEnd) pathEnd = hIdx;
    const baseNoQuery = base.slice(0, pathEnd);

    if (trimmed.startsWith("//")) {
      const baseSplit = splitOnce(baseNoQuery, "://");
      if (!baseSplit) {
        throw new Error(`cannot resolve protocol-relative redirect from "${redactUrl(base)}"`);
      }
      resolved = `${baseSplit[0]}:${trimmed}`;
    } else if (trimmed.startsWith("?")) {
      resolved = `${baseNoQuery}${trimmed}`;
    } else if (trimmed.startsWith("/")) {
      const baseSplit = splitOnce(baseNoQuery, "://");
      if (!baseSplit) {
        throw new Error(`cannot resolve root-relative redirect from "${redactUrl(base)}"`);
      }
      const slash = baseSplit[1].indexOf("/");
      const originEnd = slash === -1 ? baseSplit[1].length : slash;
      resolved = `${baseSplit[0]}://${baseSplit[1].slice(0, originEnd)}${trimmed}`;
    } else {
      const baseSplit = splitOnce(baseNoQuery, "://");
      if (baseSplit && !baseSplit[1].includes("/")) {
        resolved = `${baseNoQuery}/${trimmed}`;
      } else {
        const lastSlash = baseNoQuery.lastIndexOf("/");
        resolved = lastSlash !== -1 ? `${baseNoQuery.slice(0, lastSlash + 1)}${trimmed}` : trimmed;
      }
    }
  }

  // Never downgrade an HTTPS hop to plain HTTP, even to loopback.
  const nextAllowLoopback = allowLoopbackHttp && !isHttpsUrl(base);
  validateAnnouncementsUrl(resolved, nextAllowLoopback);
  return resolved;
}

export function deriveAnnouncementsUrl(updaterUrl: string): string | null {
  const trimmed = updaterUrl.trim();
  let end = trimmed.length;
  const qIdx = trimmed.indexOf("?");
  if (qIdx !== -1 && qIdx < end) end = qIdx;
  const hIdx = trimmed.indexOf("#");
  if (hIdx !== -1 && hIdx < end) end = hIdx;
  const withoutQuery = trimmed.slice(0, end);
  const split = splitOnce(withoutQuery, "://");
  if (!split) return null;
  const [scheme, rest] = split;
  const firstSlash = rest.indexOf("/");
  if (firstSlash === -1) return null;
  const authority = rest.slice(0, firstSlash);
  const path = rest.slice(firstSlash);
  if (scheme.length === 0 || authority.length === 0) return null;
  if (!path.endsWith("/latest.json")) return null;
  const withoutManifest = path.slice(0, path.length - "/latest.json".length);
  const channelSlash = withoutManifest.lastIndexOf("/");
  if (channelSlash === -1) return null;
  const channelSegment = withoutManifest.slice(channelSlash + 1);
  if (channelSegment.length === 0) return null;
  const basePath = withoutManifest.slice(0, channelSlash);
  return `${scheme}://${authority}${basePath}/announcements/latest.json`;
}

/** Extracts the runtime announcements endpoint from `DangoFbtEngineSession.buildInfo()`. */
export function parseAnnouncementsEndpoint(rawBuildInfo: unknown): AnnouncementsEndpoint | null {
  if (!isPlainObject(rawBuildInfo)) return null;
  const feedUrl = typeof rawBuildInfo.announcementsUrl === "string"
    ? rawBuildInfo.announcementsUrl.trim()
    : "";
  const publicKey = typeof rawBuildInfo.updaterPublicKey === "string"
    ? rawBuildInfo.updaterPublicKey.trim()
    : "";
  if (!feedUrl || !publicKey) return null;
  try {
    validateAnnouncementsUrl(feedUrl, isLoopbackHttpUrl(feedUrl));
  } catch {
    return null;
  }
  return { feedUrl, publicKey };
}

function parseSemVerU64NoLeadingZero(part: string, raw: string): bigint {
  if (part.length === 0) {
    throw new Error(`invalid SemVer numeric component in "${raw}"`);
  }
  for (let i = 0; i < part.length; i += 1) {
    if (!isAsciiDigit(part.charCodeAt(i))) {
      throw new Error(`invalid SemVer numeric component in "${raw}"`);
    }
  }
  if (part.length > 1 && part.startsWith("0")) {
    throw new Error(`SemVer numeric component has leading zero: "${raw}"`);
  }
  const value = BigInt(part);
  if (value > MAX_U64) {
    throw new Error(`SemVer numeric component out of range: "${raw}"`);
  }
  return value;
}

export function parseSemVer(raw: string): SimpleSemVer {
  if (raw.length === 0 || !isAsciiString(raw)) {
    throw new Error(`invalid SemVer version: "${raw}"`);
  }
  const buildSplit = splitOnce(raw, "+");
  const withoutBuild = buildSplit ? buildSplit[0] : raw;
  if (buildSplit) {
    const build = buildSplit[1];
    if (build.length === 0) {
      throw new Error(`empty SemVer build metadata: "${raw}"`);
    }
    for (const ident of build.split(".")) {
      if (ident.length === 0) {
        throw new Error(`invalid SemVer build metadata: "${raw}"`);
      }
      for (let i = 0; i < ident.length; i += 1) {
        if (!isAsciiAlphaNumOrHyphen(ident.charCodeAt(i))) {
          throw new Error(`invalid SemVer build metadata: "${raw}"`);
        }
      }
    }
  }

  const preSplit = splitOnce(withoutBuild, "-");
  const core = preSplit ? preSplit[0] : withoutBuild;
  const coreParts = core.split(".");
  if (coreParts.length !== 3) {
    throw new Error(`invalid SemVer version: "${raw}"`);
  }
  const major = parseSemVerU64NoLeadingZero(coreParts[0]!, raw);
  const minor = parseSemVerU64NoLeadingZero(coreParts[1]!, raw);
  const patch = parseSemVerU64NoLeadingZero(coreParts[2]!, raw);

  const pre: SemVerPreIdent[] = [];
  if (preSplit) {
    const prePart = preSplit[1];
    if (prePart.length === 0) {
      throw new Error(`empty SemVer pre-release: "${raw}"`);
    }
    for (const ident of prePart.split(".")) {
      if (ident.length === 0) {
        throw new Error(`invalid SemVer pre-release identifier: "${raw}"`);
      }
      let allDigits = true;
      for (let i = 0; i < ident.length; i += 1) {
        const code = ident.charCodeAt(i);
        if (!isAsciiAlphaNumOrHyphen(code)) {
          throw new Error(`invalid SemVer pre-release identifier: "${raw}"`);
        }
        if (!isAsciiDigit(code)) {
          allDigits = false;
        }
      }
      if (allDigits) {
        pre.push({ kind: "numeric", value: parseSemVerU64NoLeadingZero(ident, raw) });
      } else {
        pre.push({ kind: "alphanum", value: ident });
      }
    }
  }

  return { major, minor, patch, pre };
}

export function compareSemVer(a: SimpleSemVer, b: SimpleSemVer): number {
  if (a.major !== b.major) return a.major < b.major ? -1 : 1;
  if (a.minor !== b.minor) return a.minor < b.minor ? -1 : 1;
  if (a.patch !== b.patch) return a.patch < b.patch ? -1 : 1;

  const aHasPre = a.pre.length > 0;
  const bHasPre = b.pre.length > 0;
  if (!aHasPre && !bHasPre) return 0;
  if (!aHasPre && bHasPre) return 1;
  if (aHasPre && !bHasPre) return -1;

  const minLen = Math.min(a.pre.length, b.pre.length);
  for (let i = 0; i < minLen; i += 1) {
    const ia = a.pre[i]!;
    const ib = b.pre[i]!;
    if (ia.kind === "numeric" && ib.kind === "numeric") {
      if (ia.value !== ib.value) return ia.value < ib.value ? -1 : 1;
    } else if (ia.kind === "numeric" && ib.kind === "alphanum") {
      return -1;
    } else if (ia.kind === "alphanum" && ib.kind === "numeric") {
      return 1;
    } else if (ia.kind === "alphanum" && ib.kind === "alphanum") {
      const ord = compareAsciiLex(ia.value, ib.value);
      if (ord !== 0) return ord;
    }
  }
  if (a.pre.length === b.pre.length) return 0;
  return a.pre.length < b.pre.length ? -1 : 1;
}

function isLeapYear(year: number): boolean {
  return (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
}

function daysInMonth(year: number, month: number): number {
  switch (month) {
    case 1:
    case 3:
    case 5:
    case 7:
    case 8:
    case 10:
    case 12:
      return 31;
    case 4:
    case 6:
    case 9:
    case 11:
      return 30;
    case 2:
      return isLeapYear(year) ? 29 : 28;
    default:
      return 0;
  }
}

function daysFromCivil(year: number, month: number, day: number): number {
  const y = year - (month <= 2 ? 1 : 0);
  const era = Math.trunc((y >= 0 ? y : y - 399) / 400);
  const yoe = y - era * 400;
  const doy = Math.trunc((153 * (month > 2 ? month - 3 : month + 9) + 2) / 5) + day - 1;
  const doe = yoe * 365 + Math.trunc(yoe / 4) - Math.trunc(yoe / 100) + doy;
  return era * 146_097 + doe - 719_468;
}

function parseFixedAsciiDigits(raw: string): number | null {
  if (raw.length === 0) return null;
  let value = 0;
  for (let i = 0; i < raw.length; i += 1) {
    const code = raw.charCodeAt(i);
    if (!isAsciiDigit(code)) return null;
    value = value * 10 + (code - 0x30);
  }
  return value;
}

/** Parses strict RFC 3339 timestamps into Unix nanoseconds (matching Rust `parse_rfc3339_unix_time`). */
export function parseRfc3339UnixNanos(raw: string): bigint | null {
  if (!isAsciiString(raw) || raw.length < 20 || raw.length > MAX_TIMESTAMP_LEN) {
    return null;
  }
  if (
    raw[4] !== "-"
    || raw[7] !== "-"
    || (raw[10] !== "T" && raw[10] !== "t")
    || raw[13] !== ":"
    || raw[16] !== ":"
  ) {
    return null;
  }
  const year = parseFixedAsciiDigits(raw.slice(0, 4));
  const month = parseFixedAsciiDigits(raw.slice(5, 7));
  const day = parseFixedAsciiDigits(raw.slice(8, 10));
  const hour = parseFixedAsciiDigits(raw.slice(11, 13));
  const minute = parseFixedAsciiDigits(raw.slice(14, 16));
  const second = parseFixedAsciiDigits(raw.slice(17, 19));
  if (
    year === null
    || month === null
    || day === null
    || hour === null
    || minute === null
    || second === null
  ) {
    return null;
  }
  if (
    month < 1
    || month > 12
    || day === 0
    || day > daysInMonth(year, month)
    || hour > 23
    || minute > 59
    || second > 59
  ) {
    return null;
  }

  let rest = raw.slice(19);
  let subsecNanos = 0;
  if (rest.startsWith(".")) {
    const afterDot = rest.slice(1);
    let digits = 0;
    while (digits < afterDot.length && isAsciiDigit(afterDot.charCodeAt(digits))) {
      digits += 1;
    }
    if (digits === 0) return null;
    let scale = 100_000_000;
    const limit = Math.min(digits, 9);
    for (let i = 0; i < limit; i += 1) {
      subsecNanos += (afterDot.charCodeAt(i) - 0x30) * scale;
      scale = Math.trunc(scale / 10);
    }
    rest = afterDot.slice(digits);
  }

  let offsetSecs: number;
  if (rest === "Z" || rest === "z") {
    offsetSecs = 0;
  } else if (rest.startsWith("+") || rest.startsWith("-")) {
    const sign = rest[0];
    const tz = rest.slice(1);
    if (tz.length !== 5 || tz[2] !== ":") return null;
    const oh = parseFixedAsciiDigits(tz.slice(0, 2));
    const om = parseFixedAsciiDigits(tz.slice(3, 5));
    if (oh === null || om === null || oh > 23 || om > 59) return null;
    const mag = oh * 3600 + om * 60;
    offsetSecs = sign === "+" ? mag : -mag;
  } else {
    return null;
  }

  const days = daysFromCivil(year, month, day);
  const secs = days * 86_400 + hour * 3600 + minute * 60 + second - offsetSecs;
  return BigInt(secs) * 1_000_000_000n + BigInt(subsecNanos);
}

export function isValidAnnouncementId(raw: string): boolean {
  if (raw.length === 0 || raw.length > MAX_ITEM_ID_LEN) return false;
  for (let i = 0; i < raw.length; i += 1) {
    const code = raw.charCodeAt(i);
    const valid =
      isAsciiAlphaNumOrHyphen(code)
      || code === 0x2e // '.'
      || code === 0x5f; // '_'
    if (!valid) return false;
  }
  return true;
}

function normalizeCategory(raw: string): AnnouncementCategory {
  switch (raw.trim().toLowerCase()) {
    case "event":
      return "event";
    case "update":
      return "update";
    case "maintenance":
      return "maintenance";
    default:
      return "notice";
  }
}

function normalizeLocalizedMap(
  raw: unknown,
  itemId: string,
  field: "title" | "body",
): ReadonlyArray<readonly [string, string]> {
  if (!isPlainObject(raw)) {
    throw new Error(`announcement "${itemId}" has invalid localized ${field}`);
  }
  const map = new Map<string, string>();
  for (const [k, v] of Object.entries(raw)) {
    if (typeof v !== "string") {
      throw new Error(`announcement "${itemId}" has non-string localized ${field}`);
    }
    const kTrim = k.trim();
    const vTrim = v.trim();
    if (kTrim.length > 0 && vTrim.length > 0) {
      map.set(kTrim, vTrim);
    }
  }
  if (map.size === 0) {
    throw new Error(
      field === "title"
        ? `announcement "${itemId}" has no localized titles`
        : `announcement "${itemId}" has no localized body`,
    );
  }
  return [...map.entries()].sort((a, b) => compareAsciiLex(a[0], b[0]));
}

export function validateAnnouncementsFeed(
  raw: unknown,
  expectedAppId: string,
): ValidatedAnnouncementFeed {
  if (!isPlainObject(raw)) {
    throw new Error("invalid announcements feed JSON: expected object");
  }
  if (raw.schemaVersion !== ANNOUNCEMENTS_SCHEMA_VERSION) {
    throw new Error(`unsupported announcements schemaVersion ${String(raw.schemaVersion)}`);
  }
  if (typeof raw.id !== "string" || raw.id !== expectedAppId) {
    throw new Error(
      `announcements feed app id ${JSON.stringify(raw.id)} does not match ${JSON.stringify(expectedAppId)}`,
    );
  }
  if (raw.updatedAt !== undefined && raw.updatedAt !== null) {
    if (typeof raw.updatedAt !== "string" || parseRfc3339UnixNanos(raw.updatedAt) === null) {
      throw new Error(`invalid updatedAt timestamp: ${JSON.stringify(raw.updatedAt)}`);
    }
  }
  if (!Array.isArray(raw.items)) {
    throw new Error("invalid announcements feed JSON: missing items array");
  }
  if (raw.items.length > MAX_ANNOUNCEMENTS_ITEMS) {
    throw new Error(`announcements feed exceeds maximum ${MAX_ANNOUNCEMENTS_ITEMS} items`);
  }

  const seenIds = new Set<string>();
  const items: ValidatedAnnouncement[] = [];

  for (const entry of raw.items) {
    if (!isPlainObject(entry)) {
      throw new Error("invalid announcement entry: expected object");
    }
    if (typeof entry.id !== "string") {
      throw new Error(`invalid announcement id: ${JSON.stringify(entry.id)}`);
    }
    const id = entry.id.trim();
    if (!isValidAnnouncementId(id)) {
      throw new Error(`invalid announcement id: ${JSON.stringify(entry.id)}`);
    }
    if (seenIds.has(id)) {
      throw new Error(`duplicate announcement id: "${id}"`);
    }
    seenIds.add(id);

    if (entry.category !== undefined && entry.category !== null && typeof entry.category !== "string") {
      throw new Error(`invalid category for announcement "${id}"`);
    }
    const category = normalizeCategory(typeof entry.category === "string" ? entry.category : "");

    if (typeof entry.publishedAt !== "string") {
      throw new Error(`invalid publishedAt RFC 3339 timestamp for "${id}"`);
    }
    const publishedUnixNanos = parseRfc3339UnixNanos(entry.publishedAt);
    if (publishedUnixNanos === null) {
      throw new Error(`invalid publishedAt RFC 3339 timestamp for "${id}"`);
    }

    if (entry.pinned !== undefined && entry.pinned !== null && typeof entry.pinned !== "boolean") {
      throw new Error(`invalid pinned flag for announcement "${id}"`);
    }
    const pinned = entry.pinned === true;

    const channels: string[] = [];
    if (entry.channels !== undefined && entry.channels !== null) {
      if (!Array.isArray(entry.channels)) {
        throw new Error(`invalid channels for announcement "${id}"`);
      }
      for (const ch of entry.channels) {
        if (typeof ch !== "string") {
          throw new Error(`invalid channel entry for announcement "${id}"`);
        }
        const normalized = ch.trim().toLowerCase();
        if (normalized.length > 0) {
          channels.push(normalized);
        }
      }
    }

    let minVersion: SimpleSemVer | null = null;
    if (entry.minVersion !== undefined && entry.minVersion !== null) {
      if (typeof entry.minVersion !== "string") {
        throw new Error(`invalid minVersion for announcement "${id}"`);
      }
      minVersion = parseSemVer(entry.minVersion);
    }

    let maxVersion: SimpleSemVer | null = null;
    if (entry.maxVersion !== undefined && entry.maxVersion !== null) {
      if (typeof entry.maxVersion !== "string") {
        throw new Error(`invalid maxVersion for announcement "${id}"`);
      }
      maxVersion = parseSemVer(entry.maxVersion);
    }

    if (minVersion !== null && maxVersion !== null && compareSemVer(minVersion, maxVersion) > 0) {
      throw new Error(`announcement "${id}" has minVersion greater than maxVersion`);
    }

    const title = normalizeLocalizedMap(entry.title, id, "title");
    const body = normalizeLocalizedMap(entry.body, id, "body");

    items.push({
      id,
      category,
      publishedAt: entry.publishedAt,
      publishedUnixNanos,
      pinned,
      channels,
      minVersion,
      maxVersion,
      title,
      body,
    });
  }

  return { items };
}

/** Verifies Ed25519 signature over `b"nsh-updater-manifest\0" || feedBytes` using WebCrypto. */
export async function verifyAnnouncementsSignature(
  publicKeyB64: string,
  feedBytes: Uint8Array,
  sigBytes: Uint8Array,
): Promise<void> {
  if (feedBytes.byteLength > MAX_ANNOUNCEMENTS_BYTES) {
    throw new Error(`announcements feed exceeds maximum ${MAX_ANNOUNCEMENTS_BYTES} bytes`);
  }
  if (sigBytes.byteLength > MAX_SIGNATURE_BYTES) {
    throw new Error(`announcements signature exceeds maximum ${MAX_SIGNATURE_BYTES} bytes`);
  }

  const pubKeyBytes = decodeBase64Strict(publicKeyB64);
  if (!pubKeyBytes || pubKeyBytes.byteLength !== 32) {
    throw new Error("announcements signature verification failed: invalid Ed25519 publicKey");
  }

  let sigText: string;
  try {
    sigText = UTF8_DECODER_FATAL.decode(sigBytes);
  } catch {
    throw new Error("announcements signature verification failed: signature is not valid UTF-8");
  }

  const signatureBytes = decodeBase64Strict(sigText);
  if (!signatureBytes || signatureBytes.byteLength !== 64) {
    throw new Error("announcements signature verification failed: invalid Ed25519 signature encoding");
  }

  const framed = new Uint8Array(DOMAIN_SEPARATOR.byteLength + feedBytes.byteLength);
  framed.set(DOMAIN_SEPARATOR, 0);
  framed.set(feedBytes, DOMAIN_SEPARATOR.byteLength);

  let verified = false;
  try {
    const cryptoKey = await crypto.subtle.importKey(
      "raw",
      pubKeyBytes,
      { name: "Ed25519" },
      false,
      ["verify"],
    );
    verified = await crypto.subtle.verify("Ed25519", cryptoKey, signatureBytes, framed);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw new Error(`announcements signature verification failed: ${detail}`);
  }

  if (!verified) {
    throw new Error("announcements signature verification failed: the signature does not match the app's publicKey");
  }
}

export async function verifyAndParseAnnouncementsFeed(
  publicKey: string,
  expectedAppId: string,
  feedBytes: Uint8Array,
  sigBytes: Uint8Array,
): Promise<ValidatedAnnouncementFeed> {
  await verifyAnnouncementsSignature(publicKey, feedBytes, sigBytes);
  let feedText: string;
  try {
    feedText = UTF8_DECODER_FATAL.decode(feedBytes);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw new Error(`announcements feed is not valid UTF-8: ${detail}`);
  }
  let raw: unknown;
  try {
    raw = JSON.parse(feedText);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw new Error(`invalid announcements feed JSON: ${detail}`);
  }
  return validateAnnouncementsFeed(raw, expectedAppId);
}

function pushUniqueCandidate(candidates: string[], candidate: string): void {
  if (candidate.length > 0 && !candidates.includes(candidate)) {
    candidates.push(candidate);
  }
}

export function resolveLocalizedEntry(
  entries: ReadonlyArray<readonly [string, string]>,
  locale: string,
): string {
  const normalized = locale.trim().replaceAll("_", "-");
  const lower = normalized.toLowerCase();
  const candidates: string[] = [];
  if (lower.length > 0) {
    pushUniqueCandidate(candidates, lower);
    if (lower === "zh" || lower === "zh-cn" || lower === "zh-sg") {
      pushUniqueCandidate(candidates, "zh-hans");
    } else if (lower === "zh-tw" || lower === "zh-hk" || lower === "zh-mo") {
      pushUniqueCandidate(candidates, "zh-hant");
    }
    const baseSplit = splitOnce(lower, "-");
    if (baseSplit) {
      pushUniqueCandidate(candidates, baseSplit[0]);
    }
  }
  pushUniqueCandidate(candidates, "en");
  pushUniqueCandidate(candidates, "zh-hans");

  for (const candidate of candidates) {
    const match = entries.find(([k]) => k.replaceAll("_", "-").toLowerCase() === candidate);
    if (match) return match[1];
  }
  return entries[0]?.[1] ?? "";
}

function normalizeChannelToken(raw: string): string {
  const trimmed = raw.trim().toLowerCase();
  return trimmed.length > 0 ? trimmed : "stable";
}

function itemMatchesContext(
  item: ValidatedAnnouncement,
  channel: string,
  runningVersion: SimpleSemVer | null,
): boolean {
  if (item.channels.length > 0) {
    const effective = normalizeChannelToken(channel);
    if (!item.channels.some((c) => normalizeChannelToken(c) === effective)) {
      return false;
    }
  }
  if (runningVersion !== null) {
    if (item.minVersion !== null && compareSemVer(runningVersion, item.minVersion) < 0) {
      return false;
    }
    if (item.maxVersion !== null && compareSemVer(runningVersion, item.maxVersion) > 0) {
      return false;
    }
  }
  return true;
}

export function visibleItemsSorted(
  feed: ValidatedAnnouncementFeed,
  channel: string,
  runningVersion: SimpleSemVer | null,
): readonly ValidatedAnnouncement[] {
  const indexed: Array<{ readonly index: number; readonly item: ValidatedAnnouncement }> = [];
  for (let i = 0; i < feed.items.length; i += 1) {
    const item = feed.items[i]!;
    if (itemMatchesContext(item, channel, runningVersion)) {
      indexed.push({ index: i, item });
    }
  }
  indexed.sort((a, b) => {
    if (a.item.pinned !== b.item.pinned) {
      return a.item.pinned ? -1 : 1;
    }
    if (a.item.publishedUnixNanos !== b.item.publishedUnixNanos) {
      return a.item.publishedUnixNanos > b.item.publishedUnixNanos ? -1 : 1;
    }
    return a.index - b.index;
  });
  return indexed.map((entry) => entry.item);
}

export function sanitizeReadIds(raw: readonly unknown[]): string[] {
  const deduped: string[] = [];
  const seen = new Set<string>();
  for (const entry of raw) {
    if (typeof entry !== "string") continue;
    const trimmed = entry.trim();
    if (isValidAnnouncementId(trimmed) && !seen.has(trimmed)) {
      seen.add(trimmed);
      deduped.push(trimmed);
    }
  }
  if (deduped.length > MAX_READ_IDS) {
    return deduped.slice(deduped.length - MAX_READ_IDS);
  }
  return deduped;
}

export function recordReadId(readIds: string[], id: string): void {
  const existing = readIds.indexOf(id);
  if (existing !== -1) {
    readIds.splice(existing, 1);
  }
  readIds.push(id);
  if (readIds.length > MAX_READ_IDS) {
    readIds.splice(0, readIds.length - MAX_READ_IDS);
  }
}

function buildSnapshot(
  supported: boolean,
  feed: ValidatedAnnouncementFeed | null,
  readIds: readonly string[],
  fetchedAtMs: number,
  locale: string,
  channel: string,
  runningVersion: SimpleSemVer | null,
): AnnouncementsSnapshot {
  if (!supported) {
    return {
      supported: false,
      fetchedAtMs: 0,
      unreadCount: 0,
      items: [],
    };
  }
  const readSet = new Set(readIds);
  const items: AnnouncementItem[] = [];
  let unreadCount = 0;
  if (feed !== null) {
    for (const item of visibleItemsSorted(feed, channel, runningVersion)) {
      const read = readSet.has(item.id);
      if (!read) unreadCount += 1;
      items.push({
        id: item.id,
        category: item.category,
        publishedAt: item.publishedAt,
        pinned: item.pinned,
        read,
        title: resolveLocalizedEntry(item.title, locale),
        body: resolveLocalizedEntry(item.body, locale),
      });
    }
  }
  return {
    supported: true,
    fetchedAtMs,
    unreadCount,
    items,
  };
}

function isRedirectStatus(status: number): boolean {
  return status === 301 || status === 302 || status === 303 || status === 307 || status === 308;
}

async function cancelBodyQuietly(response: Response): Promise<void> {
  if (response.body && typeof response.body.cancel === "function") {
    await response.body.cancel().catch(() => {});
  }
}

async function readBoundedBytes(
  response: Response,
  url: string,
  maxBytes: number,
): Promise<Uint8Array> {
  const safeUrl = redactUrl(url);
  const contentLengthHeader = response.headers?.get("content-length");
  if (contentLengthHeader !== null && contentLengthHeader !== undefined) {
    const trimmed = contentLengthHeader.trim();
    if (/^\d+$/.test(trimmed)) {
      const declared = Number(trimmed);
      if (Number.isFinite(declared) && declared > maxBytes) {
        await cancelBodyQuietly(response);
        throw new Error(`response from ${safeUrl} exceeds maximum ${maxBytes} bytes`);
      }
    }
  }

  if (response.body && typeof response.body.getReader === "function") {
    const reader = response.body.getReader();
    const chunks: Uint8Array[] = [];
    let total = 0;
    try {
      while (true) {
        const result = await reader.read();
        if (result.done) break;
        const chunk = result.value instanceof Uint8Array
          ? result.value
          : new Uint8Array(result.value);
        total += chunk.byteLength;
        if (total > maxBytes) {
          await reader.cancel().catch(() => {});
          throw new Error(`response from ${safeUrl} exceeds maximum ${maxBytes} bytes`);
        }
        chunks.push(chunk);
      }
    } finally {
      try {
        reader.releaseLock();
      } catch {
        // Ignore if stream already errored or cancelled.
      }
    }
    const merged = new Uint8Array(total);
    let offset = 0;
    for (const chunk of chunks) {
      merged.set(chunk, offset);
      offset += chunk.byteLength;
    }
    return merged;
  }

  const bytes = typeof response.bytes === "function"
    ? await response.bytes()
    : new Uint8Array(await response.arrayBuffer());
  if (bytes.byteLength > maxBytes) {
    throw new Error(`response from ${safeUrl} exceeds maximum ${maxBytes} bytes`);
  }
  return bytes;
}

async function fetchWithSafeRedirects(
  fetchFn: AnnouncementsFetch,
  initialUrl: string,
  allowLoopbackHttp: boolean,
  signal: AbortSignal,
): Promise<Response> {
  validateAnnouncementsUrl(initialUrl, allowLoopbackHttp);
  let currentUrl = initialUrl;
  let currentAllowLoopback = allowLoopbackHttp && !isHttpsUrl(currentUrl);

  for (let hop = 0; hop <= MAX_ANNOUNCEMENTS_REDIRECTS; hop += 1) {
    let response: Response;
    try {
      response = await fetchFn(currentUrl, {
        method: "GET",
        redirect: "manual",
        signal,
      });
    } catch (cause) {
      const detail = cause instanceof Error ? cause.message : String(cause);
      throw new Error(`HTTP request failed for ${redactUrl(currentUrl)}: ${detail}`);
    }

    // Defense-in-depth: validate final response URL if a runtime or shim followed redirects.
    if (typeof response.url === "string" && response.url.length > 0 && response.url !== currentUrl) {
      validateAnnouncementsUrl(response.url, currentAllowLoopback && !isHttpsUrl(currentUrl));
    }

    if (isRedirectStatus(response.status)) {
      const location = response.headers?.get("location");
      await cancelBodyQuietly(response);
      if (!location) {
        throw new Error(`redirect HTTP ${response.status} missing Location header`);
      }
      currentUrl = resolveRedirectUrl(currentUrl, location, currentAllowLoopback);
      currentAllowLoopback = currentAllowLoopback && !isHttpsUrl(currentUrl);
      continue;
    }

    return response;
  }

  throw new Error(`too many redirects fetching ${redactUrl(initialUrl)}`);
}

type FetchedFeedResult =
  | { readonly kind: "not_found"; readonly fetchedAtMs: number }
  | {
      readonly kind: "verified";
      readonly feed: ValidatedAnnouncementFeed;
      readonly feedJson: string;
      readonly signature: string;
      readonly fetchedAtMs: number;
    };

async function fetchSignedFeed(
  fetchFn: AnnouncementsFetch,
  endpoint: AnnouncementsEndpoint,
  expectedAppId: string,
  now: () => number,
  timeoutMs: number,
): Promise<FetchedFeedResult> {
  const allowLoopback = isLoopbackHttpUrl(endpoint.feedUrl);
  validateAnnouncementsUrl(endpoint.feedUrl, allowLoopback);
  const sigUrl = `${endpoint.feedUrl}.sig`;
  validateAnnouncementsUrl(sigUrl, allowLoopback);

  const controller = new AbortController();
  const timer = setTimeout(() => {
    controller.abort(new Error("announcements request timed out"));
  }, timeoutMs);

  try {
    const feedResponse = await fetchWithSafeRedirects(
      fetchFn,
      endpoint.feedUrl,
      allowLoopback,
      controller.signal,
    );
    if (feedResponse.status === 404) {
      await cancelBodyQuietly(feedResponse);
      return { kind: "not_found", fetchedAtMs: now() };
    }
    if (feedResponse.status !== 200) {
      await cancelBodyQuietly(feedResponse);
      throw new Error(`HTTP ${feedResponse.status} fetching ${redactUrl(endpoint.feedUrl)}`);
    }
    const feedBytes = await readBoundedBytes(feedResponse, endpoint.feedUrl, MAX_ANNOUNCEMENTS_BYTES);

    const sigResponse = await fetchWithSafeRedirects(
      fetchFn,
      sigUrl,
      allowLoopback,
      controller.signal,
    );
    if (sigResponse.status !== 200) {
      await cancelBodyQuietly(sigResponse);
      throw new Error(`HTTP ${sigResponse.status} fetching ${redactUrl(sigUrl)}`);
    }
    const sigBytes = await readBoundedBytes(sigResponse, sigUrl, MAX_SIGNATURE_BYTES);

    const feed = await verifyAndParseAnnouncementsFeed(
      endpoint.publicKey,
      expectedAppId,
      feedBytes,
      sigBytes,
    );
    const feedJson = UTF8_DECODER_FATAL.decode(feedBytes);
    const signature = UTF8_DECODER_FATAL.decode(sigBytes);

    return {
      kind: "verified",
      feed,
      feedJson,
      signature,
      fetchedAtMs: now(),
    };
  } finally {
    clearTimeout(timer);
  }
}

type ParsedReadState =
  | { readonly ok: true; readonly readIds: string[] }
  | { readonly ok: false; readonly error: string };

interface VerifiedCachedFeed {
  readonly feed: ValidatedAnnouncementFeed;
  readonly record: CachedFeedStorageRecord;
}

function parseLegacyAnnouncementsData(raw: unknown): LegacyAnnouncementsData | null {
  if (!isPlainObject(raw)) return null;
  const stateJson = typeof raw.stateJson === "string" ? raw.stateJson : null;
  const cacheJson = typeof raw.cacheJson === "string" ? raw.cacheJson : null;
  return { stateJson, cacheJson };
}

function parseReadStateRecord(rawText: string): ParsedReadState {
  let parsed: unknown;
  try {
    parsed = JSON.parse(rawText);
  } catch (cause) {
    return { ok: false, error: cause instanceof Error ? cause.message : String(cause) };
  }
  if (!isPlainObject(parsed)) {
    return { ok: false, error: "failed parsing announcements read state: expected object" };
  }
  if (parsed.schemaVersion !== ANNOUNCEMENTS_SCHEMA_VERSION) {
    return {
      ok: false,
      error: `unsupported schemaVersion ${String(parsed.schemaVersion)} in announcements read state`,
    };
  }
  if (parsed.readIds !== undefined && !Array.isArray(parsed.readIds)) {
    return { ok: false, error: "invalid readIds in announcements read state" };
  }
  return { ok: true, readIds: sanitizeReadIds(parsed.readIds ?? []) };
}

export function createAnnouncementsFeedClient(
  options: AnnouncementsFeedClientOptions,
): AnnouncementsFeedClient {
  const endpoint = options.endpoint;
  const expectedAppId = options.expectedAppId;
  const fetchFn: AnnouncementsFetch = options.fetch ?? ((input, init) => fetch(input, init));
  const storage: AnnouncementsStorageAdapter = options.storage ?? Storage;
  const legacyStore = options.legacyStore;
  const now = options.now ?? (() => Date.now());
  const timeoutMs = options.timeoutMs ?? ANNOUNCEMENTS_FETCH_TIMEOUT_MS;

  let runningVersion: SimpleSemVer | null = null;
  try {
    runningVersion = parseSemVer(options.appVersion);
  } catch {
    runningVersion = null;
  }

  let cacheLoaded = false;
  let readStateLoaded = false;
  let legacyCacheChecked = false;
  let legacyReadStateChecked = false;
  let refreshInFlight = false;
  let fetchedAtMs = 0;
  let hasVerifiedFeed = false;
  let feed: ValidatedAnnouncementFeed | null = null;
  let readIds: string[] = [];

  // Serialize storage reads/mutations so concurrent calls never lose or overwrite persisted read state.
  let storageQueue: Promise<void> = Promise.resolve();

  function enqueueStorage<T>(task: () => Promise<T>): Promise<T> {
    const run = storageQueue.then(task, task);
    storageQueue = run.then(() => undefined, () => undefined);
    return run;
  }

  async function verifyCachedFeedRecord(
    ep: AnnouncementsEndpoint,
    rawText: string,
  ): Promise<VerifiedCachedFeed | null> {
    try {
      validateAnnouncementsUrl(ep.feedUrl, isLoopbackHttpUrl(ep.feedUrl));
      const parsed = JSON.parse(rawText) as Record<string, unknown>;
      if (!isPlainObject(parsed)) return null;
      if (
        parsed.schemaVersion !== ANNOUNCEMENTS_SCHEMA_VERSION
        || typeof parsed.fetchedAtMs !== "number"
        || !Number.isFinite(parsed.fetchedAtMs)
        || parsed.fetchedAtMs < 0
        || typeof parsed.feedJson !== "string"
        || typeof parsed.signature !== "string"
      ) {
        return null;
      }
      if (
        parsed.feedUrl !== undefined
        && (typeof parsed.feedUrl !== "string" || parsed.feedUrl.trim() !== ep.feedUrl)
      ) {
        return null;
      }
      const verified = await verifyAndParseAnnouncementsFeed(
        ep.publicKey,
        expectedAppId,
        UTF8_ENCODER.encode(parsed.feedJson),
        UTF8_ENCODER.encode(parsed.signature),
      );
      return {
        feed: verified,
        record: {
          schemaVersion: ANNOUNCEMENTS_SCHEMA_VERSION,
          fetchedAtMs: Math.trunc(parsed.fetchedAtMs),
          feedUrl: ep.feedUrl,
          feedJson: parsed.feedJson,
          signature: parsed.signature,
        },
      };
    } catch {
      return null;
    }
  }

  async function persistReadIds(candidateIds: readonly string[]): Promise<void> {
    const record: ReadStateStorageRecord = {
      schemaVersion: ANNOUNCEMENTS_SCHEMA_VERSION,
      readIds: candidateIds,
    };
    await storage.setItem(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY, JSON.stringify(record));
  }

  async function persistCache(record: CachedFeedStorageRecord): Promise<void> {
    try {
      await storage.setItem(ANNOUNCEMENTS_CACHE_STORAGE_KEY, JSON.stringify(record));
    } catch {
      // Cache persistence failure is non-fatal when verification succeeded in memory.
    }
  }

  async function ensureLoadedLocked(
    ep: AnnouncementsEndpoint,
    requireReadState: boolean,
  ): Promise<void> {
    if (cacheLoaded && readStateLoaded) return;

    let rawCacheText: string | null = null;
    let rawCacheReadOk = true;
    if (!cacheLoaded) {
      try {
        rawCacheText = await storage.getItem(ANNOUNCEMENTS_CACHE_STORAGE_KEY);
      } catch {
        rawCacheReadOk = false;
      }
    }

    let rawReadText: string | null = null;
    let readErr: string | null = null;
    if (!readStateLoaded) {
      try {
        rawReadText = await storage.getItem(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY);
      } catch (cause) {
        readErr = cause instanceof Error ? cause.message : String(cause);
      }
    }

    if (!cacheLoaded && rawCacheReadOk && rawCacheText !== null) {
      legacyCacheChecked = true;
    }
    if (!readStateLoaded && readErr === null && rawReadText !== null) {
      legacyReadStateChecked = true;
    }

    const needLegacyCache =
      !cacheLoaded && !legacyCacheChecked && rawCacheReadOk && rawCacheText === null;
    const needLegacyRead =
      !readStateLoaded && !legacyReadStateChecked && readErr === null && rawReadText === null;
    let cachePersistFailed = false;
    let legacyReadFailed = false;

    if (legacyStore && (needLegacyCache || needLegacyRead)) {
      let legacy: LegacyAnnouncementsData | null = null;
      try {
        legacy = parseLegacyAnnouncementsData(await legacyStore.read());
      } catch {
        legacyReadFailed = true;
      }

      if (!legacyReadFailed) {
        if (legacy === null) {
          if (needLegacyCache) legacyCacheChecked = true;
          if (needLegacyRead) legacyReadStateChecked = true;
        } else {
          let retireState = false;
          let retireCache = false;
          let statePersistFailed = false;

          if (needLegacyRead) {
            if (legacy.stateJson === null) {
              legacyReadStateChecked = true;
            } else {
              const parsedState = parseReadStateRecord(legacy.stateJson);
              if (parsedState.ok) {
                try {
                  await persistReadIds(parsedState.readIds);
                  const merged = [...parsedState.readIds];
                  for (const id of readIds) {
                    recordReadId(merged, id);
                  }
                  readIds = merged;
                  readStateLoaded = true;
                  legacyReadStateChecked = true;
                  retireState = true;
                } catch (cause) {
                  statePersistFailed = true;
                  readErr = cause instanceof Error ? cause.message : String(cause);
                }
              } else {
                legacyReadStateChecked = true;
              }
            }
          }

          if (needLegacyCache) {
            if (legacy.cacheJson === null) {
              // Either legacy cache did not exist or was unreadable/oversize UTF-8; safe to retire.
              retireCache = true;
              legacyCacheChecked = true;
            } else {
              const verifiedCache = await verifyCachedFeedRecord(ep, legacy.cacheJson);
              if (verifiedCache !== null) {
                try {
                  await storage.setItem(
                    ANNOUNCEMENTS_CACHE_STORAGE_KEY,
                    JSON.stringify(verifiedCache.record),
                  );
                  if (!hasVerifiedFeed) {
                    feed = verifiedCache.feed;
                    fetchedAtMs = verifiedCache.record.fetchedAtMs;
                    hasVerifiedFeed = true;
                  }
                  cacheLoaded = true;
                  legacyCacheChecked = true;
                  retireCache = true;
                } catch {
                  cachePersistFailed = true;
                }
              } else {
                // Untrusted, tampered, schema-mismatched, or wrong-key legacy cache: ignore and retire.
                retireCache = true;
                legacyCacheChecked = true;
              }
            }
          }

          const shouldRetireState = retireState && !statePersistFailed;
          const shouldRetireCache = retireCache && !cachePersistFailed;
          if (shouldRetireState || shouldRetireCache) {
            try {
              await legacyStore.retire({
                state: shouldRetireState,
                cache: shouldRetireCache,
              });
            } catch {
              // Best-effort retirement after Storage persistence has already succeeded.
            }
          }
        }
      }
    }

    if (
      !cacheLoaded
      && !cachePersistFailed
      && rawCacheReadOk
      && !(needLegacyCache && legacyReadFailed)
    ) {
      if (rawCacheText !== null) {
        const verified = await verifyCachedFeedRecord(ep, rawCacheText);
        if (verified !== null && !hasVerifiedFeed) {
          feed = verified.feed;
          fetchedAtMs = verified.record.fetchedAtMs;
          hasVerifiedFeed = true;
        }
      }
      cacheLoaded = true;
    }

    if (!readStateLoaded && readErr === null && !(needLegacyRead && legacyReadFailed)) {
      if (rawReadText === null) {
        readStateLoaded = true;
      } else {
        const parsedState = parseReadStateRecord(rawReadText);
        if (parsedState.ok) {
          const merged = [...parsedState.readIds];
          for (const id of readIds) {
            recordReadId(merged, id);
          }
          readIds = merged;
          readStateLoaded = true;
        } else {
          // Leave readStateLoaded = false so destructive writes never overwrite corrupt history.
          readErr = parsedState.error;
        }
      }
    }

    if (requireReadState && readErr !== null) {
      throw new Error(readErr);
    }
  }

  async function ensureLoaded(ep: AnnouncementsEndpoint, requireReadState: boolean): Promise<void> {
    if (cacheLoaded && readStateLoaded) return;
    await enqueueStorage(() => ensureLoadedLocked(ep, requireReadState));
  }

  return {
    async announcementsSnapshot(locale: string, channel: string): Promise<AnnouncementsSnapshot> {
      if (!endpoint) {
        return buildSnapshot(false, null, [], 0, locale, channel, runningVersion);
      }
      await ensureLoaded(endpoint, false);
      return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
    },

    async announcementsRefresh(locale: string, channel: string): Promise<AnnouncementsSnapshot> {
      if (!endpoint) {
        throw new Error("announcements feed is not configured for this build");
      }
      await ensureLoaded(endpoint, false);
      if (refreshInFlight) {
        throw new Error("an announcements refresh is already in progress");
      }
      refreshInFlight = true;
      try {
        const fetched = await fetchSignedFeed(fetchFn, endpoint, expectedAppId, now, timeoutMs);
        if (fetched.kind === "not_found") {
          if (hasVerifiedFeed) {
            throw new Error(
              `HTTP 404 fetching ${redactUrl(endpoint.feedUrl)}; keeping existing verified announcements cache`,
            );
          }
          feed = { items: [] };
          fetchedAtMs = fetched.fetchedAtMs;
          return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
        }

        const cacheRecord: CachedFeedStorageRecord = {
          schemaVersion: ANNOUNCEMENTS_SCHEMA_VERSION,
          fetchedAtMs: fetched.fetchedAtMs,
          feedUrl: endpoint.feedUrl,
          feedJson: fetched.feedJson,
          signature: fetched.signature,
        };
        await enqueueStorage(async () => {
          await persistCache(cacheRecord);
          feed = fetched.feed;
          fetchedAtMs = fetched.fetchedAtMs;
          hasVerifiedFeed = true;
          cacheLoaded = true;
          legacyCacheChecked = true;
        });
        return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
      } finally {
        refreshInFlight = false;
      }
    },

    async announcementsMarkRead(
      id: string,
      locale: string,
      channel: string,
    ): Promise<AnnouncementsSnapshot> {
      if (!endpoint) {
        throw new Error("announcements feed is not configured for this build");
      }
      const trimmedId = id.trim();
      if (!isValidAnnouncementId(trimmedId)) {
        throw new Error(`invalid announcement id: ${JSON.stringify(id)}`);
      }
      return enqueueStorage(async () => {
        await ensureLoadedLocked(endpoint, true);
        const candidateIds = [...readIds];
        recordReadId(candidateIds, trimmedId);
        // Persist BEFORE committing in-memory state so failed writes never diverge memory from Storage.
        await persistReadIds(candidateIds);
        readIds = candidateIds;
        return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
      });
    },

    async announcementsMarkAllRead(locale: string, channel: string): Promise<AnnouncementsSnapshot> {
      if (!endpoint) {
        throw new Error("announcements feed is not configured for this build");
      }
      return enqueueStorage(async () => {
        await ensureLoadedLocked(endpoint, true);
        const candidateIds = [...readIds];
        if (feed !== null) {
          for (const item of visibleItemsSorted(feed, channel, runningVersion)) {
            recordReadId(candidateIds, item.id);
          }
        }
        await persistReadIds(candidateIds);
        readIds = candidateIds;
        return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
      });
    },

    async announcementsClearReadState(
      locale: string,
      channel: string,
    ): Promise<AnnouncementsSnapshot> {
      return enqueueStorage(async () => {
        let legacyRetireFailed = false;
        if (legacyStore) {
          try {
            await legacyStore.retire({ state: true, cache: false });
          } catch {
            legacyRetireFailed = true;
          }
        }
        if (legacyRetireFailed) {
          // Persist an explicit empty sentinel so next launch sees Storage already populated as
          // empty instead of reimporting the undeleted legacy read-state file.
          await persistReadIds([]);
        } else {
          await storage.removeItem(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY);
        }
        readIds = [];
        readStateLoaded = true;
        legacyReadStateChecked = true;
        if (!endpoint) {
          return buildSnapshot(false, null, [], 0, locale, channel, runningVersion);
        }
        if (!cacheLoaded) {
          await ensureLoadedLocked(endpoint, false);
        }
        return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
      });
    },

    async reloadFromStorage(
      locale: string,
      channel: string,
    ): Promise<AnnouncementsSnapshot> {
      if (!endpoint) {
        return buildSnapshot(false, null, [], 0, locale, channel, runningVersion);
      }
      return enqueueStorage(async () => {
        const prevReadIds = readIds;

        // Reload only read state from Storage (replacing pre-restore IDs instead of merging)
        // and suppress legacy disk re-import when the restored key is absent. Keep any
        // already-loaded verified in-memory feed intact; load cached feed once if not yet loaded.
        readStateLoaded = false;
        legacyReadStateChecked = true;
        readIds = [];

        await ensureLoadedLocked(endpoint, false);

        if (!readStateLoaded) {
          readIds = prevReadIds;
        }
        return buildSnapshot(true, feed, readIds, fetchedAtMs, locale, channel, runningVersion);
      });
    },
  };
}
