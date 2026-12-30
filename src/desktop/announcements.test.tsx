import { signal } from "nsh";
import { expect, test } from "nsh/test";
import {
  ANNOUNCEMENTS_REFRESH_INTERVAL_MS,
  ANNOUNCEMENTS_STARTUP_DELAY_MS,
  createAnnouncementsController,
  parseAnnouncementsSnapshot,
  type NativeAnnouncementsSessionAdapter,
} from "./announcements";
import {
  isSafeExternalHref,
  parseInlineMarkdown,
  parseMarkdownBlocks,
} from "../ui/MarkdownText";
import type { UpdateChannel } from "./updates";

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (value: T) => void;
  reject: (reason?: unknown) => void;
}

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

test("parseAnnouncementsSnapshot sanitizes malformed entries and derives unread count", () => {
  const parsed = parseAnnouncementsSnapshot({
    supported: true,
    fetchedAtMs: 1_700_000_000_000,
    items: [
      {
        id: "a1",
        category: "event",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: true,
        read: false,
        title: "Event",
        body: "Body",
      },
      {
        id: "a2",
        category: "unknown-cat",
        publishedAt: "2026-12-20T12:00:00Z",
        read: true,
        title: "Notice",
        body: "Read body",
      },
      {
        id: "",
        title: "Invalid empty id",
      },
    ],
  });

  expect(parsed.supported).toBe(true);
  expect(parsed.fetchedAtMs).toBe(1_700_000_000_000);
  expect(parsed.items.length).toBe(2);
  expect(parsed.items[0]!.category).toBe("event");
  expect(parsed.items[1]!.category).toBe("notice");
  expect(parsed.unreadCount).toBe(1);
});

test("MarkdownText parser handles headings, lists, blockquotes, inline styles, and rejects unsafe link schemes", () => {
  expect(isSafeExternalHref("https://dangovr.dev/docs")).toBe(true);
  expect(isSafeExternalHref("http://dangovr.dev/docs")).toBe(false);
  expect(isSafeExternalHref("javascript:alert(1)")).toBe(false);
  expect(isSafeExternalHref("file:///etc/passwd")).toBe(false);

  const inlines = parseInlineMarkdown(
    "Hello **bold** *italic* `code` [Safe](https://dangovr.dev) [Bad](javascript:alert(1))",
  );
  expect(inlines).toEqual([
    { kind: "text", text: "Hello " },
    { kind: "bold", text: "bold" },
    { kind: "text", text: " " },
    { kind: "italic", text: "italic" },
    { kind: "text", text: " " },
    { kind: "code", text: "code" },
    { kind: "text", text: " " },
    { kind: "link", label: "Safe", href: "https://dangovr.dev" },
    { kind: "text", text: " " },
    { kind: "text", text: "Bad" },
  ]);

  const blocks = parseMarkdownBlocks([
    "# Heading 1",
    "",
    "Paragraph line 1",
    "Paragraph line 2",
    "",
    "> Quoted **tip**",
    "",
    "- First",
    "- Second",
    "",
    "1. Step one",
    "2. Step two",
    "",
    "---",
  ].join("\n"));

  expect(blocks.map((b) => b.kind)).toEqual([
    "heading",
    "paragraph",
    "blockquote",
    "list",
    "list",
    "divider",
  ]);

  // Hard-wrapped Keep-a-Changelog bullet lists (both CJK and English) stay inside a single list item
  // without breaking inline bold, code, or link spans across indented continuation lines.
  const wrappedChangelog = parseMarkdownBlocks([
    "### 新增",
    "",
    "- 基于 Rust 与 Native Shell 的应用，支持 Windows、Linux（压缩包与",
    "  Flatpak），提供服务端 `dangofbt-",
    "  server` 与 [DangoVR",
    "  文档](https://docs.dangovr.dev)",
    "- 按本机范围保存（不随佩戴者配置",
    "  档案切换），启用“",
    "  **自动",
    "  更新**",
    "  ”",
    "- **Fixed version",
    "  2. Reconnect**",
    "",
    "#### Details",
    "1. First wrapped",
    "   English line with `inline",
    "   code` and [Release",
    "   Notes](https://updates.dangovr.dev)",
    "2. Second **ordered",
    "   item**",
    "",
    "Trailing paragraph.",
  ].join("\n"));

  expect(wrappedChangelog).toEqual([
    { kind: "heading", level: 3, inlines: [{ kind: "text", text: "新增" }] },
    {
      kind: "list",
      ordered: false,
      items: [
        [
          { kind: "text", text: "基于 Rust 与 Native Shell 的应用，支持 Windows、Linux（压缩包与 Flatpak），提供服务端 " },
          { kind: "code", text: "dangofbt- server" },
          { kind: "text", text: " 与 " },
          { kind: "link", label: "DangoVR 文档", href: "https://docs.dangovr.dev" },
        ],
        [
          { kind: "text", text: "按本机范围保存（不随佩戴者配置档案切换），启用“" },
          { kind: "bold", text: "自动更新" },
          { kind: "text", text: "”" },
        ],
        [
          { kind: "bold", text: "Fixed version 2. Reconnect" },
        ],
      ],
    },
    { kind: "heading", level: 3, inlines: [{ kind: "text", text: "Details" }] },
    {
      kind: "list",
      ordered: true,
      items: [
        [
          { kind: "text", text: "First wrapped English line with " },
          { kind: "code", text: "inline code" },
          { kind: "text", text: " and " },
          { kind: "link", label: "Release Notes", href: "https://updates.dangovr.dev" },
        ],
        [
          { kind: "text", text: "Second " },
          { kind: "bold", text: "ordered item" },
        ],
      ],
    },
    { kind: "paragraph", inlines: [{ kind: "text", text: "Trailing paragraph." }] },
  ]);
});

