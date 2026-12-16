import { Clipboard, cleanup, computed, effect, List, Scroll, signal, Text, untracked, View, type ListRef, type ScrollEvent } from "nsh";
import { formatLocalTimestamp, type DateFormatPreference } from "../../lib/dateFormat";
import { APP_NAME, APP_VERSION } from "../../brand";
import { trackerKeyId, type TrackerSummary } from "../../store";
import { Badge, Button, Card, CardDescription, CardTitle, Dialog, Input, RichLocalizedText, Select, Tabs, type Status } from "../../ui";
import {
  formatDeveloperFirmwareSummary,
  trackerBoneLabel,
  trackerName,
  trackerPrimaryStatusInfo,
} from "../../lib/trackerDisplay";
import { OfficialConfigImportCard } from "./OfficialConfigImportCard";
import { OPEN_SOURCE_LICENSES, PROJECT_LICENSE_SPDX } from "./licenses";
import { createAction, createSettingsForm, SettingSwitch, SettingsError, SettingsField, SettingsGroup, type ScrollableSettingsFormProps, type SettingsFormProps } from "./SettingsControls";
import {
  LOG_LEVELS,
  type ConnectionEventReason,
  type LogEntry,
  type LogFileItem,
  type LogLevel,
  type LogOrigin,
  type LogSortOrder,
  type LogsViewState,
  type SettingsBackend,
  type TrackerConnectionHealth,
} from "./settingsBackend";

export { SerialSettings } from "./UtilitiesSettings";

const emptyLogs: readonly LogEntry[] = [];
const emptyLogFiles: readonly LogFileItem[] = [];
const LOG_ORIGINS: readonly LogOrigin[] = ["dangofbt_server", "openvr_driver", "bindings_provider"];
const FOLLOW_EDGE_THRESHOLD = 72;

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
}

function pad2(n: number): string {
  return n < 10 ? `0${n}` : String(n);
}

function pad3(n: number): string {
  return n < 10 ? `00${n}` : n < 100 ? `0${n}` : String(n);
}

/**
 * Formats an explicit-timezone UTC/offset timestamp (ISO-8601 `...Z` or `YYYY-MM-DD HH:MM:SS...+0000`)
 * into local time using the configured date format. Timezone-less or unparseable timestamps are returned unchanged.
 */
export function formatLocalLogTimestamp(
  raw: string,
  includeMs = true,
  dateFormat: DateFormatPreference = "YYYY-MM-DD",
  locale = "en",
): string {
  return formatLocalTimestamp(raw, dateFormat, locale, includeMs);
}

export interface AppBuildInfo {
  readonly name: string;
  readonly version: string;
  readonly gitSha: string;
  readonly buildTime: string;
}

