import { cleanup, computed, effect, List, signal, Text, View } from "nsh";
import { AlertDialog, Badge, Button, Card, Input, Select, Tabs } from "../../ui";
import { createAction, createSettingsForm, SettingSwitch, SettingsError, SettingsField, SettingsGroup, type SettingsFormProps } from "./SettingsControls";
import { LOG_LEVELS, type LogEntry, type LogFileItem, type LogLevel, type LogOrigin, type SerialCommand, type SerialState } from "./settingsBackend";

const serialLabels: Record<SerialCommand, string> = {
  reboot: "settings-serial-reboot", "factory-reset": "settings-serial-factory_reset", calibrate: "settings-serial-calibrate",
  "6-side": "settings-serial-six_side_calibrate", pair: "settings-serial-enter_pairing", exit: "settings-serial-exit_pairing",
  dfu: "settings-serial-dfu", "get-info": "settings-serial-device_info", "wifi-scan": "settings-serial-get_wifi_scan",
};

export function SerialSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const state = signal<SerialState | null>(null);
  const sessionError = signal<string | null>(null);
  const ports = computed(() => [{ value: "auto", title: t("settings-serial-auto") }, ...(state()?.ports.map((port) => ({
    value: `port:${port.id}`, title: port.label,
  })) ?? [])]);

  effect(() => {
    const observe = props.settings?.observeSerial;
    state.set(null);
    sessionError.set(null);
    if (!observe) return;
    let active = true;
    try {
      const stop = observe((next) => { if (active) state.set(next); }, 115200);
      cleanup(() => { active = false; stop(); });
    } catch (cause) {
      sessionError.set(cause instanceof Error ? cause.message : String(cause));
    }
  });

  function selectPort(value: string | null) {
    const select = props.settings?.selectSerialPort;
    if (!select || !value || !ports().some((option) => option.value === value)) return;
    void action.run(() => select(value === "auto" ? null : value.slice("port:".length)));
  }

  function command(kind: SerialCommand) {
    const port = state()?.openedPort;
    const send = props.settings?.sendSerialCommand;
    if (!port?.commands.includes(kind) || !send) return;
    void action.run(async () => {
      if (kind === "factory-reset") {
        const choice = await AlertDialog.show({
          title: t("settings-serial-factory_reset-confirm", { tracker: port.label }),
          description: t("settings-serial-factory_reset-loss"),
          actions: [
            { id: "cancel", label: t("settings-serial-factory_reset-warning-cancel"), role: "cancel" },
            { id: "reset", label: t("settings-serial-factory_reset"), role: "destructive" },
          ],
        });
        if (choice.action !== "reset") return;
        if (state()?.openedPort?.id !== port.id) throw new Error(t("settings-serial-device_disconnected"));
      }
      await send(port.id, kind);
    });
  }

  return (
    <View class="min-h-0 flex-1 gap-3">
      <SettingsField label={t("settings-serial-serial_select")}>
        <Select class="w-48" accessibilityLabel={t("settings-serial-serial_select")} items={ports()}
          value={state()?.selection ? `port:${state()?.selection}` : "auto"}
          disabled={!props.settings?.selectSerialPort || state() === null || action.pending()} onChange={({ value }) => selectPort(value)} />
      </SettingsField>
      <View class="flex-row flex-wrap items-center gap-2">
        <Text class="text-sm text-muted-foreground">{t("settings-serial-baud", { baud: "115200" })}</Text>
        <Badge label={state()?.openedPort?.label ?? t(sessionError() ? "settings-serial-connection_failed"
          : !props.settings?.observeSerial ? "settings-driver-status-badge-unavailable"
            : state() ? "tracker-status-disconnected" : "settings-serial-opening")}
          status={sessionError() ? "error" : state()?.openedPort ? "ok" : "disconnected"} />
      </View>
      <If when={(state()?.lines.length ?? 0) > 0} else={(
        <Text class="flex-1 text-sm text-muted-foreground">
          {t(!props.settings?.observeSerial ? "settings-serial-unavailable" : state()?.openedPort
            ? "settings-serial-waiting_output" : "settings-serial-connect_tracker")}
        </Text>
      )}>
        <List each={state()?.lines ?? []} keyExtractor={(line) => line.id} estimatedItemSize={24}
          maintainVisibleContentPosition={{ autoscrollToBottomThreshold: 24 }} class="min-h-0 flex-1 border border-border bg-muted" contentClass="p-2">
          {(line) => <Text style={{ userSelect: "text" }} class="font-mono text-sm text-foreground">{line().text}</Text>}
        </List>
      </If>
      <View class="flex-row flex-wrap items-center gap-2">
        <Each of={state()?.openedPort?.commands ?? []}>
          {(kind) => <Button size="sm" variant="secondary" label={`${t(serialLabels[kind()])}${kind() === "factory-reset" ? "…" : ""}`}
            onPress={() => command(kind())} disabled={action.pending() || !props.settings?.sendSerialCommand} />}
        </Each>
      </View>
      <SettingsError message={sessionError() ?? action.error()} />
    </View>
  );
}

const emptyLogs: readonly LogEntry[] = [];
const emptyLogFiles: readonly LogFileItem[] = [];
const LOG_ORIGINS: readonly LogOrigin[] = ["slimevr_server", "openvr_driver", "bindings_provider"];

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
}