test("createAnnouncementsController loads cache, coalesces refresh, re-projects on locale/channel switch, and persists read state", async () => {
  const locale = signal("zh-Hans");
  const channel = signal<UpdateChannel>("nightly");
  let nowMs = 1_700_000_000_000;
  let scheduledFn: (() => void) | null = null;
  let scheduledDelay = -1;

  const readIds = new Set<string>();
  const snapshotCalls: Array<{ locale: string; channel: string }> = [];
  let refreshCount = 0;
  let pendingRefresh: Deferred<unknown> | null = null;
  let failNextRefresh = false;

  const buildPayload = (loc: string, ch: string, fetchedAtMs: number) => {
    const base = [
      {
        id: "welcome",
        category: "event",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: true,
        read: readIds.has("welcome"),
        title: loc === "zh-Hans" ? "欢迎" : "Welcome",
        body: loc === "zh-Hans" ? "正文" : "Body",
      },
      ...(ch === "nightly"
        ? [{
            id: "nightly-note",
            category: "update",
            publishedAt: "2026-12-21T14:00:00Z",
            pinned: false,
            read: readIds.has("nightly-note"),
            title: loc === "zh-Hans" ? "每夜版说明" : "Nightly note",
            body: "Details",
          }]
        : []),
    ];
    return {
      supported: true,
      fetchedAtMs,
      unreadCount: base.filter((i) => !i.read).length,
      items: base,
    };
  };

  let lastFetched = 0;
  const session: NativeAnnouncementsSessionAdapter = {
    announcementsSnapshot: async (loc, ch) => {
      snapshotCalls.push({ locale: loc, channel: ch });
      return buildPayload(loc, ch, lastFetched);
    },
    announcementsRefresh: async (loc, ch) => {
      refreshCount += 1;
      if (failNextRefresh) {
        failNextRefresh = false;
        throw new Error("network offline");
      }
      if (pendingRefresh) return pendingRefresh.promise;
      lastFetched = nowMs;
      return buildPayload(loc, ch, lastFetched);
    },
    announcementsMarkRead: async (id, loc, ch) => {
      readIds.add(id);
      return buildPayload(loc, ch, lastFetched);
    },
    announcementsMarkAllRead: async (loc, ch) => {
      for (const item of buildPayload(loc, ch, lastFetched).items) {
        readIds.add(item.id);
      }
      return buildPayload(loc, ch, lastFetched);
    },
  };

  const controller = createAnnouncementsController({
    session,
    locale,
    channel,
    desktopSupported: true,
    now: () => nowMs,
    scheduleDelayed: (fn, delayMs) => {
      scheduledFn = fn;
      scheduledDelay = delayMs;
      return () => {
        scheduledFn = null;
      };
    },
  });

  controller.maybeStartBackgroundRefresh();
  expect(scheduledDelay).toBe(ANNOUNCEMENTS_STARTUP_DELAY_MS);
  await Promise.resolve();
  expect(controller.loaded()).toBe(true);
  expect(controller.unreadCount()).toBe(2);

  // Trigger startup background refresh; background failures stay silent.
  failNextRefresh = true;
  (scheduledFn as (() => void) | null)?.();
  await Promise.resolve();
  await Promise.resolve();
  expect(refreshCount).toBe(1);
  expect(controller.error()).toBeNull();

  // Manual refresh failure surfaces error while preserving cached items.
  failNextRefresh = true;
  expect(await controller.refresh()).toBe(false);
  expect(controller.error()).toBe("network offline");
  expect(controller.items().length).toBe(2);

  // Coalesced concurrent manual refreshes issue only one native call.
  pendingRefresh = deferred<unknown>();
  const r1 = controller.refresh();
  const r2 = controller.refresh();
  expect(controller.loading()).toBe(true);
  const beforeCount = refreshCount;
  nowMs += ANNOUNCEMENTS_REFRESH_INTERVAL_MS;
  lastFetched = nowMs;
  pendingRefresh.resolve(buildPayload("zh-Hans", "nightly", lastFetched));
  pendingRefresh = null;
  expect(await Promise.all([r1, r2])).toEqual([true, true]);
  expect(refreshCount).toBe(beforeCount);
  expect(controller.error()).toBeNull();
  expect(controller.fetchedAtMs()).toBe(nowMs);

  // Mark one read, then switch locale/channel and verify re-projection.
  expect(await controller.markRead("welcome")).toBe(true);
  expect(controller.unreadCount()).toBe(1);

  locale.set("en");
  await Promise.resolve();
  await Promise.resolve();
  expect(controller.items()[0]!.title).toBe("Welcome");

  channel.set("stable");
  await Promise.resolve();
  await Promise.resolve();
  expect(controller.items().length).toBe(1);
  expect(controller.unreadCount()).toBe(0);

  channel.set("nightly");
  await Promise.resolve();
  await Promise.resolve();
  expect(controller.unreadCount()).toBe(1);
  expect(await controller.markAllRead()).toBe(true);
  expect(controller.unreadCount()).toBe(0);

  expect(snapshotCalls.length).toBeGreaterThanOrEqual(4);
  controller.dispose();
});

