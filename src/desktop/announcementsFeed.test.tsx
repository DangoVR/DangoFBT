import { expect, test } from "nsh/test";
import {
  ANNOUNCEMENTS_CACHE_STORAGE_KEY,
  ANNOUNCEMENTS_READ_IDS_STORAGE_KEY,
  MAX_ANNOUNCEMENTS_BYTES,
  MAX_READ_IDS,
  MAX_SIGNATURE_BYTES,
  compareSemVer,
  createAnnouncementsFeedClient,
  decodeBase64Strict,
  deriveAnnouncementsUrl,
  parseAnnouncementsEndpoint,
  parseRfc3339UnixNanos,
  parseSemVer,
  recordReadId,
  redactUrl,
  resolveLocalizedEntry,
  resolveRedirectUrl,
  validateAnnouncementsFeed,
  validateAnnouncementsUrl,
  verifyAndParseAnnouncementsFeed,
  visibleItemsSorted,
  type AnnouncementsEndpoint,
  type AnnouncementsFetch,
  type AnnouncementsLegacyStore,
  type AnnouncementsStorageAdapter,
  type LegacyAnnouncementsData,
} from "./announcementsFeed";

const TEST_APP_ID = "dev.dangovr.dangofbt";
// Deterministic Ed25519 test keys (matching former Rust announcements tests; never used for releases).
const TEST_SECRET_KEY_B64 = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
const TEST_PUBLIC_KEY_B64 = "iojj3XQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1w=";
const OTHER_PUBLIC_KEY_B64 = "O2onvM62pC1io6jQKm8Nc2UyFXcd4kOmOsBIoYtZ2ik=";

// Authoritative Ed25519 signature over `b"nsh-updater-manifest\0" || GOLDEN_FEED_JSON`
// produced by OpenSSL / `nsh_updater::sign(TEST_SECRET_KEY_B64, GOLDEN_FEED_JSON)`.
const GOLDEN_FEED_JSON =
  '{"schemaVersion":1,"id":"dev.dangovr.dangofbt","items":[{"id":"golden-1","category":"notice","publishedAt":"2026-12-21T16:00:00Z","title":{"en":"Golden"},"body":{"en":"Verified"}}]}';
const GOLDEN_SIGNATURE_B64 =
  "5Ch+db1Yla88Rsq/s3Dk+fA+bTuU49U+SRAEeIK3oTxLOEEZeHUlP9Nx+BOkoivFevbGhrkriFKqOdHx+9/dCw==";

// RFC 8410 Ed25519 PKCS#8 v1 header for a 32-byte raw seed.
const ED25519_PKCS8_PREFIX = new Uint8Array([
  0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
  0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
]);
const DOMAIN_PREFIX = new TextEncoder().encode("nsh-updater-manifest\0");
const ENCODER = new TextEncoder();

function encodeBase64(bytes: Uint8Array): string {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  let out = "";
  let i = 0;
  for (; i + 2 < bytes.length; i += 3) {
    const n = (bytes[i]! << 16) | (bytes[i + 1]! << 8) | bytes[i + 2]!;
    out += alphabet[(n >> 18) & 63]! + alphabet[(n >> 12) & 63]! + alphabet[(n >> 6) & 63]! + alphabet[n & 63]!;
  }
  const rem = bytes.length - i;
  if (rem === 1) {
    const n = bytes[i]! << 16;
    out += alphabet[(n >> 18) & 63]! + alphabet[(n >> 12) & 63]! + "==";
  } else if (rem === 2) {
    const n = (bytes[i]! << 16) | (bytes[i + 1]! << 8);
    out += alphabet[(n >> 18) & 63]! + alphabet[(n >> 12) & 63]! + alphabet[(n >> 6) & 63]! + "=";
  }
  return out;
}

type SubtleCryptoKey = Awaited<ReturnType<typeof crypto.subtle.importKey>>;

let cachedSigningKey: Promise<SubtleCryptoKey> | null = null;

function testSigningKey(): Promise<SubtleCryptoKey> {
  if (!cachedSigningKey) {
    cachedSigningKey = (async () => {
      const seed = decodeBase64Strict(TEST_SECRET_KEY_B64)!;
      const pkcs8 = new Uint8Array(ED25519_PKCS8_PREFIX.byteLength + seed.byteLength);
      pkcs8.set(ED25519_PKCS8_PREFIX, 0);
      pkcs8.set(seed, ED25519_PKCS8_PREFIX.byteLength);
      return crypto.subtle.importKey("pkcs8", pkcs8, { name: "Ed25519" }, false, ["sign"]);
    })();
  }
  return cachedSigningKey;
}

async function signTestFeed(payload: string): Promise<string> {
  const payloadBytes = ENCODER.encode(payload);
  const framed = new Uint8Array(DOMAIN_PREFIX.byteLength + payloadBytes.byteLength);
  framed.set(DOMAIN_PREFIX, 0);
  framed.set(payloadBytes, DOMAIN_PREFIX.byteLength);
  const sigBuf = await crypto.subtle.sign("Ed25519", await testSigningKey(), framed);
  return encodeBase64(new Uint8Array(sigBuf));
}

function createMemoryStorage(initial?: Record<string, string>): AnnouncementsStorageAdapter & {
  readonly data: Map<string, string>;
  failSetItem: boolean;
  failRemoveItem: boolean;
  failGetItemFor: ((key: string) => boolean) | null;
} {
  const data = new Map<string, string>(Object.entries(initial ?? {}));
  const store = {
    data,
    failSetItem: false,
    failRemoveItem: false,
    failGetItemFor: null as ((key: string) => boolean) | null,
    async getItem(key: string): Promise<string | null> {
      if (store.failGetItemFor?.(key)) {
        throw new Error(`storage read refused for ${key}`);
      }
      return data.has(key) ? data.get(key)! : null;
    },
    async setItem(key: string, value: string): Promise<void> {
      if (store.failSetItem) {
        throw new Error("storage write refused");
      }
      data.set(key, value);
    },
    async removeItem(key: string): Promise<void> {
      if (store.failRemoveItem) {
        throw new Error("storage remove refused");
      }
      data.delete(key);
    },
  };
  return store;
}