export function AboutSettings(props: { store: SettingsFormProps["store"]; settings?: SettingsBackend; buildInfo?: AppBuildInfo }) {
  const t = props.store.t;
  const licensesOpen = signal(false);
  const selectedLicenseId = signal<string>(OPEN_SOURCE_LICENSES[0]!.id);
  const copiedLicense = signal(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;
  cleanup(() => {
    if (copyTimer !== null) clearTimeout(copyTimer);
  });

  const projectLicenses = OPEN_SOURCE_LICENSES.filter((item) => item.category === "project");
  const upstreamLicenses = OPEN_SOURCE_LICENSES.filter((item) => item.category === "upstream");
  const activeLicense = computed(() =>
    OPEN_SOURCE_LICENSES.find((item) => item.id === selectedLicenseId()) ?? OPEN_SOURCE_LICENSES[0]!
  );

  function selectLicense(id: string) {
    selectedLicenseId.set(id);
    copiedLicense.set(false);
  }

  async function copyActiveLicense() {
    await Clipboard.writeText(activeLicense().body);
    copiedLicense.set(true);
    if (copyTimer !== null) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copiedLicense.set(false);
      copyTimer = null;
    }, 1500);
  }

  const info = () => props.buildInfo ?? {
    name: APP_NAME,
    version: APP_VERSION,
    gitSha: "unknown",
    buildTime: "",
  };
  const formattedBuildTime = computed(() => {
    const raw = info().buildTime;
    const fmt = props.settings?.values?.()?.dateFormat ?? "auto";
    return raw ? formatLocalLogTimestamp(raw, false, fmt, props.store.locale()) : "—";
  });

  return (
    <View testID="about-settings-page" class="gap-4 pb-4">
      <Card class="gap-3">
        <View class="gap-0.5">
          <Text class="text-(length:--type-base) font-semibold text-foreground">{info().name}</Text>
          <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{`v${info().version}`}</Text>
        </View>
        <View class="gap-2 border-t border-border pt-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-project")}</Text>
            <Text class="text-(length:--type-sm) font-medium text-foreground">{info().name}</Text>
          </View>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-build_time")}</Text>
            <Text class="font-mono text-(length:--type-sm) text-foreground">{formattedBuildTime()}</Text>
          </View>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-git_sha")}</Text>
            <Text class="font-mono text-(length:--type-sm) text-foreground">{info().gitSha}</Text>
          </View>
        </View>
      </Card>
      <Card class="gap-1.5">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-about-disclaimer-title")}</Text>
        <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-about-disclaimer-body")}</Text>
      </Card>
      <Card testID="about-licenses-card" class="gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-3">
          <View class="min-w-0 flex-1 gap-1">
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-about-licenses-title")}</Text>
              <Badge label={PROJECT_LICENSE_SPDX} />
            </View>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-about-licenses-description")}</Text>
          </View>
          <Button
            testID="about-licenses-open"
            variant="secondary"
            size="sm"
            label={t("settings-about-licenses-show")}
            onPress={() => {
              copiedLicense.set(false);
              licensesOpen.set(true);
            }}
          />
        </View>
      </Card>
      <Dialog
        testID="about-licenses-dialog"
        open={licensesOpen()}
        onOpenChange={({ open }) => {
          licensesOpen.set(open);
          if (!open) copiedLicense.set(false);
        }}
        accessibilityLabel={t("settings-about-licenses-title")}
        class="w-[92%] max-w-2xl gap-3"
      >
        <View class="gap-1">
          <Text class="text-(length:--type-base) font-semibold text-foreground">{t("settings-about-licenses-title")}</Text>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-about-licenses-description")}</Text>
        </View>
        <View class="gap-2 border-t border-border pt-3">
          <Text class="text-(length:--type-xs) font-semibold text-muted-foreground">{t("settings-about-licenses-group-project")}</Text>
          <View class="flex-row flex-wrap gap-1.5">
            {projectLicenses.map((item) => (
              <Button
                testID={`about-license-tab-${item.id}`}
                variant={selectedLicenseId() === item.id ? "primary" : "secondary"}
                size="sm"
                selected={selectedLicenseId() === item.id}
                accessibilityLabel={item.name}
                label={item.shortName}
                onPress={() => selectLicense(item.id)}
              />
            ))}
          </View>
          <Text class="pt-1 text-(length:--type-xs) font-semibold text-muted-foreground">{t("settings-about-licenses-group-upstream")}</Text>
          <View class="min-w-0 max-w-full flex-row flex-wrap gap-1.5">
            {upstreamLicenses.map((item) => (
              <Button
                testID={`about-license-tab-${item.id}`}
                variant={selectedLicenseId() === item.id ? "primary" : "secondary"}
                size="sm"
                selected={selectedLicenseId() === item.id}
                accessibilityLabel={item.name}
                label={item.shortName}
                onPress={() => selectLicense(item.id)}
              />
            ))}
          </View>
        </View>
        <View testID="about-license-detail" class="min-w-0 gap-1.5 rounded-md border border-border/70 bg-muted/30 p-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="min-w-0 flex-1 text-(length:--type-sm) font-semibold text-foreground">{activeLicense().name}</Text>
            <Badge label={activeLicense().spdx} />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{activeLicense().copyright}</Text>
          <Scroll testID="about-license-scroll" class="mt-1 max-h-56 sm:max-h-72 rounded border border-border/60 bg-background/80" contentClass="p-3">
            <View selectable>
              <Text class="font-mono text-(length:--type-xs) leading-relaxed text-foreground">{activeLicense().body}</Text>
            </View>
          </Scroll>
        </View>
        <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
          <Button
            testID="about-license-copy"
            variant="secondary"
            size="sm"
            label={t(copiedLicense() ? "settings-about-licenses-copied" : "settings-about-licenses-copy")}
            onPress={() => { void copyActiveLicense(); }}
          />
          <Button
            testID="about-license-close"
            variant="primary"
            size="sm"
            label={t("settings-about-licenses-close")}
            onPress={() => {
              licensesOpen.set(false);
              copiedLicense.set(false);
            }}
          />
        </View>
      </Dialog>
    </View>
  );
}