test("createAnnouncementsController handles startup context switch, foreground promotion, markRead retry, and O(n) Markdown edge cases", async () => {
  const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
  const locale = signal("zh-Hans");
  const channel = signal<UpdateChannel>("nightly");
  const firstSnapshot = deferred<unknown>();
  const secondSnapshot = deferred<unknown>();
  const bgRefresh = deferred<unknown>();
  let snapshotCall = 0;
  let failMarkRead = true;
  let markReadCalls = 0;
  const readIds = new Set<string>();

  const makeSnap = (loc: string, ch: string) => ({
    supported: true,
    fetchedAtMs: 1000,
    unreadCount: readIds.has("item-1") ? 0 : 1,
    items: [
      {
        id: "item-1",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: readIds.has("item-1"),
        title: `${loc}:${ch}`,
        body: "Body",
      },
    ],
  });

  const controller = createAnnouncementsController({
    session: {
      announcementsSnapshot: async (loc, ch) => {
        snapshotCall += 1;
        if (snapshotCall === 1) return firstSnapshot.promise;
        if (snapshotCall === 2) return secondSnapshot.promise;
        return makeSnap(loc, ch);
      },
      announcementsRefresh: async () => bgRefresh.promise,
      announcementsMarkRead: async (id, loc, ch) => {
        markReadCalls += 1;
        if (failMarkRead) {
          failMarkRead = false;
          throw new Error("disk full");
        }
        readIds.add(id);
        return makeSnap(loc, ch);
      },
      announcementsMarkAllRead: async (loc, ch) => makeSnap(loc, ch),
    },
    locale,
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });

  // 1. Switch locale WHILE initial loadCached() is still pending -> stale response must NOT overwrite!
  controller.maybeStartBackgroundRefresh();
  locale.set("en");
  await flush();
  secondSnapshot.resolve(makeSnap("en", "nightly"));
  await flush();
  expect(controller.items()[0]?.title).toBe("en:nightly");

  firstSnapshot.resolve(makeSnap("zh-Hans", "nightly"));
  await flush();
  expect(controller.items()[0]?.title).toBe("en:nightly");

  // 2. Background refresh promoted to foreground when modal opens -> failure surfaces error!
  const bgPromise = controller.refresh({ background: true });
  const fgPromise = controller.refresh({ background: false });
  bgRefresh.reject(new Error("tls failed"));
  expect(await Promise.all([bgPromise, fgPromise])).toEqual([false, false]);
  expect(controller.error()).toBe("tls failed");
  expect(controller.errorKind()).toBe("refresh");

  // 3. markRead failure sets errorKind='action', and retryError() retries markRead (not refresh)!
  expect(await controller.markRead("item-1")).toBe(false);
  expect(controller.error()).toBe("disk full");
  expect(controller.errorKind()).toBe("action");
  expect(markReadCalls).toBe(1);

  expect(await controller.retryError()).toBe(true);
  expect(markReadCalls).toBe(2);
  expect(controller.error()).toBeNull();
  expect(controller.errorKind()).toBeNull();
  expect(controller.unreadCount()).toBe(0);

  // 4. Adversarial malformed Markdown (nested blank labels, empty links, unclosed links) parses in strict O(n)
  //    without suppressing subsequent valid links on the same line.
  const nestedBlankLabels = "[ ](".repeat(8_000) + ")".repeat(8_000) + " [Ok](https://dangovr.dev)";
  const parsedAdversarial = parseInlineMarkdown(nestedBlankLabels);
  expect(parsedAdversarial).toEqual([
    { kind: "text", text: "[ ](".repeat(8_000) + ")".repeat(8_000) + " " },
    { kind: "link", label: "Ok", href: "https://dangovr.dev" },
  ]);

  const afterEmptyLink = parseInlineMarkdown("[empty]() and [Docs](https://dangovr.dev/wiki/IMU_(sensor))");
  expect(afterEmptyLink).toEqual([
    { kind: "text", text: "[empty]() and " },
    { kind: "link", label: "Docs", href: "https://dangovr.dev/wiki/IMU_(sensor)" },
  ]);

  const afterUnclosedLink = parseInlineMarkdown("[broken](https://example.com and [Docs](https://dangovr.dev)");
  expect(afterUnclosedLink).toEqual([
    { kind: "text", text: "[broken](https://example.com and " },
    { kind: "link", label: "Docs", href: "https://dangovr.dev" },
  ]);

  controller.dispose();
});