function mockResponse(
  body: Uint8Array | string | null,
  init: { status: number; headers?: Record<string, string>; url?: string },
): Response {
  const bytes = body === null
    ? new Uint8Array(0)
    : typeof body === "string"
      ? ENCODER.encode(body)
      : body;
  const headers = new Headers(init.headers);
  const stream = new ReadableStream<Uint8Array>({
    start(controller) {
      if (bytes.byteLength > 0) {
        controller.enqueue(bytes);
      }
      controller.close();
    },
  });
  return {
    status: init.status,
    ok: init.status >= 200 && init.status < 300,
    statusText: "",
    type: "basic",
    url: init.url ?? "",
    redirected: false,
    headers,
    body: stream,
    bodyUsed: false,
    async arrayBuffer() {
      return bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    },
    async bytes() {
      return bytes;
    },
    async text() {
      return new TextDecoder().decode(bytes);
    },
    async json() {
      return JSON.parse(new TextDecoder().decode(bytes));
    },
    async blob() {
      return new Blob([bytes]);
    },
    async formData() {
      throw new Error("unsupported");
    },
    clone() {
      return mockResponse(bytes, init);
    },
  } as unknown as Response;
}

function createRouteFetch(
  routes: ReadonlyMap<string, () => Response | Promise<Response>>,
): AnnouncementsFetch {
  return async (input) => {
    const handler = routes.get(input);
    if (!handler) {
      return mockResponse("not found", { status: 404, url: input });
    }
    return handler();
  };
}

function sampleFeedJson(): string {
  return JSON.stringify({
    schemaVersion: 1,
    id: TEST_APP_ID,
    updatedAt: "2026-12-21T16:00:00Z",
    items: [
      {
        id: "old-notice",
        category: "notice",
        publishedAt: "2026-12-01T08:00:00Z",
        pinned: false,
        channels: [],
        title: { en: "Old Notice", "zh-Hans": "旧通知" },
        body: { en: "Old body", "zh-Hans": "旧正文" },
      },
      {
        id: "pinned-event",
        category: "event",
        publishedAt: "2026-12-10T12:30:00+08:00",
        pinned: true,
        channels: [],
        title: { en: "Winter Event", "zh-Hans": "冬季活动" },
        body: { en: "Join **now**!", "zh-Hans": "立即加入！" },
      },
      {
        id: "nightly-only",
        category: "update",
        publishedAt: "2026-12-21T15:00:00Z",
        pinned: false,
        channels: ["nightly"],
        minVersion: "26.12.0-nightly.1",
        maxVersion: "26.12.0-nightly.9",
        title: { en: "Nightly Build", "zh-Hans": "每夜构建" },
        body: { en: "Nightly details", "zh-Hans": "每夜构建详情" },
      },
      {
        id: "future-version-only",
        category: "maintenance",
        publishedAt: "2026-12-22T00:00:00Z",
        pinned: false,
        channels: [],
        minVersion: "27.0.0",
        title: { en: "Future" },
        body: { en: "Future body" },
      },
    ],
  });
}

async function expectRejects(promise: Promise<unknown>, substring: string): Promise<void> {
  let err: unknown = null;
  try {
    await promise;
  } catch (caught) {
    err = caught;
  }
  expect(err).not.toBeNull();
  const message = err instanceof Error ? err.message : String(err);
  expect(message).toContain(substring);
}

test("crypto.subtle Ed25519 verifies authoritative nsh-updater-manifest golden vector and rejects tampering", async () => {
  // Verify TS PKCS#8 Ed25519 signing produces the exact bit-for-bit signature of OpenSSL / nsh_updater::sign.
  const derivedSig = await signTestFeed(GOLDEN_FEED_JSON);
  expect(derivedSig).toBe(GOLDEN_SIGNATURE_B64);

  // Valid golden signature passes.
  const verified = await verifyAndParseAnnouncementsFeed(
    TEST_PUBLIC_KEY_B64,
    TEST_APP_ID,
    ENCODER.encode(GOLDEN_FEED_JSON),
    ENCODER.encode(`${GOLDEN_SIGNATURE_B64}\n`),
  );
  expect(verified.items.length).toBe(1);
  expect(verified.items[0]!.id).toBe("golden-1");

  // Tampered payload fails.
  const tampered = GOLDEN_FEED_JSON.replace("Golden", "Tampered");
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      TEST_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(tampered),
      ENCODER.encode(GOLDEN_SIGNATURE_B64),
    ),
    "signature verification failed",
  );

  // Wrong public key fails.
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      OTHER_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(GOLDEN_FEED_JSON),
      ENCODER.encode(GOLDEN_SIGNATURE_B64),
    ),
    "signature verification failed",
  );

  // Invalid Base64 / non-canonical padding fails.
  expect(decodeBase64Strict("not-valid-b64!")).toBeNull();
  expect(decodeBase64Strict("AB==")).toBeNull();
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      TEST_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(GOLDEN_FEED_JSON),
      ENCODER.encode("!!!invalid!!!"),
    ),
    "signature verification failed",
  );

  // Duplicate IDs, missing items, and empty minVersion fail even when validly signed.
  const dupJson = JSON.stringify({
    schemaVersion: 1,
    id: TEST_APP_ID,
    items: [
      { id: "dup", publishedAt: "2026-12-21T00:00:00Z", title: { en: "A" }, body: { en: "B" } },
      { id: "dup", publishedAt: "2026-12-21T01:00:00Z", title: { en: "C" }, body: { en: "D" } },
    ],
  });
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      TEST_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(dupJson),
      ENCODER.encode(await signTestFeed(dupJson)),
    ),
    "duplicate announcement id",
  );

  const missingItemsJson = JSON.stringify({ schemaVersion: 1, id: TEST_APP_ID });
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      TEST_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(missingItemsJson),
      ENCODER.encode(await signTestFeed(missingItemsJson)),
    ),
    "missing items",
  );

  const emptyMinJson = JSON.stringify({
    schemaVersion: 1,
    id: TEST_APP_ID,
    items: [{
      id: "empty-min",
      category: "notice",
      publishedAt: "2026-12-21T08:00:00Z",
      minVersion: "",
      title: { en: "A" },
      body: { en: "B" },
    }],
  });
  await expectRejects(
    verifyAndParseAnnouncementsFeed(
      TEST_PUBLIC_KEY_B64,
      TEST_APP_ID,
      ENCODER.encode(emptyMinJson),
      ENCODER.encode(await signTestFeed(emptyMinJson)),
    ),
    "invalid SemVer",
  );
});

