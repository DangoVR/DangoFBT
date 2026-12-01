import { Clipboard, cleanup, computed, effect, List, signal, Text, token, View } from "nsh";
import { AlertDialog, Badge, Button, Card, Dialog, Input, Select, Switch } from "../../ui";
import {
  isDefaultAnsiStyle,
  parseAnsiSpans,
  resolveAnsiSpanStyle,
  stripAnsi,
  type AnsiPaletteOptions,
} from "../../lib/ansi";
import { createAction, SettingsError, type SettingsFormProps } from "./SettingsControls";
import type { SerialCommand, SerialLine, SerialState } from "./settingsBackend";

const serialLabels: Record<SerialCommand, string> = {
  reboot: "settings-serial-reboot",
  "factory-reset": "settings-serial-factory_reset",
  calibrate: "settings-serial-calibrate",
  "6-side": "settings-serial-six_side_calibrate",
  pair: "settings-serial-enter_pairing",
  exit: "settings-serial-exit_pairing",
  dfu: "settings-serial-dfu",
  "get-info": "settings-serial-device_info",
  "wifi-scan": "settings-serial-get_wifi_scan",
};

interface ParsedSerialRow {
  readonly id: string;
  readonly raw: string;
  readonly plain: string;
}

/** Strips ANSI sequences from serial lines and joins matching rows for plain-text copy/export. */
export function formatSerialPlainText(
  lines: readonly SerialLine[],
  searchQuery = "",
): string {
  const needle = searchQuery.trim().toLowerCase();
  const out: string[] = [];
  for (const line of lines) {
    const plain = stripAnsi(line.text);
    if (needle.length === 0 || plain.toLowerCase().includes(needle)) {
      out.push(plain);
    }
  }
  return out.join("\n");
}

function AnsiLogLine(props: { text: string; palette: AnsiPaletteOptions }) {
  const spans = computed(() => parseAnsiSpans(props.text));
  const isPlain = computed(() => spans().length === 1 && isDefaultAnsiStyle(spans()[0]!.style));

  return (
    <If
      when={!isPlain()}
      else={
        <Text style={{ userSelect: "text" }} class="font-mono text-(length:--type-xs) leading-5 text-foreground">
          {spans()[0]?.text ?? ""}
        </Text>
      }
    >
      <Text style={{ userSelect: "text" }} class="font-mono text-(length:--type-xs) leading-5 text-foreground">
        <Each of={spans()}>
          {(span) => (
            <Text style={resolveAnsiSpanStyle(span().style, props.palette)}>
              {span().text}
            </Text>
          )}
        </Each>
      </Text>
    </If>
  );
}

