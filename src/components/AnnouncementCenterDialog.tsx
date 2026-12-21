import { computed, Scroll, signal, Text, View, windowSize } from "nsh";
import {
  ANNOUNCEMENTS_REFRESH_INTERVAL_MS,
  type AnnouncementCategory,
  type AnnouncementItem,
  type AnnouncementsController,
} from "../desktop/announcements";
import {
  formatCalendarParts,
  formatLocalTimestamp,
  type DateFormatPreference,
} from "../lib/dateFormat";
import type { EngineStore } from "../store";
import { Badge, Button, Dialog, Icon, IconButton, MarkdownText, Tooltip } from "../ui";

export interface AnnouncementCenterProps {
  announcements: AnnouncementsController;
  store: EngineStore;
  compact?: boolean;
  dateFormat?: () => DateFormatPreference | undefined;
}

export interface AnnouncementCenterModalProps extends AnnouncementCenterProps {
  open: () => boolean;
  onClose: () => void;
}

const CATEGORY_BADGE_CLASSES: Record<AnnouncementCategory, { badge: string; text: string }> = {
  event: { badge: "bg-special/15", text: "text-special" },
  update: { badge: "bg-primary/15", text: "text-primary" },
  maintenance: { badge: "bg-warning/15", text: "text-warning-text" },
  notice: { badge: "bg-muted", text: "text-foreground" },
};

function categoryLabelKey(category: AnnouncementCategory): string {
  return `announcements-category-${category}`;
}

function pad2(n: number): string {
  return n < 10 ? `0${n}` : String(n);
}

/** Formats an ISO/RFC 3339 timestamp to a compact `MM-DD` label for the list pane. */
export function formatAnnouncementShortDate(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  const parsed = new Date(trimmed);
  if (!Number.isNaN(parsed.getTime())) {
    return `${pad2(parsed.getMonth() + 1)}-${pad2(parsed.getDate())}`;
  }
  const dateMatch = /^(\d{4})-(\d{2})-(\d{2})/.exec(trimmed);
  return dateMatch ? `${dateMatch[2]}-${dateMatch[3]}` : trimmed;
}

/** Formats an ISO/RFC 3339 timestamp to local `DATE HH:MM` respecting the user's date preference. */
export function formatAnnouncementTimestamp(
  raw: string,
  preference: DateFormatPreference = "auto",
  locale = "en",
): string {
  const trimmed = raw.trim();
  if (!trimmed) return "";
  const parsed = new Date(trimmed);
  if (!Number.isNaN(parsed.getTime())) {
    const datePart = formatCalendarParts(
      parsed.getFullYear(),
      parsed.getMonth() + 1,
      parsed.getDate(),
      preference,
      locale,
    );
    return `${datePart} ${pad2(parsed.getHours())}:${pad2(parsed.getMinutes())}`;
  }
  return formatLocalTimestamp(trimmed, preference, locale, false);
}

function AnnouncementListRow(props: {
  item: AnnouncementItem;
  selected: () => boolean;
  categoryLabel: string;
  onSelect: () => void;
}) {
  const unread = () => !props.item.read;
  const shortDate = () => formatAnnouncementShortDate(props.item.publishedAt);
  return (
    <Button
      testID={`announcement-row-${props.item.id}`}
      variant="ghost"
      size="sm"
      selected={props.selected()}
      accessibilityLabel={props.item.title}
      class={`min-h-0 h-auto w-full flex-col items-stretch justify-start gap-1 rounded-md border px-2.5 py-2 text-left ${
        props.selected()
          ? "border-primary/40 bg-primary/12 hover:bg-primary/15"
          : "border-transparent bg-transparent hover:bg-secondary/70"
      }`}
      onPress={props.onSelect}
    >
      <View class="w-full flex-row items-center justify-between gap-2">
        <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
          <If when={unread()}>
            <View class="size-2 shrink-0 rounded-full bg-primary" accessible={false} />
          </If>
          <Text
            style={{ numberOfLines: 1, textAlignVertical: "center" }}
            class={`truncate text-(length:--type-xs) leading-tight ${
              unread() ? "font-semibold text-foreground" : "text-muted-foreground"
            }`}
          >
            {props.categoryLabel}
          </Text>
        </View>
        <Text
          style={{ numberOfLines: 1, textAlignVertical: "center" }}
          class="shrink-0 text-(length:--type-xs) leading-tight tabular-nums text-muted-foreground"
        >
          {shortDate()}
        </Text>
      </View>
      <Text
        style={{ numberOfLines: 2 }}
        class={`w-full text-(length:--type-sm) leading-snug ${
          unread() || props.selected() ? "font-semibold text-foreground" : "font-normal text-muted-foreground"
        }`}
      >
        {props.item.title}
      </Text>
    </Button>
  );
}