test("URL derivation, redaction, HTTPS/loopback validation, and safe redirects match Rust rules", () => {
  expect(deriveAnnouncementsUrl("https://updates.dangovr.dev/dangofbt/stable/latest.json"))
    .toBe("https://updates.dangovr.dev/dangofbt/announcements/latest.json");
  expect(deriveAnnouncementsUrl("https://updates.dangovr.dev/dangofbt/nightly/latest.json?x=1"))
    .toBe("https://updates.dangovr.dev/dangofbt/announcements/latest.json");
  expect(deriveAnnouncementsUrl("http://127.0.0.1:8080/beta/latest.json"))
    .toBe("http://127.0.0.1:8080/announcements/latest.json");
  expect(deriveAnnouncementsUrl("https://updates.dangovr.dev/latest.json")).toBeNull();
  expect(deriveAnnouncementsUrl("https://updates.dangovr.dev/dangofbt/stable/other.json")).toBeNull();

  expect(parseAnnouncementsEndpoint({
    announcementsUrl: "https://updates.dangovr.dev/dangofbt/announcements/latest.json",
    updaterPublicKey: TEST_PUBLIC_KEY_B64,
  })).toEqual({
    feedUrl: "https://updates.dangovr.dev/dangofbt/announcements/latest.json",
    publicKey: TEST_PUBLIC_KEY_B64,
  });
  expect(parseAnnouncementsEndpoint({
    announcementsUrl: "http://example.com/announcements/latest.json",
    updaterPublicKey: TEST_PUBLIC_KEY_B64,
  })).toBeNull();
  expect(parseAnnouncementsEndpoint({
    announcementsUrl: "https://updates.dangovr.dev/dangofbt/announcements/latest.json",
    updaterPublicKey: null,
  })).toBeNull();

  expect(redactUrl("https://alice:topsecret@updates.dangovr.dev/a/b?token=abc123#frag"))
    .toBe("https://<redacted>@updates.dangovr.dev/a/b");

  expect(() => validateAnnouncementsUrl("http://example.com/latest.json", false)).toThrow();
  expect(() => validateAnnouncementsUrl("http://127.0.0.1:8080/latest.json", false)).toThrow();
  expect(() => validateAnnouncementsUrl("http://127.0.0.1:8080/latest.json", true)).not.toThrow();
  expect(() => validateAnnouncementsUrl("http://[::1]:8080/latest.json", true)).not.toThrow();
  expect(() => validateAnnouncementsUrl("https://user:pass@updates.dangovr.dev/latest.json", false)).toThrow();

  // Redirects: query-only preserves path; HTTPS->HTTP downgrade rejected even to loopback.
  expect(
    resolveRedirectUrl("https://updates.dangovr.dev/dangofbt/announcements/latest.json", "?v=2", false),
  ).toBe("https://updates.dangovr.dev/dangofbt/announcements/latest.json?v=2");
  expect(() =>
    resolveRedirectUrl("https://updates.dangovr.dev/latest.json", "http://127.0.0.1:8080/latest.json", true),
  ).toThrow();
  expect(() =>
    resolveRedirectUrl("https://updates.dangovr.dev/latest.json", "http://localhost/latest.json", true),
  ).toThrow();
});

test("SemVer, RFC 3339 timestamps, channel matching, and locale fallback match Rust parity", () => {
  const b2 = parseSemVer("26.12.0-beta.2");
  const m1 = parseSemVer("26.12.0-main.1");
  const n1 = parseSemVer("26.12.0-nightly.1");
  const n2 = parseSemVer("26.12.0-nightly.2");
  const n10 = parseSemVer("26.12.0-nightly.10");
  const stable = parseSemVer("26.12.0");
  expect(compareSemVer(b2, m1)).toBe(-1);
  expect(compareSemVer(m1, n1)).toBe(-1);
  expect(compareSemVer(n1, n2)).toBe(-1);
  expect(compareSemVer(n2, n10)).toBe(-1);
  expect(compareSemVer(n10, stable)).toBe(-1);

  for (const bad of [
    "",
    "01.0.0",
    "1.0.0-beta.01",
    "1.0.0+",
    "1.0.0-beta.18446744073709551616",
    "1.0.１",
    " 1.2.3",
    "1.2.3\u00a0",
  ]) {
    expect(() => parseSemVer(bad)).toThrow();
  }

  const utc = parseRfc3339UnixNanos("2026-12-21T08:00:00Z");
  const plus8 = parseRfc3339UnixNanos("2026-12-21T16:00:00+08:00");
  const minus5 = parseRfc3339UnixNanos("2026-12-21T03:00:00-05:00");
  expect(utc).not.toBeNull();
  expect(utc).toBe(plus8);
  expect(utc).toBe(minus5);

  const fracEarly = parseRfc3339UnixNanos("2026-12-21T08:00:00.100Z")!;
  const fracLate = parseRfc3339UnixNanos("2026-12-21T08:00:00.900Z")!;
  expect(fracLate > fracEarly).toBe(true);

  for (const badTs of [
    "not-a-timestamp",
    "2026-02-30T00:00:00Z",
    "2026-12-21T12:34:１Z",
    "2026-+1-21T08:00:00Z",
    "2026-12-21T+8:00:00Z",
    "2026-12-21T08:00:00++1:00",
    "-026-12-21T08:00:00Z",
    "2026-12-21T08:00:60Z",
    " 2026-12-21T08:00:00Z",
    "2026-12-21T08:00:00Z\u00a0",
  ]) {
    expect(parseRfc3339UnixNanos(badTs)).toBeNull();
  }

  // Locale fallback chain.
  const map: ReadonlyArray<readonly [string, string]> = [
    ["en", "English"],
    ["ja", "日本語"],
    ["zh-Hans", "简体中文"],
    ["zh-Hant", "繁體中文"],
  ];
  expect(resolveLocalizedEntry(map, "zh-Hans")).toBe("简体中文");
  expect(resolveLocalizedEntry(map, "zh_CN")).toBe("简体中文");
  expect(resolveLocalizedEntry(map, "zh-TW")).toBe("繁體中文");
  expect(resolveLocalizedEntry(map, "ja-JP")).toBe("日本語");
  expect(resolveLocalizedEntry(map, "de-DE")).toBe("English");

  const genericZh: ReadonlyArray<readonly [string, string]> = [
    ["en", "English"],
    ["zh", "通用中文"],
  ];
  expect(resolveLocalizedEntry(genericZh, "zh-Hans")).toBe("通用中文");
  expect(resolveLocalizedEntry(genericZh, "zh-Hant")).toBe("通用中文");
  expect(resolveLocalizedEntry(genericZh, "zh-TW")).toBe("通用中文");

  // Preview channel + version bounds + subsecond sort.
  const raw = JSON.parse(sampleFeedJson()) as {
    schemaVersion: number;
    id: string;
    items: Array<Record<string, unknown>>;
  };
  raw.items[2]!.minVersion = "27.1.0-main.99";
  raw.items[2]!.maxVersion = "27.1.0-main.101";
  const feed = validateAnnouncementsFeed(raw, TEST_APP_ID);
  const visible = (channel: string, version: string) =>
    visibleItemsSorted(feed, channel, parseSemVer(version)).map((i) => i.id);
  expect(visible("nightly", "27.1.0-beta.9")).not.toContain("nightly-only");
  expect(visible("nightly", "27.1.0-main.99")).toContain("nightly-only");
  expect(visible("nightly", "27.1.0-main.100")).toContain("nightly-only");
  expect(visible("beta", "27.1.0-main.100")).not.toContain("nightly-only");
  expect(visible("nightly", "27.1.0-main.101")).toContain("nightly-only");
  expect(visible("nightly", "27.1.0-main.102")).not.toContain("nightly-only");
  expect(visible("nightly", "27.1.0-nightly.1")).not.toContain("nightly-only");

  // Fractional timestamp sorting.
  const fracFeed = validateAnnouncementsFeed({
    schemaVersion: 1,
    id: TEST_APP_ID,
    items: [
      { id: "older-frac", publishedAt: "2026-12-21T08:00:00.100Z", title: { en: "Older" }, body: { en: "B" } },
      { id: "newer-frac", publishedAt: "2026-12-21T08:00:00.900Z", title: { en: "Newer" }, body: { en: "B" } },
    ],
  }, TEST_APP_ID);
  expect(visibleItemsSorted(fracFeed, "stable", null).map((i) => i.id)).toEqual([
    "newer-frac",
    "older-frac",
  ]);
});

