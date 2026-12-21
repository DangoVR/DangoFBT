import { cleanup, mount, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { createAnnouncementsController } from "../../desktop/announcements";
import type { UpdateChannel } from "../../desktop/updates";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../store";
import { Button } from "../../ui";
import { MainLayout } from "../../pages/shell";

function AnnouncementCenterFixture() {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format("en", key, args ?? null),
    formatRich(_locale, key, args) {
      const spans = NativeI18n.formatRich("en", key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  cleanup(() => store.dispose());

  const router = createRouter("/", windowSize().width);
  const channel = signal<UpdateChannel>("nightly");
  const readIds = new Set<string>(["read-v1"]);
  const failRefresh = signal(false);

  const buildSnapshot = () => {
    const items = [
      {
        id: "unread-event",
        category: "event",
        publishedAt: "2026-12-21T16:00:00Z",
        pinned: true,
        read: readIds.has("unread-event"),
        title: "Winter Nightly Preview",
        body: [
          "### Highlights",
          "",
          "Welcome to **DangoFBT** `nightly`.",
          "",
          "> Press Mark as read once you finish reading.",
          "",
          "- Auto-updater enabled",
          "- Signed announcements live",
          "",
          "[Open documentation](https://docs.dangovr.dev)",
        ].join("\n"),
      },
      {
        id: "read-v1",
        category: "notice",
        publishedAt: "2026-12-10T09:30:00Z",
        pinned: false,
        read: readIds.has("read-v1"),
        title: "Previous Release Notice",
        body: "Earlier maintenance has completed.",
      },
    ];
    return {
      supported: true,
      fetchedAtMs: Date.now(),
      unreadCount: items.filter((item) => !item.read).length,
      items,
    };
  };

  const announcements = createAnnouncementsController({
    session: {
      announcementsSnapshot: async () => buildSnapshot(),
      announcementsRefresh: async () => {
        if (failRefresh()) throw new Error("server unreachable");
        return buildSnapshot();
      },
      announcementsMarkRead: async (id) => {
        readIds.add(id);
        return buildSnapshot();
      },
      announcementsMarkAllRead: async () => {
        readIds.add("unread-event");
        readIds.add("read-v1");
        return buildSnapshot();
      },
    },
    locale: () => store.locale(),
    channel,
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });
  cleanup(() => announcements.dispose());
  void announcements.loadCached();

  return (
    <View class="min-h-0 flex-1 bg-background">
      <MainLayout
        store={store}
        router={router}
        announcements={announcements}
        dateFormat={() => "YYYY-MM-DD"}
      >
        <View class="flex-1 items-start gap-2 p-4">
          <Text>Announcement fixture ready</Text>
          <Button
            testID="fixture-toggle-fail"
            size="sm"
            label={failRefresh() ? "Fail: ON" : "Fail: OFF"}
            onPress={() => failRefresh.set(!failRefresh())}
          />
        </View>
      </MainLayout>
    </View>
  );
}

mount(AnnouncementCenterFixture);