test("createAnnouncementsController prevents stale refresh from overwriting concurrent markRead, keeps cache on failed refresh, and clears cross-channel action retries", async () => {
  const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
  const locale = signal("en");
  const channel = signal<UpdateChannel>("stable");

  const initialCacheDef = deferred<unknown>();
  const firstRefreshDef = deferred<unknown>();
  const staleRefreshDef = deferred<unknown>();
  let refreshCalls = 0;
  let markAllCalls = 0;
  let failMarkAll = true;
  const readIds = new Set<string>();

  const makeSnap = (ch: string, fetchedAtMs = 5000) => ({
    supported: true,
    fetchedAtMs,
    unreadCount: readIds.has("item-a") ? 0 : 1,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: readIds.has("item-a"),
        title: `Item (${ch})`,
        body: "Body",
      },
    ],
  });

  const controller = createAnnouncementsController({
    session: {
      announcementsSnapshot: async (_loc, ch) => {
        if (refreshCalls === 0) return initialCacheDef.promise;
        return makeSnap(ch);
      },
      announcementsRefresh: async (_loc, ch) => {
        refreshCalls += 1;
        if (refreshCalls === 1) return firstRefreshDef.promise;
        if (refreshCalls === 2) return staleRefreshDef.promise;
        return makeSnap(ch);
      },
      announcementsMarkRead: async (id, _loc, ch) => {
        readIds.add(id);
        return makeSnap(ch);
      },
      announcementsMarkAllRead: async (_loc, ch) => {
        markAllCalls += 1;
        if (failMarkAll) {
          failMarkAll = false;
          throw new Error("read-only fs");
        }
        readIds.add("item-a");
        return makeSnap(ch);
      },
    },
    locale,
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });

  // 1. M1: Starting refresh while loadCached is in flight must NOT discard valid cache when refresh fails.
  const loadP = controller.loadCached();
  const failRefreshP = controller.refresh({ background: false });
  firstRefreshDef.reject(new Error("offline"));
  expect(await failRefreshP).toBe(false);
  expect(controller.error()).toBe("offline");
  initialCacheDef.resolve(makeSnap("stable", 1000));
  await loadP;
  expect(controller.loaded()).toBe(true);
  expect(controller.items().length).toBe(1);
  expect(controller.unreadCount()).toBe(1);

  // 2. H1: refresh starts -> markRead completes -> stale refresh resolves late -> must NOT revert read=true!
  const staleP = controller.refresh({ background: false });
  expect(await controller.markRead("item-a")).toBe(true);
  expect(controller.unreadCount()).toBe(0);
  staleRefreshDef.resolve({
    supported: true,
    fetchedAtMs: 9000,
    unreadCount: 1,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: false,
        title: "Item (stable)",
        body: "Body",
      },
    ],
  });
  expect(await staleP).toBe(true);
  await flush();
  expect(controller.unreadCount()).toBe(0);
  expect(controller.items()[0]?.read).toBe(true);

  // 3. M2: Failed markAllRead on stable is cleared when switching to nightly, preventing wrong-channel retry.
  readIds.clear();
  await controller.loadCached();
  expect(await controller.markAllRead()).toBe(false);
  expect(controller.errorKind()).toBe("action");
  expect(markAllCalls).toBe(1);

  channel.set("nightly");
  await flush();
  expect(controller.error()).toBeNull();
  expect(controller.errorKind()).toBeNull();

  // Retrying markAllRead on the current channel still works when triggered explicitly.
  failMarkAll = true;
  expect(await controller.markAllRead()).toBe(false);
  expect(controller.errorKind()).toBe("action");
  expect(await controller.retryError()).toBe(true);
  expect(controller.unreadCount()).toBe(0);

  controller.dispose();
});