test("end-to-end fetch, Ed25519 verify, Storage cache reload, read persistence, and clearReadState", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const sigUrl = `${feedUrl}.sig`;
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);
  const storage = createMemoryStorage();
  let nowMs = 1_766_330_000_000;

  const client = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    now: () => nowMs,
    fetch: createRouteFetch(new Map([
      [feedUrl, () => mockResponse(body, { status: 200, url: feedUrl })],
      [sigUrl, () => mockResponse(sig, { status: 200, url: sigUrl })],
    ])),
  });

  const snap = await client.announcementsRefresh("zh-Hans", "nightly");
  expect(snap.supported).toBe(true);
  expect(snap.fetchedAtMs).toBe(nowMs);
  expect(snap.unreadCount).toBe(3);
  expect(snap.items.map((i) => i.id)).toEqual(["pinned-event", "nightly-only", "old-notice"]);
  expect(snap.items[0]!.title).toBe("冬季活动");
  expect(snap.items[0]!.category).toBe("event");
  expect(snap.items[0]!.pinned).toBe(true);
  expect(storage.data.has(ANNOUNCEMENTS_CACHE_STORAGE_KEY)).toBe(true);

  const afterOne = await client.announcementsMarkRead("pinned-event", "en", "nightly");
  expect(afterOne.unreadCount).toBe(2);
  expect(afterOne.items[0]!.read).toBe(true);
  expect(afterOne.items[0]!.title).toBe("Winter Event");
  expect(storage.data.has(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(true);

  // Brand-new client reloads verified cache & readIds from Storage with zero network calls.
  const reloadedClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    now: () => nowMs,
    fetch: async () => {
      throw new Error("should not hit network");
    },
  });
  const reloaded = await reloadedClient.announcementsSnapshot("zh-Hans", "stable");
  expect(reloaded.items.length).toBe(2);
  expect(reloaded.unreadCount).toBe(1);

  // markAllRead on stable marks only visible items, leaving nightly-only unread.
  const afterStableAll = await reloadedClient.announcementsMarkAllRead("zh-Hans", "stable");
  expect(afterStableAll.unreadCount).toBe(0);

  const switchedToNightly = await reloadedClient.announcementsSnapshot("zh-Hans", "nightly");
  expect(switchedToNightly.unreadCount).toBe(1);
  expect(switchedToNightly.items[1]!.id).toBe("nightly-only");
  expect(switchedToNightly.items[1]!.read).toBe(false);

  // clearReadState removes persisted readIds and restores unread counts.
  const cleared = await reloadedClient.announcementsClearReadState("zh-Hans", "nightly");
  expect(storage.data.has(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(false);
  expect(cleared.unreadCount).toBe(3);
  expect(cleared.items.every((item) => !item.read)).toBe(true);
});