/** Master-Detail Announcement Center modal with unread/read grouping and safe Markdown reading pane. */
export function AnnouncementCenterModal(props: AnnouncementCenterModalProps) {
  const selectedId = signal<string | null>(null);
  const readExpanded = signal(true);
  const mobileDetailOpen = signal(false);

  const items = computed(() => props.announcements.items());
  const unreadItems = computed(() => items().filter((item) => !item.read));
  const readItems = computed(() => items().filter((item) => item.read));
  const unreadCount = computed(() => props.announcements.unreadCount());

  const selectedItem = computed<AnnouncementItem | null>(() => {
    const list = items();
    if (list.length === 0) return null;
    const currentId = selectedId();
    if (currentId !== null) {
      const found = list.find((item) => item.id === currentId);
      if (found) return found;
    }
    return unreadItems()[0] ?? list[0] ?? null;
  });

  const selectedList = computed<readonly AnnouncementItem[]>(() => {
    const current = selectedItem();
    return current ? [current] : [];
  });

  function handleClose() {
    mobileDetailOpen.set(false);
    props.onClose();
  }

  function selectAnnouncement(id: string) {
    selectedId.set(id);
    if (props.compact) {
      mobileDetailOpen.set(true);
    }
  }

  function handleMarkRead(id: string) {
    selectedId.set(id);
    readExpanded.set(true);
    void props.announcements.markRead(id);
  }

  function renderListPane() {
    return (
      <Scroll
        testID="announcements-list-pane"
        class={props.compact ? "min-h-0 flex-1 bg-background" : "min-h-0 w-64 shrink-0 border-r border-border bg-muted/25"}
        contentClass="gap-3 p-2.5"
      >
        <If when={unreadItems().length > 0}>
          <View class="gap-1">
            <Text
              role="header"
              class="px-1.5 py-0.5 text-(length:--type-xs) font-semibold text-muted-foreground"
            >
              {props.store.t("announcements-unread_section", { count: unreadItems().length })}
            </Text>
            <View class="gap-1">
              <Each of={unreadItems()} key={(item) => item.id}>
                {(item) => (
                  <AnnouncementListRow
                    item={item()}
                    selected={() => selectedItem()?.id === item().id}
                    categoryLabel={props.store.t(categoryLabelKey(item().category))}
                    onSelect={() => selectAnnouncement(item().id)}
                  />
                )}
              </Each>
            </View>
          </View>
        </If>

        <If when={readItems().length > 0}>
          <View class="gap-1">
            <Button
              testID="announcements-toggle-read"
              variant="ghost"
              size="sm"
              expanded={readExpanded()}
              accessibilityLabel={`${props.store.t("announcements-read_section", { count: readItems().length })} — ${props.store.t(readExpanded() ? "announcements-collapse" : "announcements-expand")}`}
              class="min-h-0 h-7 w-full justify-between rounded-md px-1.5 py-0 hover:bg-secondary/60"
              onPress={() => readExpanded.set(!readExpanded())}
            >
              <Text
                style={{ numberOfLines: 1, textAlignVertical: "center" }}
                class="truncate text-(length:--type-xs) font-semibold leading-tight text-muted-foreground"
              >
                {props.store.t("announcements-read_section", { count: readItems().length })}
              </Text>
              <View class="shrink-0 flex-row items-center gap-1">
                <Text
                  style={{ numberOfLines: 1, textAlignVertical: "center" }}
                  class="text-(length:--type-xs) leading-tight text-muted-foreground"
                >
                  {props.store.t(readExpanded() ? "announcements-collapse" : "announcements-expand")}
                </Text>
                <Icon name={readExpanded() ? "chevron-up" : "chevron-down"} size={13} tone="muted-foreground" />
              </View>
            </Button>
            <If when={readExpanded()}>
              <View class="gap-1">
                <Each of={readItems()} key={(item) => item.id}>
                  {(item) => (
                    <AnnouncementListRow
                      item={item()}
                      selected={() => selectedItem()?.id === item().id}
                      categoryLabel={props.store.t(categoryLabelKey(item().category))}
                      onSelect={() => selectAnnouncement(item().id)}
                    />
                  )}
                </Each>
              </View>
            </If>
          </View>
        </If>
      </Scroll>
    );
  }

  function renderDetailPane() {
    return (
      <View testID="announcements-detail-pane" class="min-h-0 min-w-0 flex-1 bg-card">
        <If when={selectedList().length > 0} else={(
          <View class="flex-1 items-center justify-center gap-2 p-6">
            <Icon name="bell" size={24} tone="muted-foreground" />
            <Text class="text-(length:--type-sm) text-muted-foreground">
              {props.store.t("announcements-empty")}
            </Text>
          </View>
        )}>
          {/* Keying the detail Scroll by announcement ID resets scroll position to the top on item switch. */}
          <Each of={selectedList()} key={(item) => item.id}>
            {(item) => {
              const style = () => CATEGORY_BADGE_CLASSES[item().category];
              const formattedTime = () => formatAnnouncementTimestamp(
                item().publishedAt,
                props.dateFormat?.() ?? "auto",
                props.store.locale(),
              );
              return (
                <Scroll class="min-h-0 flex-1" contentClass="gap-4 p-5">
                  <If when={props.compact}>
                    <View class="flex-row items-center">
                      <Button
                        testID="announcements-back"
                        variant="ghost"
                        size="sm"
                        icon="arrow-left"
                        label={props.store.t("announcements-back")}
                        class="min-h-0 h-8 px-2"
                        onPress={() => mobileDetailOpen.set(false)}
                      />
                    </View>
                  </If>
                  <View class="flex-row flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
                    <View class="flex-row flex-wrap items-center gap-2">
                      <Badge
                        label={props.store.t(categoryLabelKey(item().category))}
                        class={style().badge}
                        textClass={style().text}
                      />
                      <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                        {formattedTime()}
                      </Text>
                    </View>
                    <View class="flex-row items-center gap-2">
                      <If when={!item().read} else={(
                        <Badge
                          label={props.store.t("announcements-read_badge")}
                          status="ok"
                        />
                      )}>
                        <Button
                          testID="announcements-mark-read"
                          variant="secondary"
                          size="sm"
                          icon="check"
                          disabled={props.announcements.mutating()}
                          label={props.store.t("announcements-mark_read")}
                          class="min-h-0 h-7 px-2.5 text-(length:--type-xs)"
                          onPress={() => handleMarkRead(item().id)}
                        />
                        <View
                          testID="announcements-new-badge"
                          class="min-h-5 items-center justify-center rounded-full bg-destructive/15 px-2 py-0.5"
                        >
                          <Text
                            style={{ numberOfLines: 1, textAlignVertical: "center" }}
                            class="text-(length:--type-xs) font-semibold leading-tight text-destructive"
                          >
                            {props.store.t("announcements-new_badge")}
                          </Text>
                        </View>
                      </If>
                    </View>
                  </View>

                  <Text
                    role="header"
                    style={{ userSelect: "text" }}
                    class="text-(length:--type-lg) font-semibold leading-snug text-foreground"
                  >
                    {item().title}
                  </Text>

                  <MarkdownText content={item().body} />
                </Scroll>
              );
            }}
          </Each>
        </If>
      </View>
    );
  }

  return (
    <Dialog
      testID="announcements-dialog"
      open={props.open()}
      onClose={handleClose}
      accessibilityLabel={props.store.t("announcements-title")}
      class={`${props.compact ? "w-[95%] max-w-lg" : "w-[92%] max-w-3xl"} gap-0 overflow-hidden p-0`}
    >
      {/* Modal header: keep Close pinned top-right while title + action buttons wrap gracefully on narrow/long locales */}
      <View class="flex-row items-start justify-between gap-2 border-b border-border bg-card px-4 py-3">
        <View class="min-w-0 flex-1 flex-row flex-wrap items-center justify-between gap-2">
          <View class="min-w-0 flex-row items-center gap-2">
            <Icon name="bell" size={16} tone="primary" />
            <Text
              role="header"
              style={{ numberOfLines: 1, textAlignVertical: "center" }}
              class="truncate text-(length:--type-base) font-semibold leading-tight text-foreground"
            >
              {props.store.t("announcements-title")}
            </Text>
            <If when={unreadCount() > 0}>
              <Badge
                label={props.store.t("announcements-unread_badge", { count: unreadCount() })}
                class="bg-primary/15"
                textClass="text-primary font-semibold tabular-nums"
              />
            </If>
          </View>
          <View class="min-w-0 flex-row flex-wrap items-center gap-1.5">
            <If when={unreadCount() > 0}>
              <Button
                testID="announcements-mark-all-read"
                variant="secondary"
                size="sm"
                disabled={props.announcements.mutating()}
                label={props.store.t("announcements-mark_all_read")}
                class="min-h-0 h-8 max-w-full px-2.5 text-(length:--type-xs)"
                onPress={() => { void props.announcements.markAllRead(); }}
              />
            </If>
            <Button
              testID="announcements-refresh"
              variant="secondary"
              size="sm"
              icon="refresh-cw"
              busy={props.announcements.loading()}
              label={props.store.t("announcements-refresh")}
              class="min-h-0 h-8 px-2.5 text-(length:--type-xs)"
              onPress={() => { void props.announcements.refresh(); }}
            />
          </View>
        </View>
        <IconButton
          testID="announcements-close"
          size="sm"
          icon="close"
          class="shrink-0"
          accessibilityLabel={props.store.t("announcements-close")}
          onPress={handleClose}
        />
      </View>

      {/* Non-blocking error strip */}
      <If when={props.announcements.error()}>
        {(errText) => (
          <View
            testID="announcements-error"
            class="flex-row items-center justify-between gap-2 border-b border-destructive/30 bg-destructive/10 px-4 py-2"
          >
            <View class="min-w-0 flex-1 flex-row items-center gap-2">
              <Icon name="alert-circle" size={14} tone="destructive" />
              <Text class="min-w-0 flex-1 text-(length:--type-xs) text-foreground">
                {props.store.t(
                  props.announcements.errorKind() === "action"
                    ? "announcements-action_error"
                    : "announcements-error",
                  { error: errText() },
                )}
              </Text>
            </View>
            <Button
              testID="announcements-error-retry"
              variant="ghost"
              size="sm"
              label={props.store.t("announcements-retry")}
              class="min-h-0 h-7 shrink-0 px-2 text-(length:--type-xs)"
              onPress={() => { void props.announcements.retryError(); }}
            />
          </View>
        )}
      </If>

      {/* Body */}
      <View
        class={props.compact ? "min-h-0" : "min-h-0 flex-row"}
        style={{
          height: Math.min(
            props.compact ? 440 : 460,
            Math.max(260, Math.round(windowSize().height * 0.72)),
          ),
        }}
      >
        <If
          when={items().length > 0}
          else={(
            <View class="flex-1 items-center justify-center gap-3 bg-card p-8">
              <Icon
                name={props.announcements.loading() ? "loader" : "bell"}
                size={28}
                tone="muted-foreground"
                class={props.announcements.loading() ? "motion-safe:animate-spin" : undefined}
              />
              <Text class="text-center text-(length:--type-sm) text-muted-foreground">
                {props.store.t(props.announcements.loading() ? "announcements-loading" : "announcements-empty")}
              </Text>
              <If when={!props.announcements.loading()}>
                <Button
                  variant="secondary"
                  size="sm"
                  icon="refresh-cw"
                  label={props.store.t("announcements-refresh")}
                  onPress={() => { void props.announcements.refresh(); }}
                />
              </If>
            </View>
          )}
        >
          <If
            when={props.compact}
            else={(
              <>
                {renderListPane()}
                {renderDetailPane()}
              </>
            )}
          >
            <If when={mobileDetailOpen()} else={renderListPane()}>
              {renderDetailPane()}
            </If>
          </If>
        </If>
      </View>
    </Dialog>
  );
}