test("createAnnouncementsController clearReadState resets unread counts through adapter", async () => {
  const locale = signal("en");
  const channel = signal<UpdateChannel>("stable");
  const readIds = new Set<string>(["item-a"]);

  const makeSnap = () => ({
    supported: true,
    fetchedAtMs: 5000,
    unreadCount: readIds.has("item-a") ? 0 : 1,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: readIds.has("item-a"),
        title: "Notice",
        body: "Body",
      },
    ],
  });

  const controller = createAnnouncementsController({
    session: {
      announcementsSnapshot: async () => makeSnap(),
      announcementsRefresh: async () => makeSnap(),
      announcementsMarkRead: async (id) => {
        readIds.add(id);
        return makeSnap();
      },
      announcementsMarkAllRead: async () => {
        readIds.add("item-a");
        return makeSnap();
      },
      announcementsClearReadState: async () => {
        readIds.clear();
        return makeSnap();
      },
    },
    locale,
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });

  await controller.loadCached();
  expect(controller.unreadCount()).toBe(0);

  await controller.clearReadState();
  expect(controller.unreadCount()).toBe(1);
  expect(controller.items()[0]?.read).toBe(false);

  controller.dispose();
});

test("createAnnouncementsController clearReadState propagates Storage failures and supports retryError recovery", async () => {
  const locale = signal("en");
  const channel = signal<UpdateChannel>("stable");
  const readIds = new Set<string>(["item-a"]);
  let failClear = true;

  const makeSnap = () => ({
    supported: true,
    fetchedAtMs: 5000,
    unreadCount: readIds.has("item-a") ? 0 : 1,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: readIds.has("item-a"),
        title: "Notice",
        body: "Body",
      },
    ],
  });

  const controller = createAnnouncementsController({
    session: {
      announcementsSnapshot: async () => makeSnap(),
      announcementsRefresh: async () => makeSnap(),
      announcementsMarkRead: async (id) => {
        readIds.add(id);
        return makeSnap();
      },
      announcementsMarkAllRead: async () => {
        readIds.add("item-a");
        return makeSnap();
      },
      announcementsClearReadState: async () => {
        if (failClear) {
          failClear = false;
          throw new Error("storage remove refused");
        }
        readIds.clear();
        return makeSnap();
      },
    },
    locale,
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });

  await controller.loadCached();
  expect(controller.unreadCount()).toBe(0);

  let caught: unknown = null;
  try {
    await controller.clearReadState();
  } catch (err) {
    caught = err;
  }
  expect(caught instanceof Error).toBe(true);
  expect((caught as Error).message).toBe("storage remove refused");
  expect(controller.error()).toBe("storage remove refused");
  expect(controller.errorKind()).toBe("action");
  expect(controller.unreadCount()).toBe(0);

  expect(await controller.retryError()).toBe(true);
  expect(controller.error()).toBeNull();
  expect(controller.errorKind()).toBeNull();
  expect(controller.unreadCount()).toBe(1);
  expect(controller.items()[0]?.read).toBe(false);

  controller.dispose();
});