test("HTTP 404, tampered refresh, byte limits, safe redirects, tampered Storage cache, and read-ID safety", async () => {
  const feedUrl = "http://127.0.0.1:8080/dangofbt/announcements/latest.json";
  const sigUrl = `${feedUrl}.sig`;
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);
  const storage = createMemoryStorage();

  // 1. HTTP 404 before any verified feed returns clean empty snapshot.
  let mode: "404" | "ok" | "tampered" | "oversize_feed" | "oversize_sig" | "bad_redirect" | "ok_redirect" = "404";
  const client = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    now: () => 20_000,
    fetch: async (input) => {
      if (mode === "404") return mockResponse("missing", { status: 404, url: input });
      if (mode === "oversize_feed" && input === feedUrl) {
        return mockResponse(new Uint8Array(MAX_ANNOUNCEMENTS_BYTES + 1), { status: 200, url: input });
      }
      if (mode === "oversize_sig" && input === sigUrl) {
        return mockResponse(new Uint8Array(MAX_SIGNATURE_BYTES + 1), { status: 200, url: input });
      }
      if (mode === "bad_redirect" && input === feedUrl) {
        return mockResponse(null, {
          status: 302,
          headers: { location: "http://evil.example.com/latest.json" },
          url: input,
        });
      }
      if (mode === "ok_redirect" && input === feedUrl) {
        return mockResponse(null, {
          status: 302,
          headers: { location: "/redirected/latest.json" },
          url: input,
        });
      }
      if (mode === "ok_redirect" && input === "http://127.0.0.1:8080/redirected/latest.json") {
        return mockResponse(body, { status: 200, url: input });
      }
      if (mode === "tampered" && input === feedUrl) {
        return mockResponse(body.replace("Old Notice", "Injected"), { status: 200, url: input });
      }
      if (input === feedUrl) return mockResponse(body, { status: 200, url: input });
      if (input === sigUrl) return mockResponse(sig, { status: 200, url: input });
      return mockResponse("not found", { status: 404, url: input });
    },
  });

  const emptySnap = await client.announcementsRefresh("en", "nightly");
  expect(emptySnap.items.length).toBe(0);
  expect(emptySnap.unreadCount).toBe(0);

  // Oversize feed / sig and unsafe redirect are rejected.
  mode = "oversize_feed";
  await expectRejects(client.announcementsRefresh("en", "nightly"), "exceeds maximum");
  mode = "oversize_sig";
  await expectRejects(client.announcementsRefresh("en", "nightly"), "exceeds maximum");
  mode = "bad_redirect";
  await expectRejects(client.announcementsRefresh("en", "nightly"), "must use https://");

  // Safe loopback redirect + valid signature succeeds.
  mode = "ok_redirect";
  const okSnap = await client.announcementsRefresh("en", "nightly");
  expect(okSnap.items.length).toBe(3);

  // Tampered refresh fails AND keeps previous verified cache intact.
  mode = "tampered";
  await expectRejects(client.announcementsRefresh("en", "nightly"), "signature verification failed");
  const stillCached = await client.announcementsSnapshot("en", "nightly");
  expect(stillCached.items.length).toBe(3);
  expect(stillCached.items[2]!.title).toBe("Old Notice");

  // Unsigned HTTP 404 after a verified feed MUST fail and preserve verified cache.
  mode = "404";
  await expectRejects(client.announcementsRefresh("en", "nightly"), "HTTP 404");
  const preserved = await client.announcementsSnapshot("en", "nightly");
  expect(preserved.items.length).toBe(3);
  expect(preserved.items[2]!.title).toBe("Old Notice");

  // Tampered Storage cache is discarded cleanly on reload.
  const tamperedStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 12345,
      feedJson: body.replace("Winter Event", "Disk Tampered"),
      signature: sig,
    }),
  });
  const tamperedClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: tamperedStorage,
  });
  const tamperedSnap = await tamperedClient.announcementsSnapshot("en", "nightly");
  expect(tamperedSnap.items.length).toBe(0);
  expect(tamperedSnap.fetchedAtMs).toBe(0);

  // Invalid announcement IDs are rejected.
  await expectRejects(tamperedClient.announcementsMarkRead("../evil", "en", "nightly"), "invalid announcement id");

  // Read IDs cap keeps the newest MAX_READ_IDS entries.
  const ids: string[] = [];
  for (let i = 0; i < 520; i += 1) {
    recordReadId(ids, `item-${i}`);
  }
  expect(ids.length).toBe(MAX_READ_IDS);
  expect(ids[0]).toBe("item-20");
  expect(ids[ids.length - 1]).toBe("item-519");

  // Failed Storage write must NOT mutate in-memory read state.
  const failingStorage = createMemoryStorage();
  failingStorage.failSetItem = true;
  const failClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: failingStorage,
    fetch: createRouteFetch(new Map([
      [feedUrl, () => mockResponse(body, { status: 200, url: feedUrl })],
      [sigUrl, () => mockResponse(sig, { status: 200, url: sigUrl })],
    ])),
  });
  await failClient.announcementsRefresh("en", "nightly");
  await expectRejects(failClient.announcementsMarkRead("pinned-event", "en", "nightly"), "storage write refused");
  const afterFail = await failClient.announcementsSnapshot("en", "nightly");
  expect(afterFail.unreadCount).toBe(3);

  // Corrupt Storage readIds must NOT be overwritten on markRead.
  const corruptStorage = createMemoryStorage({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: "{not-valid-json",
  });
  const corruptClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: corruptStorage,
  });
  expect((await corruptClient.announcementsSnapshot("en", "nightly")).supported).toBe(true);
  await expectRejects(corruptClient.announcementsMarkRead("pinned-event", "en", "nightly"), "");
  expect(corruptStorage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe("{not-valid-json");
});

function createMemoryLegacyStore(initial: {
  stateJson?: string | null;
  cacheJson?: string | null;
}): AnnouncementsLegacyStore & {
  stateJson: string | null;
  cacheJson: string | null;
  failRetire: boolean;
  readCalls: number;
  retireCalls: Array<{ readonly state: boolean; readonly cache: boolean }>;
} {
  const store = {
    stateJson: initial.stateJson ?? null,
    cacheJson: initial.cacheJson ?? null,
    failRetire: false,
    readCalls: 0,
    retireCalls: [] as Array<{ readonly state: boolean; readonly cache: boolean }>,
    async read(): Promise<LegacyAnnouncementsData | null> {
      store.readCalls += 1;
      if (store.stateJson === null && store.cacheJson === null) {
        return null;
      }
      return {
        stateJson: store.stateJson,
        cacheJson: store.cacheJson,
      };
    },
    async retire(targets: { readonly state: boolean; readonly cache: boolean }): Promise<void> {
      store.retireCalls.push(targets);
      if (store.failRetire) {
        throw new Error("legacy retire refused");
      }
      if (targets.state) store.stateJson = null;
      if (targets.cache) store.cacheJson = null;
    },
  };
  return store;
}