/** TopBar bell button with red numeric unread badge and Announcement Center modal. */
export function AnnouncementCenterButton(props: AnnouncementCenterProps) {
  const open = signal(false);
  const unreadCount = () => props.announcements.unreadCount();
  const badgeText = () => (unreadCount() > 99 ? "99+" : String(unreadCount()));
  const bellLabel = () => (
    unreadCount() > 0
      ? props.store.t("topbar-announcements-unread", { count: unreadCount() })
      : props.store.t("topbar-announcements")
  );

  function openModal() {
    open.set(true);
    if (!props.announcements.loaded()) {
      void props.announcements.loadCached();
    }
    const last = props.announcements.fetchedAtMs();
    if (props.announcements.loading() || last === 0 || Date.now() - last >= ANNOUNCEMENTS_REFRESH_INTERVAL_MS) {
      void props.announcements.refresh({ background: false });
    }
  }

  return (
    <If when={props.announcements.supported()}>
      <View class="relative shrink-0">
        <IconButton
          testID="topbar-announcements"
          size="sm"
          icon="bell"
          hasPopup
          expanded={open()}
          accessibilityLabel={bellLabel()}
          tooltip={<Tooltip label={bellLabel()} />}
          onPress={openModal}
        />
        <If when={unreadCount() > 0}>
          <View
            testID="topbar-announcements-badge"
            accessible={false}
            style={{ pointerEvents: "none" }}
            class="absolute -top-0.5 -right-0.5 h-4 min-w-[16px] items-center justify-center rounded-full bg-destructive px-1"
          >
            <Text
              style={{ numberOfLines: 1, textAlignVertical: "center" }}
              class="text-[10px] font-bold leading-none tabular-nums text-primary-foreground"
            >
              {badgeText()}
            </Text>
          </View>
        </If>
        <AnnouncementCenterModal
          announcements={props.announcements}
          store={props.store}
          compact={props.compact}
          dateFormat={props.dateFormat}
          open={open}
          onClose={() => open.set(false)}
        />
      </View>
    </If>
  );
}