export function LogsSettings(props: ScrollableSettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const activeTab = signal<"live" | "files">("live");
  const minimum = signal<LogLevel | null>(null);
  const sourceFilter = signal<"all" | LogOrigin>("all");
  const moduleFilter = signal<string>("all");
  const searchQuery = signal("");
  const pausedSnapshot = signal<readonly LogEntry[] | null>(null);
  const viewingFile = signal<{ file: LogFileItem; entries: readonly LogEntry[] } | null>(null);
  const exportedPath = signal<string | null>(null);
  const localSortOrder = signal<LogSortOrder>(props.settings?.values?.()?.logSortOrder ?? "asc");
  const sortOrder = computed<LogSortOrder>(() => props.settings?.values?.()?.logSortOrder ?? localSortOrder());
  const followLatest = signal(true);
  let listRef: ListRef | undefined;
  let lastLatestId: string | null = null;
  let lastLength = 0;
  let autoScrollLockUntil = 0;
  let deferredFollowTimer: ReturnType<typeof setTimeout> | null = null;

  const files = () => props.settings?.logFiles?.() ?? emptyLogFiles;
  const tabs = computed(() => [
    { value: "live" as const, label: t("settings-logs-tab-live") },
    { value: "files" as const, label: t("settings-logs-tab-files", { count: files().length }) },
  ]);
  const levels = computed(() => [
    { value: "all", title: t("settings-logs-level-all") },
    ...LOG_LEVELS.map((value) => ({ value, title: t(`settings-logs-level-${value}`) })),
  ]);
  const sources = computed(() => [
    { value: "all", title: t("settings-logs-source-all") },
    ...LOG_ORIGINS.map((origin) => ({ value: origin, title: t(`settings-logs-source-${origin}`) })),
  ]);

  const baseEntries = computed(() => {
    if (activeTab() === "files") {
      return viewingFile()?.entries ?? emptyLogs;
    }
    return pausedSnapshot() ?? props.settings?.logs?.() ?? emptyLogs;
  });

  const availableModules = computed(() => {
    const src = sourceFilter();
    const seen = new Set<string>();
    for (const entry of baseEntries()) {
      if (src !== "all" && (entry.origin ?? "dangofbt_server") !== src) continue;
      const mod = entry.source.trim();
      if (mod.length > 0) seen.add(mod);
    }
    return [...seen].sort();
  });

  const moduleItems = computed(() => [
    { value: "all", title: t("settings-logs-module-all") },
    ...availableModules().map((mod) => ({ value: mod, title: mod })),
  ]);

  const activeModule = computed(() => {
    const selected = moduleFilter();
    if (selected === "all") return "all";
    return availableModules().includes(selected) ? selected : "all";
  });

  const filteredEntries = computed(() => {
    const logs = baseEntries();
    const level = minimum();
    const src = sourceFilter();
    const mod = activeModule();
    const needle = searchQuery().trim().toLowerCase();
    return logs.filter((entry) => {
      if (level !== null && LOG_LEVELS.indexOf(entry.level) < LOG_LEVELS.indexOf(level)) return false;
      if (src !== "all" && (entry.origin ?? "dangofbt_server") !== src) return false;
      if (mod !== "all" && entry.source.trim() !== mod) return false;
      if (needle.length > 0) {
        const hay = `${entry.source} ${entry.message}`.toLowerCase();
        if (!hay.includes(needle)) return false;
      }
      return true;
    });
  });

  const entries = computed(() => (sortOrder() === "asc" ? filteredEntries() : [...filteredEntries()].reverse()));

  function scrollToLatest(order: LogSortOrder) {
    autoScrollLockUntil = Date.now() + 100;
    if (order === "asc") {
      listRef?.scrollToEnd({ animated: false });
    } else {
      listRef?.scrollToOffset({ offset: 0, animated: false });
    }
  }

  function handleScroll(e: ScrollEvent) {
    const order = sortOrder();
    const maxY = Math.max(0, e.contentSize.height - e.size.height);
    const atTop = e.offset.y <= 4;
    const atBottom = maxY <= 2 || e.offset.y >= maxY - 6;
    props.onScrollEdge?.({ atTop, atBottom });
    const atLatest = order === "asc"
      ? Math.max(0, maxY - e.offset.y) <= FOLLOW_EDGE_THRESHOLD
      : e.offset.y <= FOLLOW_EDGE_THRESHOLD;
    if (atLatest) {
      followLatest.set(true);
    } else if (Date.now() >= autoScrollLockUntil) {
      followLatest.set(false);
    }
  }

  let filesScrollY = 0;
  let filesViewportHeight = 0;
  let filesContentHeight = 0;

  function reportFilesEdges() {
    if (filesViewportHeight <= 0 || filesContentHeight <= 0) {
      props.onScrollEdge?.({ atTop: true, atBottom: true });
      return;
    }
    const maxY = Math.max(0, filesContentHeight - filesViewportHeight);
    props.onScrollEdge?.({ atTop: filesScrollY <= 4, atBottom: maxY <= 2 || filesScrollY >= maxY - 6 });
  }

  effect(() => {
    const tab = activeTab();
    const opened = viewingFile();
    const listCount = entries().length;
    const order = sortOrder();
    if (tab === "files" && opened === null) {
      if (files().length === 0) {
        props.onScrollEdge?.({ atTop: true, atBottom: true });
      } else {
        reportFilesEdges();
      }
      return;
    }
    if (listCount === 0) {
      props.onScrollEdge?.({ atTop: true, atBottom: true });
      return;
    }
    const fitsLikely = listCount <= 6;
    if (order === "asc" && tab === "live") {
      props.onScrollEdge?.({ atTop: fitsLikely, atBottom: true });
    } else {
      props.onScrollEdge?.({ atTop: true, atBottom: fitsLikely });
    }
  });

  effect(() => {
    const state: LogsViewState = activeTab() === "files"
      ? (viewingFile() !== null ? "files-view" : "files-list")
      : (pausedSnapshot() !== null ? "live-paused" : "live");
    const setView = props.settings?.setLogsViewState;
    if (setView) untracked(() => setView(state));
  });

  effect(() => {
    const list = entries();
    const order = sortOrder();
    const isLiveStreaming = activeTab() === "live" && viewingFile() === null && pausedSnapshot() === null;
    const latestId = list.length === 0 ? null : (order === "asc" ? list[list.length - 1]!.id : list[0]!.id);
    const changed = latestId !== lastLatestId || list.length !== lastLength;
    lastLatestId = latestId;
    lastLength = list.length;

    if (isLiveStreaming && changed && list.length > 0 && untracked(() => followLatest())) {
      autoScrollLockUntil = Date.now() + 100;
      scrollToLatest(order);
      if (deferredFollowTimer !== null) clearTimeout(deferredFollowTimer);
      deferredFollowTimer = setTimeout(() => {
        deferredFollowTimer = null;
        if (followLatest() && activeTab() === "live" && viewingFile() === null && pausedSnapshot() === null) {
          scrollToLatest(sortOrder());
        }
      }, 0);
    }
  });

  cleanup(() => {
    if (deferredFollowTimer !== null) {
      clearTimeout(deferredFollowTimer);
      deferredFollowTimer = null;
    }
    props.settings?.setLogsViewState?.("inactive");
  });

  function toggleSortOrder() {
    const next: LogSortOrder = sortOrder() === "asc" ? "desc" : "asc";
    localSortOrder.set(next);
    followLatest.set(true);
    void props.settings?.set?.("logSortOrder", next, null)?.catch(() => {});
  }

  function renderLogRow(entry: () => LogEntry) {
    return (
      <View class="gap-1 border-b border-border py-2">
        <View class="flex-row flex-wrap items-center gap-2">
          <Badge label={t(`settings-logs-level-${entry().level}`)} status={entry().level === "error" ? "error" : entry().level === "warn" ? "warning" : undefined} />
          <Text class="font-mono text-(length:--type-xs) text-muted-foreground">
            {formatLocalLogTimestamp(entry().timestamp, true, props.settings?.values?.()?.dateFormat ?? "auto", props.store.locale())}
          </Text>
          <Text class="text-(length:--type-xs) font-medium text-muted-foreground">
            {entry().origin && entry().origin !== "dangofbt_server"
              ? t(`settings-logs-source-${entry().origin}`)
              : entry().source}
          </Text>
        </View>
        <Text style={{ userSelect: "text" }} class="font-mono text-(length:--type-sm) text-foreground">{entry().message}</Text>
      </View>
    );
  }

  function togglePause() {
    if (pausedSnapshot() !== null) {
      pausedSnapshot.set(null);
    } else {
      pausedSnapshot.set(props.settings?.logs?.() ?? emptyLogs);
    }
  }

  function openLogFile(file: LogFileItem) {
    const read = props.settings?.readLogFile;
    if (!read) return;
    void action.run(async () => {
      const loaded = await read(file.id);
      viewingFile.set({ file, entries: loaded });
    });
  }

  return (
    <View class="min-h-0 flex-1 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <If when={props.settings?.logFiles !== undefined}>
          <Tabs
            size="sm"
            options={tabs()}
            value={activeTab()}
            onChange={({ value }) => {
              activeTab.set(value);
              if (value === "live") {
                viewingFile.set(null);
                followLatest.set(true);
              } else {
                pausedSnapshot.set(null);
              }
            }}
          />
        </If>
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={props.settings?.openLogsDirectory !== undefined}>
            <Button
              size="sm"
              variant="secondary"
              label={t("settings-logs-open_folder")}
              disabled={action.pending()}
              onPress={() => {
                const open = props.settings?.openLogsDirectory;
                if (open) void action.run(open);
              }}
            />
          </If>
          <Button
            size="sm"
            variant="secondary"
            label={`${t("settings-logs-export-title")}…`}
            disabled={!props.settings?.exportLogs}
            busy={action.pending()}
            onPress={() => {
              const command = props.settings?.exportLogs;
              const level = minimum();
              const source = sourceFilter();
              const fileId = viewingFile()?.file.id ?? null;
              if (command) {
                void action.run(async () => {
                  const saved = await command(level, { source, fileId });
                  if (typeof saved === "string" && saved.trim()) exportedPath.set(saved);
                });
              }
            }}
          />
        </View>
      </View>

      <If when={activeTab() === "live" || viewingFile() !== null}>
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={viewingFile()}>
            {(opened) => (
              <Button
                size="sm"
                variant="ghost"
                icon="arrow-left"
                label={t("settings-logs-back")}
                onPress={() => viewingFile.set(null)}
              />
            )}
          </If>
          <Select
            size="sm"
            class="min-w-[46%] flex-1 sm:flex-none sm:w-40"
            items={sources()}
            value={sourceFilter()}
            accessibilityLabel={t("settings-logs-sources")}
            onChange={({ value }) => {
              sourceFilter.set((LOG_ORIGINS.find((o) => o === value) ?? "all"));
              moduleFilter.set("all");
            }}
          />
          <If when={availableModules().length > 0}>
            <Select
              size="sm"
              class="min-w-[46%] flex-1 sm:flex-none sm:w-36"
              items={moduleItems()}
              value={activeModule()}
              accessibilityLabel={t("settings-logs-module")}
              onChange={({ value }) => moduleFilter.set(value ?? "all")}
            />
          </If>
          <Select
            size="sm"
            class="min-w-[46%] flex-1 sm:flex-none sm:w-36"
            items={levels()}
            value={minimum() ?? "all"}
            accessibilityLabel={t("settings-logs-level")}
            onChange={({ value }) => minimum.set(LOG_LEVELS.find((level) => level === value) ?? null)}
          />
          <Input
            size="sm"
            class="min-w-[46%] flex-1 sm:min-w-44"
            value={searchQuery()}
            placeholder={t("settings-logs-search")}
            accessibilityLabel={t("settings-logs-search")}
            onChange={({ value }) => searchQuery.set(value)}
          />
          <Button
            testID="logs-sort-order"
            size="sm"
            variant="secondary"
            icon={sortOrder() === "asc" ? "arrow-down" : "arrow-up"}
            label={t(sortOrder() === "asc" ? "settings-logs-order-oldest_first" : "settings-logs-order-newest_first")}
            onPress={toggleSortOrder}
          />
          <If when={activeTab() === "live"}>
            <Button
              size="sm"
              variant="secondary"
              icon={pausedSnapshot() !== null ? "play" : "pause"}
              label={t(pausedSnapshot() !== null ? "settings-logs-resume" : "settings-logs-pause")}
              onPress={togglePause}
            />
            <If when={props.settings?.clearLogs !== undefined}>
              <Button
                size="sm"
                variant="ghost"
                label={t("settings-logs-clear")}
                disabled={action.pending()}
                onPress={() => {
                  pausedSnapshot.set(null);
                  followLatest.set(true);
                  const clear = props.settings?.clearLogs;
                  if (clear) void action.run(async () => { await clear(); });
                }}
              />
            </If>
          </If>
        </View>

        <View class="flex-row items-center justify-between gap-2">
          <View class="flex-row items-center gap-2">
            <Badge
              label={viewingFile()
                ? t("settings-logs-viewing", { name: viewingFile()!.file.name })
                : t(pausedSnapshot() !== null ? "settings-logs-status-paused" : "settings-logs-status-live")}
              status={pausedSnapshot() !== null ? "warning" : "ok"}
            />
            <If when={activeTab() === "live" && viewingFile() === null && pausedSnapshot() === null && !followLatest() && entries().length > 0}>
              <Button
                testID="logs-jump-latest"
                size="sm"
                variant="ghost"
                icon={sortOrder() === "asc" ? "arrow-down" : "arrow-up"}
                label={t("settings-logs-jump_latest")}
                onPress={() => {
                  followLatest.set(true);
                  scrollToLatest(sortOrder());
                }}
              />
            </If>
          </View>
          <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
            {entries().length === baseEntries().length
              ? t("settings-logs-lines", { total: entries().length })
              : t("settings-logs-lines-filtered", { shown: entries().length, total: baseEntries().length })}
          </Text>
        </View>

        <If when={entries().length > 0} else={(
          <Text class="text-(length:--type-sm) text-muted-foreground">{t(props.settings?.logs ? "settings-logs-matches_empty" : "settings-logs-unavailable")}</Text>
        )}>
          <If when={sortOrder() === "asc"} else={(
            <List
              testID="logs-list"
              ref={(node) => { listRef = node; }}
              each={entries()}
              keyExtractor={(entry) => entry.id}
              estimatedItemSize={58}
              class="min-h-0 flex-1 border border-border"
              contentClass="px-2"
              scrollEventThrottle={50}
              onScroll={handleScroll}
            >
              {(entry) => renderLogRow(entry)}
            </List>
          )}>
            <List
              testID="logs-list"
              ref={(node) => { listRef = node; }}
              each={entries()}
              keyExtractor={(entry) => entry.id}
              estimatedItemSize={58}
              class="min-h-0 flex-1 border border-border"
              contentClass="px-2"
              initialScrollAtEnd={activeTab() === "live"}
              maintainVisibleContentPosition={activeTab() === "live" ? { autoscrollToBottomThreshold: FOLLOW_EDGE_THRESHOLD } : undefined}
              scrollEventThrottle={50}
              onScroll={handleScroll}
            >
              {(entry) => renderLogRow(entry)}
            </List>
          </If>
        </If>
      </If>

      <If when={activeTab() === "files" && viewingFile() === null}>
        <If when={files().length > 0} else={(
          <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-logs-files-empty")}</Text>
        )}>
          <Scroll
            class="min-h-0 flex-1"
            contentClass="gap-2 pb-2"
            onLayout={({ bounds }) => {
              filesViewportHeight = bounds.size.height;
              reportFilesEdges();
            }}
            onScroll={(e) => {
              filesScrollY = e.offset.y;
              filesViewportHeight = e.size.height;
              filesContentHeight = e.contentSize.height;
              reportFilesEdges();
            }}
          >
            <View
              class="gap-2"
              onLayout={({ bounds }) => {
                filesContentHeight = bounds.size.height;
                reportFilesEdges();
              }}
            >
              <Each of={files()} key={(file) => file.id}>
                {(file) => (
                  <Card class="flex-row flex-wrap items-center justify-between gap-2 py-2.5">
                    <View class="min-w-0 flex-1 gap-0.5">
                      <Text class="truncate font-mono text-(length:--type-sm) font-medium text-foreground">{file().name}</Text>
                      <Text class="text-(length:--type-xs) text-muted-foreground">
                        {t(`settings-logs-source-${file().source}`)} · {formatFileSize(file().sizeBytes)}
                      </Text>
                    </View>
                    <View class="flex-row items-center gap-2">
                      <Button
                        size="sm"
                        variant="secondary"
                        label={t("settings-logs-files-view")}
                        disabled={!props.settings?.readLogFile || action.pending()}
                        onPress={() => openLogFile(file())}
                      />
                      <If when={props.settings?.exportLogs !== undefined}>
                        <Button
                          size="sm"
                          variant="ghost"
                          label={t("settings-logs-export-title")}
                          disabled={action.pending()}
                          onPress={() => {
                            const command = props.settings?.exportLogs;
                            const targetId = file().id;
                            if (command) {
                              void action.run(async () => {
                                const saved = await command(null, { fileId: targetId });
                                if (typeof saved === "string" && saved.trim()) exportedPath.set(saved);
                              });
                            }
                          }}
                        />
                      </If>
                    </View>
                  </Card>
                )}
              </Each>
            </View>
          </Scroll>
        </If>
      </If>

      <If when={exportedPath()}>
        {(path) => (
          <Card class="flex-row flex-wrap items-center justify-between gap-2 py-2">
            <View class="min-w-0 flex-1 gap-0.5">
              <Badge label={t("settings-logs-export-title")} status="ok" />
              <Text style={{ userSelect: "text" }} class="truncate font-mono text-(length:--type-xs) text-muted-foreground">{path()}</Text>
            </View>
          </Card>
        )}
      </If>

      <SettingsError message={action.error()} />
    </View>
  );
}