test("one-time legacy migration imports valid readIds and verified cache, rejects untrusted cache, defers retirement on write failure, and skips populated Storage", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);

  // 1. Valid legacy readIds (>500 entries capped to newest 500) + valid signed legacy cache.
  const oversizeReadIds: string[] = [];
  for (let i = 0; i < 510; i += 1) {
    oversizeReadIds.push(`legacy-${i}`);
  }
  oversizeReadIds.push("../invalid", "pinned-event", "pinned-event");

  const legacyValid = createMemoryLegacyStore({
    stateJson: JSON.stringify({
      schemaVersion: 1,
      readIds: oversizeReadIds,
    }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body,
      signature: sig,
    }),
  });
  const storage1 = createMemoryStorage();
  const client1 = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: storage1,
    legacyStore: legacyValid,
    fetch: async () => {
      throw new Error("should not hit network");
    },
  });

  const snap1 = await client1.announcementsSnapshot("en", "nightly");
  expect(snap1.supported).toBe(true);
  expect(snap1.fetchedAtMs).toBe(1_766_300_000_000);
  expect(snap1.items.length).toBe(3);
  expect(snap1.items[0]!.id).toBe("pinned-event");
  expect(snap1.items[0]!.read).toBe(true);
  expect(snap1.unreadCount).toBe(2);

  // Verify persisted Storage state respects 500-ID cap and legacy files were retired.
  const persistedRead = JSON.parse(
    storage1.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!,
  ) as { schemaVersion: number; readIds: string[] };
  expect(persistedRead.schemaVersion).toBe(1);
  expect(persistedRead.readIds.length).toBe(MAX_READ_IDS);
  expect(persistedRead.readIds[0]).toBe("legacy-11");
  expect(persistedRead.readIds[persistedRead.readIds.length - 1]).toBe("pinned-event");
  expect(storage1.data.has(ANNOUNCEMENTS_CACHE_STORAGE_KEY)).toBe(true);
  expect(legacyValid.readCalls).toBe(1);
  expect(legacyValid.retireCalls).toEqual([{ state: true, cache: true }]);
  expect(legacyValid.stateJson).toBeNull();
  expect(legacyValid.cacheJson).toBeNull();

  // Subsequent snapshots never re-read legacy store.
  await client1.announcementsSnapshot("zh-Hans", "nightly");
  expect(legacyValid.readCalls).toBe(1);

  // 2. Corrupt / invalid-signature / wrong-key legacy cache is rejected WITHOUT losing valid readIds.
  const legacyBadCache = createMemoryLegacyStore({
    stateJson: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event"],
    }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body.replace("Winter Event", "Tampered Legacy"),
      signature: sig,
    }),
  });
  const storage2 = createMemoryStorage();
  const client2 = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: storage2,
    legacyStore: legacyBadCache,
  });

  const snap2 = await client2.announcementsSnapshot("en", "nightly");
  expect(snap2.items.length).toBe(0);
  expect(snap2.fetchedAtMs).toBe(0);
  expect(storage2.data.has(ANNOUNCEMENTS_CACHE_STORAGE_KEY)).toBe(false);
  expect(JSON.parse(storage2.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!)).toEqual({
    schemaVersion: 1,
    readIds: ["pinned-event"],
  });
  expect(legacyBadCache.retireCalls).toEqual([{ state: true, cache: true }]);

  // Also verify public key rotation rejects legacy cache signed by the old key while keeping readIds.
  const legacyWrongKey = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["old-notice"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body,
      signature: sig,
    }),
  });
  const storageWrongKey = createMemoryStorage();
  const clientWrongKey = createAnnouncementsFeedClient({
    endpoint: { feedUrl, publicKey: OTHER_PUBLIC_KEY_B64 },
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: storageWrongKey,
    legacyStore: legacyWrongKey,
  });
  const snapWrongKey = await clientWrongKey.announcementsSnapshot("en", "nightly");
  expect(snapWrongKey.items.length).toBe(0);
  expect(storageWrongKey.data.has(ANNOUNCEMENTS_CACHE_STORAGE_KEY)).toBe(false);
  expect(JSON.parse(storageWrongKey.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!)).toEqual({
    schemaVersion: 1,
    readIds: ["old-notice"],
  });

  // 3. Storage write failure must NOT retire legacy files; recovery succeeds on retry.
  const legacyDeferred = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["old-notice"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body,
      signature: sig,
    }),
  });
  const failingStorage = createMemoryStorage();
  failingStorage.failSetItem = true;
  const deferClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: failingStorage,
    legacyStore: legacyDeferred,
  });
  const failedSnap = await deferClient.announcementsSnapshot("en", "nightly");
  expect(failedSnap.items.length).toBe(0);
  expect(legacyDeferred.retireCalls).toEqual([]);
  expect(legacyDeferred.stateJson).not.toBeNull();
  expect(legacyDeferred.cacheJson).not.toBeNull();

  // Once Storage recovers, retry migrates and retires both files cleanly.
  failingStorage.failSetItem = false;
  const recoveredSnap = await deferClient.announcementsSnapshot("en", "nightly");
  expect(recoveredSnap.items.length).toBe(3);
  expect(recoveredSnap.unreadCount).toBe(2);
  expect(legacyDeferred.retireCalls).toEqual([{ state: true, cache: true }]);
  expect(legacyDeferred.stateJson).toBeNull();
  expect(legacyDeferred.cacheJson).toBeNull();

  // 4. Storage already populated skips legacy overwrite completely.
  const populatedStorage = createMemoryStorage({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["old-notice"],
    }),
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 9_999,
      feedUrl,
      feedJson: GOLDEN_FEED_JSON,
      signature: GOLDEN_SIGNATURE_B64,
    }),
  });
  const legacyShouldSkip = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["pinned-event"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_111,
      feedJson: body,
      signature: sig,
    }),
  });
  const populatedClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: populatedStorage,
    legacyStore: legacyShouldSkip,
  });
  const populatedSnap = await populatedClient.announcementsSnapshot("en", "nightly");
  expect(populatedSnap.fetchedAtMs).toBe(9_999);
  expect(populatedSnap.items.map((item) => item.id)).toEqual(["golden-1"]);
  expect(JSON.parse(populatedStorage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!)).toEqual({
    schemaVersion: 1,
    readIds: ["old-notice"],
  });
  expect(legacyShouldSkip.readCalls).toBe(0);
  expect(legacyShouldSkip.retireCalls).toEqual([]);
});

