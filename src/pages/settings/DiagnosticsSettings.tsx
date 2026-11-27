import { cleanup, computed, effect, List, signal, Text, View } from "nsh";
import { AlertDialog, Badge, Button, Select } from "../../ui";
import { createAction, createSettingsForm, SettingSwitch, SettingsError, SettingsField, SettingsGroup, type SettingsFormProps } from "./SettingsControls";
import { LOG_LEVELS, type LogEntry, type LogLevel, type SerialCommand, type SerialState } from "./settingsBackend";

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

export function LogsSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const levels = computed(() => [
    { value: "all", title: t("settings-logs-level-all") },
    ...LOG_LEVELS.map((value) => ({ value, title: t(`settings-logs-level-${value}`) })),
  ]);
  const minimum = signal<LogLevel | null>(null);
  const entries = computed(() => {
    const logs = props.settings?.logs?.() ?? emptyLogs;
    const level = minimum();
    return level === null ? logs : logs.filter((entry) => LOG_LEVELS.indexOf(entry.level) >= LOG_LEVELS.indexOf(level));
  });
  return (
    <View class="min-h-0 flex-1 gap-3">
      <View class="flex-row flex-wrap items-center gap-2">
        <Select class="w-40" items={levels()} value={minimum() ?? "all"} accessibilityLabel={t("settings-logs-level")}
          onChange={({ value }) => minimum.set(LOG_LEVELS.find((level) => level === value) ?? null)} />
        <Button variant="secondary" label={`${t("settings-logs-export-title")}…`} disabled={!props.settings?.exportLogs} busy={action.pending()}
          onPress={() => {
            const command = props.settings?.exportLogs;
            const level = minimum();
            if (command) void action.run(() => command(level));
          }} />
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
                <Text class="font-mono text-sm text-muted-foreground">{entry().timestamp}</Text>
                <Text class="text-sm text-muted-foreground">{entry().source}</Text>
              </View>
              <Text style={{ userSelect: "text" }} class="font-mono text-sm text-foreground">{entry().message}</Text>
            </View>
          )}
        </List>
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
    <View class="gap-4">
      <SettingsGroup title={t("settings-utils-advanced-developer_group")}>
        <SettingSwitch form={form} name="developerMode" label={t("settings-general-interface-dev_mode")} />
        <SettingsError message={form.error()} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-config-title")} description={t("settings-config-description")}>
        <View class="flex-row flex-wrap gap-2">
          <Button variant="secondary" label={`${t("settings-utils-advanced-open_data-label")}…`} disabled={!props.settings?.openConfigDirectory || files.pending()}
            onPress={() => {
              const open = props.settings?.openConfigDirectory;
              if (open) void files.run(open);
            }} />
          <Button variant="secondary" label={t(json() === null ? "settings-config-inspect" : "settings-config-refresh")}
            disabled={!props.settings?.readRawConfig || files.pending()} onPress={() => {
              const read = props.settings?.readRawConfig;
              if (read) void files.run(async () => json.set(await read()));
            }} />
          <If when={json() !== null}>
            <Button variant="ghost" label={t("settings-config-hide")} disabled={files.pending()} onPress={() => json.set(null)} />
          </If>
        </View>
        <If when={json() !== null}>
          <Text class="font-mono text-sm text-foreground" style={{ userSelect: "text" }}>{json()}</Text>
        </If>
        <SettingsError message={files.error()} />
      </SettingsGroup>
    </View>
  );
}