test("createAnnouncementsController reloadFromStorage updates reactive signals and prevents stale in-flight refresh from reverting read state", async () => {
  const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
  const locale = signal("en");
  const channel = signal<UpdateChannel>("stable");
  const readIds = new Set<string>(["item-a"]);
  const staleRefresh = deferred<unknown>();
  let reloadCalls = 0;

  const makeSnap = (fetchedAtMs = 5000) => ({
    supported: true,
    fetchedAtMs,
    unreadCount: readIds.has("item-a") ? 0 : 1,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: readIds.has("item-a"),
        title: "Notice",
        body: "Body",
      },
    ],
  });

  const controller = createAnnouncementsController({
    session: {
      announcementsSnapshot: async () => makeSnap(),
      announcementsRefresh: async () => staleRefresh.promise,
      announcementsMarkRead: async (id) => {
        readIds.add(id);
        return makeSnap();
      },
      announcementsMarkAllRead: async () => {
        readIds.add("item-a");
        return makeSnap();
      },
      reloadFromStorage: async () => {
        reloadCalls += 1;
        return makeSnap();
      },
    },
    locale,
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });

  await controller.loadCached();
  expect(controller.unreadCount()).toBe(0);
  expect(controller.items()[0]?.read).toBe(true);

  // Start a slow refresh carrying stale read=true, then restore unread state via reloadFromStorage.
  const refreshPromise = controller.refresh({ background: true });
  readIds.clear();
  await controller.reloadFromStorage();
  expect(reloadCalls).toBe(1);
  expect(controller.unreadCount()).toBe(1);
  expect(controller.items()[0]?.read).toBe(false);

  // When the stale refresh resolves later, mutationGen causes a re-projection instead of reverting.
  staleRefresh.resolve({
    supported: true,
    fetchedAtMs: 9000,
    unreadCount: 0,
    items: [
      {
        id: "item-a",
        category: "notice",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: false,
        read: true,
        title: "Notice",
        body: "Body",
      },
    ],
  });
  expect(await refreshPromise).toBe(true);
  await flush();
  expect(controller.unreadCount()).toBe(1);
  expect(controller.items()[0]?.read).toBe(false);

  controller.dispose();
});