test("announcementsClearReadState wipes Storage readIds and retires legacy state even when endpoint is disabled", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);

  const storage = createMemoryStorage({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event", "old-notice"],
    }),
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5_000,
      feedUrl,
      feedJson: body,
      signature: sig,
    }),
  });
  const legacy = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["pinned-event"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 4_000,
      feedJson: body,
      signature: sig,
    }),
  });

  // Disabled build (`endpoint: null`) still wipes persisted readIds and retires legacy state file.
  const disabledClient = createAnnouncementsFeedClient({
    endpoint: null,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    legacyStore: legacy,
  });
  const clearedDisabled = await disabledClient.announcementsClearReadState("en", "nightly");
  expect(clearedDisabled).toEqual({
    supported: false,
    fetchedAtMs: 0,
    unreadCount: 0,
    items: [],
  });
  expect(storage.data.has(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(false);
  expect(legacy.retireCalls).toEqual([{ state: true, cache: false }]);
  expect(legacy.stateJson).toBeNull();

  // Re-enabling announcements later sees empty read IDs (all visible items unread).
  const reenabledClient = createAnnouncementsFeedClient({
    endpoint: { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 },
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    legacyStore: legacy,
  });
  const snap = await reenabledClient.announcementsSnapshot("en", "nightly");
  expect(snap.supported).toBe(true);
  expect(snap.items.length).toBe(3);
  expect(snap.unreadCount).toBe(3);
  expect(snap.items.every((item) => !item.read)).toBe(true);
});

test("transient Storage read failure on one key does not suppress independent legacy migration on recovery", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);

  // 1. READ_IDS_KEY fails transiently on first snapshot while CACHE_KEY is absent;
  //    cache migrates on call 1 and legacy readIds still migrate once Storage recovers on call 2.
  const storageReadFail = createMemoryStorage();
  let failReadIdsOnce = true;
  storageReadFail.failGetItemFor = (key) => {
    if (key === ANNOUNCEMENTS_READ_IDS_STORAGE_KEY && failReadIdsOnce) {
      failReadIdsOnce = false;
      return true;
    }
    return false;
  };
  const legacyReadRecover = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["pinned-event"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body,
      signature: sig,
    }),
  });
  const client1 = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: storageReadFail,
    legacyStore: legacyReadRecover,
  });

  const snapBeforeRecovery = await client1.announcementsSnapshot("en", "nightly");
  expect(snapBeforeRecovery.items.length).toBe(3);
  expect(snapBeforeRecovery.unreadCount).toBe(3);
  expect(legacyReadRecover.cacheJson).toBeNull();
  expect(legacyReadRecover.stateJson).not.toBeNull();
  expect(legacyReadRecover.retireCalls).toEqual([{ state: false, cache: true }]);

  const snapAfterRecovery = await client1.announcementsSnapshot("en", "nightly");
  expect(snapAfterRecovery.items.length).toBe(3);
  expect(snapAfterRecovery.items[0]!.id).toBe("pinned-event");
  expect(snapAfterRecovery.items[0]!.read).toBe(true);
  expect(snapAfterRecovery.unreadCount).toBe(2);
  expect(legacyReadRecover.stateJson).toBeNull();
  expect(legacyReadRecover.retireCalls).toEqual([
    { state: false, cache: true },
    { state: true, cache: false },
  ]);
  expect(JSON.parse(storageReadFail.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!)).toEqual({
    schemaVersion: 1,
    readIds: ["pinned-event"],
  });

  // 2. Symmetric case: CACHE_KEY fails transiently on first snapshot while READ_IDS_KEY is absent;
  //    readIds migrate on call 1 and legacy cache still migrates once Storage recovers on call 2.
  const storageCacheFail = createMemoryStorage();
  let failCacheOnce = true;
  storageCacheFail.failGetItemFor = (key) => {
    if (key === ANNOUNCEMENTS_CACHE_STORAGE_KEY && failCacheOnce) {
      failCacheOnce = false;
      return true;
    }
    return false;
  };
  const legacyCacheRecover = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["old-notice"] }),
    cacheJson: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 1_766_300_000_000,
      feedJson: body,
      signature: sig,
    }),
  });
  const client2 = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: storageCacheFail,
    legacyStore: legacyCacheRecover,
  });

  const snapNoCacheYet = await client2.announcementsSnapshot("en", "nightly");
  expect(snapNoCacheYet.items.length).toBe(0);
  expect(legacyCacheRecover.stateJson).toBeNull();
  expect(legacyCacheRecover.cacheJson).not.toBeNull();
  expect(legacyCacheRecover.retireCalls).toEqual([{ state: true, cache: false }]);

  const snapCacheRecovered = await client2.announcementsSnapshot("en", "nightly");
  expect(snapCacheRecovered.items.length).toBe(3);
  expect(snapCacheRecovered.unreadCount).toBe(2);
  expect(legacyCacheRecover.cacheJson).toBeNull();
  expect(legacyCacheRecover.retireCalls).toEqual([
    { state: true, cache: false },
    { state: false, cache: true },
  ]);
});

test("announcementsClearReadState writes empty sentinel when legacy retire fails and propagates Storage removeItem errors", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);

  // 1. If retiring legacy announcements-state.json fails, persist an explicit empty read-state
  //    sentinel in Storage so reloading never resurrects the undeleted legacy readIds.
  const sentinelStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5_000,
      feedUrl,
      feedJson: body,
      signature: sig,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event"],
    }),
  });
  const stuckLegacy = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["pinned-event", "old-notice"] }),
  });
  stuckLegacy.failRetire = true;

  const client = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: sentinelStorage,
    legacyStore: stuckLegacy,
  });

  const cleared = await client.announcementsClearReadState("en", "nightly");
  expect(cleared.unreadCount).toBe(3);
  expect(stuckLegacy.stateJson).not.toBeNull();
  expect(JSON.parse(sentinelStorage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)!)).toEqual({
    schemaVersion: 1,
    readIds: [],
  });

  // Reloading in a brand-new client must keep readIds empty instead of reimporting stuckLegacy.
  const reloadedClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: sentinelStorage,
    legacyStore: stuckLegacy,
  });
  const reloaded = await reloadedClient.announcementsSnapshot("en", "nightly");
  expect(reloaded.items.length).toBe(3);
  expect(reloaded.unreadCount).toBe(3);
  expect(reloaded.items.every((item) => !item.read)).toBe(true);
  expect(stuckLegacy.readCalls).toBe(0);

  // 2. Failing Storage.removeItem rejects and leaves in-memory read state intact.
  const removeFailStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5_000,
      feedUrl,
      feedJson: body,
      signature: sig,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event"],
    }),
  });
  removeFailStorage.failRemoveItem = true;

  const failClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: removeFailStorage,
  });
  const beforeFail = await failClient.announcementsSnapshot("en", "nightly");
  expect(beforeFail.unreadCount).toBe(2);

  await expectRejects(
    failClient.announcementsClearReadState("en", "nightly"),
    "storage remove refused",
  );
  const afterFail = await failClient.announcementsSnapshot("en", "nightly");
  expect(afterFail.unreadCount).toBe(2);
  expect(afterFail.items[0]!.read).toBe(true);
});