/** USB Serial Console settings page with full ANSI SGR rendering, plain-text copy, filter, and Wi-Fi provisioning. */
export function SerialSettings(props: SettingsFormProps) {
  const action = createAction();
  const wifiAction = createAction();
  const t = props.store.t;
  const state = signal<SerialState | null>(null);
  const sessionError = signal<string | null>(null);
  const searchQuery = signal("");
  const commandDraft = signal("");
  const lastSelection = signal("auto");
  const manuallyDisconnected = signal(false);
  const autoScroll = signal(true);
  const pausedSnapshot = signal<readonly SerialLine[] | null>(null);
  const clearedAfterNumericId = signal<number | null>(null);
  const clearedIds = signal<ReadonlySet<string>>(new Set());
  const copiedFeedback = signal(false);
  const wifiDialogOpen = signal(false);
  const wifiSsid = signal("");
  const wifiPassword = signal("");
  let copyFeedbackTimer: ReturnType<typeof setTimeout> | null = null;

  cleanup(() => {
    if (copyFeedbackTimer !== null) {
      clearTimeout(copyFeedbackTimer);
      copyFeedbackTimer = null;
    }
  });

  const palette = computed<AnsiPaletteOptions>(() => {
    const theme = props.store.themeId();
    return {
      defaultFg: token("foreground"),
      defaultBg: token("muted"),
      lightTheme: theme === "light",
    };
  });

  const ports = computed(() => [
    { value: "auto", title: t("settings-serial-auto") },
    ...(state()?.ports.map((port) => ({
      value: `port:${port.id}`,
      title: port.label,
    })) ?? []),
  ]);

  effect(() => {
    const observe = props.settings?.observeSerial;
    state.set(null);
    sessionError.set(null);
    pausedSnapshot.set(null);
    clearedAfterNumericId.set(null);
    clearedIds.set(new Set());
    if (!observe) return;
    let active = true;
    let prevPortId: string | null = null;
    try {
      const stop = observe((next) => {
        if (!active) return;
        const nextPortId = next.openedPort?.id ?? null;
        if (prevPortId !== nextPortId) {
          prevPortId = nextPortId;
          clearedAfterNumericId.set(null);
          clearedIds.set(new Set());
          pausedSnapshot.set(null);
        }
        state.set(next);
      }, 115200);
      cleanup(() => {
        active = false;
        stop();
      });
    } catch (cause) {
      sessionError.set(cause instanceof Error ? cause.message : String(cause));
    }
  });

  const activeRawLines = computed<readonly SerialLine[]>(() => {
    const base = pausedSnapshot() ?? state()?.lines ?? [];
    const minAfter = clearedAfterNumericId();
    const hidden = clearedIds();
    if (minAfter === null && hidden.size === 0) return base;
    return base.filter((line) => {
      if (hidden.has(line.id)) return false;
      const numeric = Number(line.id);
      if (minAfter !== null && Number.isFinite(numeric)) {
        return numeric > minAfter;
      }
      return true;
    });
  });

  const parsedRows = computed<readonly ParsedSerialRow[]>(() =>
    activeRawLines().map((line) => ({
      id: line.id,
      raw: line.text,
      plain: stripAnsi(line.text),
    })),
  );

  const visibleRows = computed<readonly ParsedSerialRow[]>(() => {
    const needle = searchQuery().trim().toLowerCase();
    if (needle.length === 0) return parsedRows();
    return parsedRows().filter((row) => row.plain.toLowerCase().includes(needle));
  });

  const supportsWifiProvisioning = computed(() => {
    const port = state()?.openedPort;
    return Boolean(port?.commands.includes("wifi-scan") && props.settings?.sendSerialWifi);
  });

  function selectPort(value: string | null) {
    const select = props.settings?.selectSerialPort;
    if (!select || !value || !ports().some((option) => option.value === value)) return;
    lastSelection.set(value);
    manuallyDisconnected.set(false);
    clearedAfterNumericId.set(null);
    clearedIds.set(new Set());
    pausedSnapshot.set(null);
    void action.run(() => select(value === "auto" ? null : value.slice("port:".length)));
  }

  function disconnectPort() {
    const disconnect = props.settings?.disconnectSerial;
    if (!disconnect) return;
    manuallyDisconnected.set(true);
    void action.run(() => disconnect());
  }

  function reconnectPort() {
    const target = ports().some((option) => option.value === lastSelection()) ? lastSelection() : "auto";
    selectPort(target);
  }

  function submitCustomCommand() {
    const port = state()?.openedPort;
    const sendRaw = props.settings?.sendSerialRawCommand;
    const cmd = commandDraft().trim();
    if (!port || !sendRaw || cmd.length === 0) return;
    void action.run(async () => {
      await sendRaw(port.id, cmd);
      commandDraft.set("");
    });
  }

  function runCommand(kind: SerialCommand) {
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
        if (state()?.openedPort?.id !== port.id) {
          throw new Error(t("settings-serial-device_disconnected"));
        }
      }
      await send(port.id, kind);
    });
  }

  function clearConsole() {
    const current = state()?.lines ?? [];
    let maxNumeric: number | null = clearedAfterNumericId();
    const nextHidden = new Set(clearedIds());
    for (const line of current) {
      nextHidden.add(line.id);
      const n = Number(line.id);
      if (Number.isFinite(n) && (maxNumeric === null || n > maxNumeric)) {
        maxNumeric = n;
      }
    }
    clearedIds.set(nextHidden);
    clearedAfterNumericId.set(maxNumeric);
    if (pausedSnapshot() !== null) {
      pausedSnapshot.set([]);
    }
  }

  function togglePause() {
    if (pausedSnapshot() !== null) {
      pausedSnapshot.set(null);
    } else {
      pausedSnapshot.set(state()?.lines ?? []);
    }
  }

  async function copyPlainLogs() {
    const text = visibleRows()
      .map((row) => row.plain)
      .join("\n");
    if (text.length === 0) return;
    await Clipboard.writeText(text);
    copiedFeedback.set(true);
    if (copyFeedbackTimer !== null) clearTimeout(copyFeedbackTimer);
    copyFeedbackTimer = setTimeout(() => {
      copiedFeedback.set(false);
      copyFeedbackTimer = null;
    }, 1500);
  }

  function submitWifiCredentials() {
    const port = state()?.openedPort;
    const sendWifi = props.settings?.sendSerialWifi;
    const ssid = wifiSsid().trim();
    if (!port || !sendWifi || ssid.length === 0) return;
    void wifiAction.run(async () => {
      await sendWifi(port.id, ssid, wifiPassword());
      wifiPassword.set("");
      wifiDialogOpen.set(false);
    });
  }

  return (
    <View testID="serial-console-page" class="min-h-0 flex-1 gap-3">
      <Card class="gap-3 p-3">
        <View testID="serial-console-toolbar" class="flex-row flex-wrap items-center gap-2">
          <Select
            size="sm"
            class="w-60 max-w-full"
            accessibilityLabel={t("settings-serial-serial_select")}
            items={ports()}
            value={state()?.selection ? `port:${state()?.selection}` : "auto"}
            disabled={!props.settings?.selectSerialPort || state() === null || action.pending()}
            onChange={({ value }) => selectPort(value)}
          />
          <If when={props.settings?.disconnectSerial}>
            <If
              when={Boolean(state()?.openedPort) || !manuallyDisconnected()}
              else={
                <Button
                  testID="serial-console-connect"
                  size="sm"
                  variant="primary"
                  label={t("settings-serial-connect")}
                  disabled={!props.settings?.selectSerialPort || state() === null || action.pending()}
                  onPress={reconnectPort}
                />
              }
            >
              <Button
                testID="serial-console-disconnect"
                size="sm"
                variant="secondary"
                label={t("settings-serial-disconnect")}
                disabled={state() === null || action.pending()}
                onPress={disconnectPort}
              />
            </If>
          </If>
          {/* Wrap the connection details together; only the port label can give up space. */}
          <View class="min-w-0 max-w-full flex-row items-center gap-2">
            <Badge
              class="min-w-0 max-w-64 shrink"
              textClass="min-w-0 shrink"
              label={
                state()?.openedPort?.label ??
                t(
                  sessionError()
                    ? "settings-serial-connection_failed"
                    : !props.settings?.observeSerial
                      ? "settings-driver-status-badge-unavailable"
                      : state()
                        ? "tracker-status-disconnected"
                        : "settings-serial-opening",
                )
              }
              status={sessionError() ? "error" : state()?.openedPort ? "ok" : "disconnected"}
            />
            <Text class="shrink-0 font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
              {t("settings-serial-baud", { baud: "115200" })}
            </Text>
          </View>

          <View class="min-w-48 flex-1 flex-row flex-wrap items-center justify-end gap-2">
            <Input
              size="sm"
              class="min-w-40 max-w-64 flex-1"
              value={searchQuery()}
              placeholder={t("settings-serial-search")}
              accessibilityLabel={t("settings-serial-search")}
              onChange={({ value }) => searchQuery.set(value)}
            />
            <Switch
              size="sm"
              label={t("official-import-serial-autoscroll")}
              checked={autoScroll()}
              onChange={({ checked }) => autoScroll.set(checked)}
            />
          </View>
        </View>

        <If when={(state()?.openedPort?.commands.length ?? 0) > 0 || supportsWifiProvisioning()}>
          <View class="flex-row flex-wrap items-center gap-2 border-t border-border/50 pt-2.5">
            <Each of={state()?.openedPort?.commands ?? []}>
              {(kind) => (
                <Button
                  size="sm"
                  variant={kind() === "factory-reset" ? "destructive" : "secondary"}
                  label={`${t(serialLabels[kind()])}${kind() === "factory-reset" ? "…" : ""}`}
                  onPress={() => runCommand(kind())}
                  disabled={action.pending() || !props.settings?.sendSerialCommand}
                />
              )}
            </Each>
            <If when={supportsWifiProvisioning()}>
              <Button
                size="sm"
                variant="secondary"
                icon="wifi"
                label={t("official-import-serial-set_wifi")}
                disabled={action.pending()}
                onPress={() => {
                  wifiAction.clearError();
                  wifiDialogOpen.set(true);
                }}
              />
            </If>
          </View>
        </If>
      </Card>

      <View class="min-h-0 flex-1 rounded-(--radius) border border-border bg-muted">
        <If
          when={visibleRows().length > 0}
          else={
            <View class="flex-1 items-center justify-center p-4">
              <Text class="text-center text-(length:--type-sm) text-muted-foreground">
                {t(
                  !props.settings?.observeSerial
                    ? "settings-serial-unavailable"
                    : parsedRows().length > 0 && searchQuery().trim().length > 0
                      ? "settings-logs-matches_empty"
                      : state()?.openedPort
                        ? "settings-serial-waiting_output"
                        : "settings-serial-connect_tracker",
                )}
              </Text>
            </View>
          }
        >
          <List
            each={visibleRows()}
            keyExtractor={(line) => line.id}
            estimatedItemSize={22}
            maintainVisibleContentPosition={
              autoScroll() && pausedSnapshot() === null
                ? { autoscrollToBottomThreshold: 32 }
                : undefined
            }
            class="min-h-0 flex-1"
            contentClass="gap-0.5 p-2.5"
          >
            {(line) => <AnsiLogLine text={line().raw} palette={palette()} />}
          </List>
        </If>

        <If when={props.settings?.sendSerialRawCommand}>
          <View class="flex-row items-center gap-2 border-t border-border px-3 py-2">
            <Input
              testID="serial-console-command-input"
              size="sm"
              class="min-w-0 flex-1 font-mono"
              value={commandDraft()}
              placeholder={t("settings-serial-send_command-placeholder")}
              accessibilityLabel={t("settings-serial-send_command-placeholder")}
              autoCorrect={false}
              autoComplete="off"
              disabled={!state()?.openedPort || action.pending()}
              onChange={({ value }) => commandDraft.set(value)}
              onSubmit={submitCustomCommand}
            />
            <Button
              testID="serial-console-command-send"
              size="sm"
              variant="primary"
              label={t("settings-serial-send_command")}
              disabled={!state()?.openedPort || commandDraft().trim().length === 0 || action.pending()}
              onPress={submitCustomCommand}
            />
          </View>
        </If>

        <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border px-3 py-2">
          <View class="min-w-0 flex-row items-center gap-2">
            <Badge
              label={t(pausedSnapshot() !== null ? "settings-logs-status-paused" : "settings-logs-status-live")}
              status={pausedSnapshot() !== null ? "warning" : state()?.openedPort ? "ok" : "disconnected"}
            />
            <Text class="font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
              {visibleRows().length === parsedRows().length
                ? t("settings-logs-lines", { total: parsedRows().length })
                : t("settings-logs-lines-filtered", {
                    shown: visibleRows().length,
                    total: parsedRows().length,
                  })}
            </Text>
          </View>

          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              size="sm"
              variant="secondary"
              icon={copiedFeedback() ? "check" : undefined}
              label={t(copiedFeedback() ? "official-import-serial-copied" : "official-import-serial-copy")}
              disabled={visibleRows().length === 0}
              onPress={() => {
                void copyPlainLogs();
              }}
            />
            <Button
              size="sm"
              variant="ghost"
              label={t("settings-logs-clear")}
              disabled={parsedRows().length === 0}
              onPress={clearConsole}
            />
            <Button
              size="sm"
              variant="secondary"
              icon={pausedSnapshot() !== null ? "play" : "pause"}
              label={t(pausedSnapshot() !== null ? "settings-logs-resume" : "settings-logs-pause")}
              onPress={togglePause}
            />
          </View>
        </View>
      </View>

      <SettingsError message={sessionError() ?? action.error()} />

      <Dialog
        open={wifiDialogOpen()}
        onClose={() => wifiDialogOpen.set(false)}
        accessibilityLabel={t("official-import-serial-wifi_title")}
      >
        <Text class="text-(length:--type-base) font-semibold text-popover-foreground">
          {t("official-import-serial-wifi_title")}
        </Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {t("official-import-serial-wifi_desc")}
        </Text>
        <View class="gap-2">
          <Input
            value={wifiSsid()}
            placeholder={t("official-import-serial-wifi_ssid")}
            accessibilityLabel={t("official-import-serial-wifi_ssid")}
            onChange={({ value }) => wifiSsid.set(value)}
          />
          <Input
            masked
            value={wifiPassword()}
            placeholder={t("official-import-serial-wifi_password")}
            accessibilityLabel={t("official-import-serial-wifi_password")}
            onChange={({ value }) => wifiPassword.set(value)}
          />
        </View>
        <SettingsError message={wifiAction.error()} />
        <View class="flex-row items-center justify-end gap-2 pt-1">
          <Button
            size="sm"
            variant="ghost"
            label={t("settings-serial-factory_reset-warning-cancel")}
            onPress={() => wifiDialogOpen.set(false)}
          />
          <Button
            size="sm"
            variant="primary"
            busy={wifiAction.pending()}
            disabled={wifiSsid().trim().length === 0}
            label={t("settings-serial-send_command")}
            onPress={submitWifiCredentials}
          />
        </View>
      </Dialog>
    </View>
  );
}

export { SerialSettings as UtilitiesSettings };