export function AdvancedSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const files = createAction();
  const json = signal<string | null>(null);
  const confirmReset = signal<"gui" | "server" | "all" | null>(null);
  return (
    <View class="gap-5 pb-6">
      <SettingsGroup title={t("settings-utils-advanced-developer_group")}>
        <SettingSwitch
          form={form}
          name="developerMode"
          defaultValue={false}
          label={t("settings-general-interface-dev_mode")}
          description={t("settings-general-interface-dev_mode-description")}
        />
        <SettingSwitch
          form={form}
          name="highContrast"
          defaultValue={false}
          label={t("widget-developer_mode-high_contrast")}
          disabled={!form.value("developerMode")}
        />
        <SettingSwitch
          form={form}
          name="preciseRotation"
          defaultValue={false}
          label={t("widget-developer_mode-precise_rotation")}
          disabled={!form.value("developerMode")}
        />
        <SettingSwitch
          form={form}
          name="rawSlimeRotation"
          defaultValue={false}
          label={t("widget-developer_mode-raw_slime_rotation")}
          disabled={!form.value("developerMode")}
        />
      </SettingsGroup>
      <SettingsError message={form.error()} />
      <SettingsGroup title={t("settings-utils-advanced-folders_group")}>
        <SettingsField
          label={t("settings-utils-advanced-open_data-v1")}
          description={t("settings-utils-advanced-open_data-description-v1")}
        >
          <Button
            variant="secondary"
            size="sm"
            label={t("settings-utils-advanced-open_data-label")}
            disabled={!props.settings?.openConfigDirectory || files.pending()}
            onPress={() => {
              const open = props.settings?.openConfigDirectory;
              if (open) void files.run(open);
            }}
          />
        </SettingsField>
        <If when={props.settings?.openLogsDirectory !== undefined}>
          <SettingsField
            label={t("settings-utils-advanced-open_logs")}
            description={t("settings-utils-advanced-open_logs-description")}
          >
            <Button
              variant="secondary"
              size="sm"
              label={t("settings-utils-advanced-open_logs-label")}
              disabled={files.pending()}
              onPress={() => {
                const open = props.settings?.openLogsDirectory;
                if (open) void files.run(open);
              }}
            />
          </SettingsField>
        </If>
      </SettingsGroup>
      <SettingsGroup title={t("settings-config-title")} description={t("settings-config-description")}>
        <SettingsField
          label={t("settings-config-title")}
          below={json() !== null ? (
            <View class="rounded-lg border border-border bg-muted p-3">
              <Text class="font-mono text-(length:--type-xs) text-foreground" style={{ userSelect: "text" }}>{json()}</Text>
            </View>
          ) : undefined}
        >
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              variant="secondary"
              size="sm"
              label={t(json() === null ? "settings-config-inspect" : "settings-config-refresh")}
              disabled={!props.settings?.readRawConfig || files.pending()}
              onPress={() => {
                const read = props.settings?.readRawConfig;
                if (read) void files.run(async () => json.set(await read()));
              }}
            />
            <If when={json() !== null}>
              <Button variant="ghost" size="sm" label={t("settings-config-hide")} disabled={files.pending()} onPress={() => json.set(null)} />
            </If>
          </View>
        </SettingsField>
      </SettingsGroup>
      <OfficialConfigImportCard store={props.store} />
      <SettingsGroup
        title={t("settings-utils-advanced-danger_zone")}
        description={t("settings-utils-advanced-danger_zone-description")}
      >
        <SettingsField
          label={t("settings-utils-advanced-reset-gui")}
          description={t("settings-utils-advanced-reset-gui-description")}
        >
          <Button
            testID="danger-reset-gui"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-gui-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("gui")}
          />
        </SettingsField>
        <SettingsField
          label={t("settings-utils-advanced-reset-server")}
          description={t("settings-utils-advanced-reset-server-description")}
        >
          <Button
            testID="danger-reset-server"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-server-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("server")}
          />
        </SettingsField>
        <SettingsField
          label={t("settings-utils-advanced-reset-all")}
          description={t("settings-utils-advanced-reset-all-description")}
        >
          <Button
            testID="danger-reset-all"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-all-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("all")}
          />
        </SettingsField>
      </SettingsGroup>
      <Dialog
        open={confirmReset() !== null}
        onOpenChange={({ open }) => {
          if (!open) confirmReset.set(null);
        }}
        accessibilityLabel={t("settings-utils-advanced-reset_warning-reset")}
        class="max-w-md"
      >
        <RichLocalizedText
          class="text-(length:--type-sm) leading-relaxed text-foreground"
          spans={props.store.tRich("settings-utils-advanced-reset_warning", { type: confirmReset() ?? "all" })}
        />
        <View class="flex-row flex-wrap justify-end gap-2 pt-2">
          <Button
            testID="danger-reset-cancel"
            variant="ghost"
            size="sm"
            label={t("settings-utils-advanced-reset_warning-cancel")}
            onPress={() => confirmReset.set(null)}
          />
          <Button
            testID="danger-reset-confirm"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset_warning-reset")}
            disabled={files.pending()}
            onPress={() => {
              const scope = confirmReset();
              const reset = props.settings?.resetSettings;
              confirmReset.set(null);
              if (scope && reset) void files.run(() => reset(scope));
            }}
          />
        </View>
      </Dialog>
      <SettingsError message={files.error()} />
    </View>
  );
}

function formatSessionDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(totalSec / 3600);
  const mins = Math.floor((totalSec % 3600) / 60);
  const secs = totalSec % 60;
  return `${pad2(hours)}:${pad2(mins)}:${pad2(secs)}`;
}

function formatEventClock(unixMs: number): string {
  if (!Number.isFinite(unixMs) || unixMs <= 0) return "--";
  const date = new Date(unixMs);
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())}`;
}

function trackerStatusBadge(tracker: TrackerSummary): { status: Status; labelKey: string } {
  const status = tracker.status;
  const labelKey = trackerPrimaryStatusInfo(tracker).labelKey;
  switch (status.kind) {
    case "Active":
      if (status.status === "Ok") {
        return {
          status: tracker.firmwareState?.calibration?.active ? "info" : "ok",
          labelKey,
        };
      }
      if (status.status === "Sleeping") return { status: "sleeping", labelKey };
      return { status: "timed-out", labelKey };
    case "Disconnected":
      return { status: "disconnected", labelKey };
    case "Occluded":
      return { status: "occluded", labelKey };
    case "Busy":
      return { status: "info", labelKey };
    case "Error":
      return { status: "error", labelKey };
  }
}

function reasonBadgeStatus(reason: ConnectionEventReason): Status {
  switch (reason) {
    case "reconnected":
      return "ok";
    case "frozen":
    case "error":
      return "error";
    case "timed_out":
      return "timed-out";
    case "occluded":
      return "occluded";
    case "disconnected":
      return "disconnected";
  }
}

export function ConnectionDiagnosticsSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const clearAction = createAction();
  const developerMode = () => props.settings?.values?.()?.developerMode === true;
  const health = () => props.settings?.connectionHealth?.() ?? null;
  const trackers = computed(() =>
    props.store
      .trackerKeys()
      .map((key) => props.store.tracker(key))
      .filter((row): row is TrackerSummary => row !== undefined),
  );
  const healthByKey = computed(() => {
    const map = new Map<string, TrackerConnectionHealth>();
    const snap = health();
    if (!snap) return map;
    for (const item of snap.trackerHealth) {
      map.set(trackerKeyId(item.key), item);
    }
    return map;
  });
  const activeCount = computed(() =>
    trackers().filter((row) => row.status.kind === "Active" && (row.status.status === "Ok" || row.status.status === "Sleeping")).length,
  );
  const fallbackCount = computed(() => trackers().filter((row) => row.fallbackActive).length);
  const issueCount = computed(() => {
    const map = healthByKey();
    return trackers().filter((row) => {
      const h = map.get(trackerKeyId(row.key));
      if (h?.isFrozen) return true;
      return !(row.status.kind === "Active" && (row.status.status === "Ok" || row.status.status === "Sleeping"));
    }).length;
  });
  const totalDrops = computed(() => {
    const snap = health();
    if (!snap) return 0;
    return snap.trackerHealth.reduce((acc, item) => acc + item.dropCount, 0);
  });
  const eventsNewestFirst = computed(() => {
    const snap = health();
    return snap ? [...snap.events].reverse() : [];
  });

  return (
    <View testID="connection-diagnostics-page" class="gap-5 pb-6">
      <Text class="max-w-3xl text-(length:--type-sm) leading-relaxed text-muted-foreground">
        {t("settings-diagnostics-description")}
      </Text>

      <SettingsGroup title={t("settings-diagnostics-summary-title")}>
        <View class="flex-row flex-wrap gap-3 p-4">
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-uptime")}</Text>
            <Text testID="diagnostics-uptime" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {formatSessionDuration(health()?.sessionDurationMs ?? 0)}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-active")}</Text>
            <Text testID="diagnostics-active-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {`${activeCount()} / ${trackers().length}`}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-fallback")}</Text>
            <Text testID="diagnostics-fallback-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {String(fallbackCount())}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-drops")}</Text>
            <Text testID="diagnostics-drop-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {`${totalDrops()}${issueCount() > 0 ? ` (${issueCount()})` : ""}`}
            </Text>
          </View>
        </View>
      </SettingsGroup>

      <SettingsGroup title={t("settings-diagnostics-trackers-title")}>
        <If
          when={trackers().length > 0}
          else={(
            <Text class="px-4 py-3 text-(length:--type-sm) text-muted-foreground">
              {t(props.settings?.connectionHealth ? "settings-diagnostics-trackers-empty" : "settings-diagnostics-unavailable")}
            </Text>
          )}
        >
          <View>
            <Each of={trackers()} key={(row) => trackerKeyId(row.key)}>
              {(row, idx) => {
                const keyId = () => trackerKeyId(row().key);
                const itemHealth = () => healthByKey().get(keyId());
                const badge = () => trackerStatusBadge(row());
                const devFirmwareLine = () =>
                  developerMode() ? formatDeveloperFirmwareSummary(row().firmwareState, t, row().status) : null;
                const displayName = () => row().assignedBone
                  ? trackerBoneLabel(t, row().assignedBone)
                  : trackerName(row());
                const metricsLine = () => {
                  const r = row();
                  return [
                    t("settings-diagnostics-metric-rssi", { value: r.rssiDbm != null ? `${r.rssiDbm} dBm` : "--" }),
                    t("settings-diagnostics-metric-ping", { value: r.pingMs != null ? `${r.pingMs} ms` : "--" }),
                    t("settings-diagnostics-metric-tps", { value: r.tps }),
                    t("settings-diagnostics-metric-loss", { value: r.packetLossPct != null ? `${(r.packetLossPct * 100).toFixed(1)}%` : "--" }),
                    r.tempC != null ? `${r.tempC.toFixed(1)} °C` : null,
                    r.batteryPct != null ? `${Math.round(r.batteryPct * 100)}%` : null,
                    r.driftRateDegPerMin != null
                      ? `${r.driftRateDegPerMin >= 0 ? "+" : ""}${r.driftRateDegPerMin.toFixed(2)} °/min`
                      : null,
                    t("settings-diagnostics-tracker-drops", { count: itemHealth()?.dropCount ?? 0 }),
                  ].filter(Boolean).join(" · ");
                };
                return (
                  <View testID={`diagnostics-tracker-${keyId()}`} class={`gap-1.5 px-4 py-3 ${idx() > 0 ? "border-t border-border" : ""}`}>
                    <View class="flex-row flex-wrap items-center justify-between gap-2">
                      <View class="min-w-0 flex-1 flex-row items-center gap-2">
                        <Text class="truncate text-(length:--type-sm) font-semibold text-foreground">{displayName()}</Text>
                        <If when={row().assignedBone}>
                          <Text class="truncate text-(length:--type-xs) text-muted-foreground">{trackerName(row())}</Text>
                        </If>
                      </View>
                      <View class="flex-row flex-wrap items-center gap-1.5">
                        <Badge status={badge().status} label={t(badge().labelKey)} />
                        <If when={itemHealth()?.isFrozen}>
                          <Badge status="error" label={t("settings-diagnostics-frozen")} />
                        </If>
                        <If when={row().fallbackActive}>
                          <Badge status="warning" label={t("tracker-status-fallback")} />
                        </If>
                      </View>
                    </View>
                    <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{metricsLine()}</Text>
                    <If when={devFirmwareLine()}>
                      {(line) => (
                        <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{line()}</Text>
                      )}
                    </If>
                  </View>
                );
              }}
            </Each>
          </View>
        </If>
      </SettingsGroup>

      <Card class="gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="min-w-0 flex-1 gap-0.5">
            <CardTitle class="text-(length:--type-sm) font-semibold">{t("settings-diagnostics-events-title")}</CardTitle>
            <CardDescription>{t("settings-diagnostics-events-count", { count: eventsNewestFirst().length })}</CardDescription>
          </View>
          <Button
            testID="diagnostics-clear-events"
            size="sm"
            variant="secondary"
            label={t("settings-diagnostics-clear_events")}
            disabled={!props.settings?.clearConnectionEvents || eventsNewestFirst().length === 0 || clearAction.pending()}
            onPress={() => {
              const clear = props.settings?.clearConnectionEvents;
              if (clear) void clearAction.run(async () => { await clear(); });
            }}
          />
        </View>
        <If
          when={eventsNewestFirst().length > 0}
          else={(
            <Text class="text-(length:--type-sm) text-muted-foreground">
              {t(props.settings?.connectionHealth ? "settings-diagnostics-events-empty" : "settings-diagnostics-unavailable")}
            </Text>
          )}
        >
          <View class="rounded-lg border border-border">
            <Each of={eventsNewestFirst()} key={(event) => event.seq}>
              {(event, idx) => (
                <View testID={`diagnostics-event-${event().seq}`} class={`flex-row flex-wrap items-center justify-between gap-2 px-3 py-2 ${idx() > 0 ? "border-t border-border" : ""}`}>
                  <View class="min-w-0 flex-1 flex-row items-center gap-3">
                    <Text class="shrink-0 font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {formatEventClock(event().unixMs)}
                    </Text>
                    <Text class="truncate text-(length:--type-sm) text-foreground">{event().trackerName}</Text>
                  </View>
                  <Badge status={reasonBadgeStatus(event().reason)} label={t(`settings-diagnostics-reason-${event().reason}`)} />
                </View>
              )}
            </Each>
          </View>
        </If>
        <SettingsError message={clearAction.error()} />
      </Card>
    </View>
  );
}