test("reloadFromStorage invalidates cached readIds, replaces in-memory read state, and keeps verified feed when cache key is absent", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const body = sampleFeedJson();
  const sig = await signTestFeed(body);
  const storage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 10_000,
      feedUrl,
      feedJson: body,
      signature: sig,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event", "nightly-only"],
    }),
  });

  const client = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
  });

  const initial = await client.announcementsSnapshot("en", "nightly");
  expect(initial.unreadCount).toBe(1);
  expect(initial.items.map((item) => [item.id, item.read])).toEqual([
    ["pinned-event", true],
    ["nightly-only", true],
    ["old-notice", false],
  ]);

  // Simulate backup restore overwriting dangofbt.announcements.readIds in Storage.
  storage.data.set(
    ANNOUNCEMENTS_READ_IDS_STORAGE_KEY,
    JSON.stringify({ schemaVersion: 1, readIds: ["old-notice"] }),
  );
  // Plain announcementsSnapshot uses cached in-memory state until reloadFromStorage is called.
  const cachedSnap = await client.announcementsSnapshot("en", "nightly");
  expect(cachedSnap.items.find((item) => item.id === "pinned-event")?.read).toBe(true);

  // reloadFromStorage replaces readIds (does not merge stale IDs) and recomputes unreadCount.
  const reloaded = await client.reloadFromStorage("en", "nightly");
  expect(reloaded.unreadCount).toBe(2);
  expect(reloaded.items.map((item) => [item.id, item.read])).toEqual([
    ["pinned-event", false],
    ["nightly-only", false],
    ["old-notice", true],
  ]);

  // Removing cache & readIds keys from Storage keeps the already-verified in-memory feed
  // while resetting read state to empty.
  storage.data.delete(ANNOUNCEMENTS_CACHE_STORAGE_KEY);
  storage.data.delete(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY);
  const reset = await client.reloadFromStorage("en", "nightly");
  expect(reset.items.length).toBe(3);
  expect(reset.unreadCount).toBe(3);
  expect(reset.items.every((item) => !item.read)).toBe(true);
});

test("reloadFromStorage preserves a newer verified in-memory feed over stale Storage cache and suppresses legacy read-state re-import", async () => {
  const feedUrl = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
  const sigUrl = `${feedUrl}.sig`;
  const endpoint: AnnouncementsEndpoint = { feedUrl, publicKey: TEST_PUBLIC_KEY_B64 };
  const olderBody = sampleFeedJson();
  const olderSig = await signTestFeed(olderBody);
  const newerBody = JSON.stringify({
    schemaVersion: 1,
    id: TEST_APP_ID,
    updatedAt: "2026-12-25T00:00:00Z",
    items: [
      {
        id: "fresh-notice",
        category: "update",
        publishedAt: "2026-12-25T00:00:00Z",
        pinned: false,
        channels: [],
        title: { en: "Fresh Notice" },
        body: { en: "Newer verified feed" },
      },
      {
        id: "old-notice",
        category: "notice",
        publishedAt: "2026-12-01T08:00:00Z",
        pinned: false,
        channels: [],
        title: { en: "Old Notice" },
        body: { en: "Old body" },
      },
    ],
  });
  const newerSig = await signTestFeed(newerBody);

  const storage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 10_000,
      feedUrl,
      feedJson: olderBody,
      signature: olderSig,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["pinned-event"],
    }),
  });

  const client = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage,
    now: () => 25_000,
    fetch: createRouteFetch(new Map([
      [feedUrl, () => mockResponse(newerBody, { status: 200, url: feedUrl })],
      [sigUrl, () => mockResponse(newerSig, { status: 200, url: sigUrl })],
    ])),
  });

  const initial = await client.announcementsSnapshot("en", "nightly");
  expect(initial.fetchedAtMs).toBe(10_000);
  expect(initial.items.map((item) => item.id)).toEqual(["pinned-event", "nightly-only", "old-notice"]);

  // Refresh verifies a newer feed in memory while Storage cache write fails, leaving older cache in Storage.
  storage.failSetItem = true;
  const refreshed = await client.announcementsRefresh("en", "nightly");
  expect(refreshed.fetchedAtMs).toBe(25_000);
  expect(refreshed.items.map((item) => item.id)).toEqual(["fresh-notice", "old-notice"]);
  expect(JSON.parse(storage.data.get(ANNOUNCEMENTS_CACHE_STORAGE_KEY)!).fetchedAtMs).toBe(10_000);

  // Backup restore updates readIds in Storage; reloadFromStorage must update readIds without downgrading the feed.
  storage.failSetItem = false;
  storage.data.set(
    ANNOUNCEMENTS_READ_IDS_STORAGE_KEY,
    JSON.stringify({ schemaVersion: 1, readIds: ["old-notice"] }),
  );
  const reloaded = await client.reloadFromStorage("en", "nightly");
  expect(reloaded.fetchedAtMs).toBe(25_000);
  expect(reloaded.items.map((item) => [item.id, item.read])).toEqual([
    ["fresh-notice", false],
    ["old-notice", true],
  ]);
  expect(reloaded.unreadCount).toBe(1);

  // Reloading on a client whose Storage lacks readIds suppresses legacy read-state file migration.
  const emptyReadStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 10_000,
      feedUrl,
      feedJson: olderBody,
      signature: olderSig,
    }),
  });
  const legacyStore = createMemoryLegacyStore({
    stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["pinned-event", "old-notice"] }),
  });
  const freshClient = createAnnouncementsFeedClient({
    endpoint,
    expectedAppId: TEST_APP_ID,
    appVersion: "26.12.0-nightly.1",
    storage: emptyReadStorage,
    legacyStore,
  });
  const afterRestore = await freshClient.reloadFromStorage("en", "nightly");
  expect(legacyStore.readCalls).toBe(0);
  expect(afterRestore.items.length).toBe(3);
  expect(afterRestore.unreadCount).toBe(3);
  expect(afterRestore.items.every((item) => !item.read)).toBe(true);
});