export function LogsSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const activeTab = signal<"live" | "files">("live");
  const minimum = signal<LogLevel | null>(null);
  const sourceFilter = signal<"all" | LogOrigin>("all");
  const searchQuery = signal("");
  const pausedSnapshot = signal<readonly LogEntry[] | null>(null);
  const viewingFile = signal<{ file: LogFileItem; entries: readonly LogEntry[] } | null>(null);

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

  const entries = computed(() => {
    const logs = baseEntries();
    const level = minimum();
    const src = sourceFilter();
    const needle = searchQuery().trim().toLowerCase();
    return logs.filter((entry) => {
      if (level !== null && LOG_LEVELS.indexOf(entry.level) < LOG_LEVELS.indexOf(level)) return false;
      if (src !== "all" && (entry.origin ?? "slimevr_server") !== src) return false;
      if (needle.length > 0) {
        const hay = `${entry.source} ${entry.message}`.toLowerCase();
        if (!hay.includes(needle)) return false;
      }
      return true;
    });
  });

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
              if (value === "live") viewingFile.set(null);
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
              if (command) void action.run(() => command(level));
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
            class="w-40"
            items={sources()}
            value={sourceFilter()}
            accessibilityLabel={t("settings-logs-sources")}
            onChange={({ value }) => {
              sourceFilter.set((LOG_ORIGINS.find((o) => o === value) ?? "all"));
            }}
          />
          <Select
            size="sm"
            class="w-36"
            items={levels()}
            value={minimum() ?? "all"}
            accessibilityLabel={t("settings-logs-level")}
            onChange={({ value }) => minimum.set(LOG_LEVELS.find((level) => level === value) ?? null)}
          />
          <Input
            size="sm"
            class="min-w-44 flex-1"
            value={searchQuery()}
            placeholder={t("settings-logs-search")}
            accessibilityLabel={t("settings-logs-search")}
            onChange={({ value }) => searchQuery.set(value)}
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
                  const clear = props.settings?.clearLogs;
                  if (clear) void action.run(async () => { await clear(); });
                }}
              />
            </If>
          </If>
        </View>

        <View class="flex-row items-center justify-between gap-2">
          <Badge
            label={viewingFile()
              ? t("settings-logs-viewing", { name: viewingFile()!.file.name })
              : t(pausedSnapshot() !== null ? "settings-logs-status-paused" : "settings-logs-status-live")}
            status={pausedSnapshot() !== null ? "warning" : "ok"}
          />
          <Text class="text-xs tabular-nums text-muted-foreground">
            {entries().length === baseEntries().length
              ? t("settings-logs-lines", { total: entries().length })
              : t("settings-logs-lines-filtered", { shown: entries().length, total: baseEntries().length })}
          </Text>
        </View>

        <If when={entries().length > 0} else={(
          <Text class="text-sm text-muted-foreground">{t(props.settings?.logs ? "settings-logs-matches_empty" : "settings-logs-unavailable")}</Text>
        )}>
          <List each={entries()} keyExtractor={(entry) => entry.id} estimatedItemSize={58}
            class="min-h-0 flex-1 border border-border" contentClass="px-2"
            maintainVisibleContentPosition={{ autoscrollToBottomThreshold: 58 }}>
            {(entry) => (
              <View class="gap-1 border-b border-border py-2">
                <View class="flex-row flex-wrap items-center gap-2">
                  <Badge label={t(`settings-logs-level-${entry().level}`)} status={entry().level === "error" ? "error" : entry().level === "warn" ? "warning" : undefined} />
                  <Text class="font-mono text-xs text-muted-foreground">{entry().timestamp}</Text>
                  <Text class="text-xs font-medium text-muted-foreground">
                    {entry().origin && entry().origin !== "slimevr_server"
                      ? t(`settings-logs-source-${entry().origin}`)
                      : entry().source}
                  </Text>
                </View>
                <Text style={{ userSelect: "text" }} class="font-mono text-sm text-foreground">{entry().message}</Text>
              </View>
            )}
          </List>
        </If>
      </If>

      <If when={activeTab() === "files" && viewingFile() === null}>
        <If when={files().length > 0} else={(
          <Text class="text-sm text-muted-foreground">{t("settings-logs-files-empty")}</Text>
        )}>
          <View class="gap-2">
            <Each of={files()} key={(file) => file.id}>
              {(file) => (
                <Card class="flex-row flex-wrap items-center justify-between gap-2 py-2.5">
                  <View class="min-w-0 flex-1 gap-0.5">
                    <Text class="truncate font-mono text-sm font-medium text-foreground">{file().name}</Text>
                    <Text class="text-xs text-muted-foreground">
                      {t(`settings-logs-source-${file().source}`)} · {formatFileSize(file().sizeBytes)}
                    </Text>
                  </View>
                  <Button
                    size="sm"
                    variant="secondary"
                    label={t("settings-logs-files-view")}
                    disabled={!props.settings?.readLogFile || action.pending()}
                    onPress={() => openLogFile(file())}
                  />
                </Card>
              )}
            </Each>
          </View>
        </If>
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
              <Text class="font-mono text-xs text-foreground" style={{ userSelect: "text" }}>{json()}</Text>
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
      <SettingsError message={files.error()} />
    </View>
  );
}
