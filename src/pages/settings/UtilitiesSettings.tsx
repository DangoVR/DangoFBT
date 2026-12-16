import { Clipboard, cleanup, computed, effect, Scroll, signal, Text, token, View, type ScrollRef, type ViewRef } from "nsh";
import { AlertDialog, Badge, Button, Card, Dialog, Input, Popover, Select, Switch } from "../../ui";
import {
  isDefaultAnsiStyle,
  parseAnsiSpans,
  resolveAnsiSpanStyle,
  stripAnsi,
  type AnsiPaletteOptions,
} from "../../lib/ansi";
import {
  formatSerialTimestamp,
  parseSerialLogLine,
  passesSerialLevel,
  serialModuleColor,
  type SerialLogLevel,
} from "../../lib/serialLogParser";
import { createAction, SettingsError, type ScrollableSettingsFormProps } from "./SettingsControls";
import type { SerialCommand, SerialLine, SerialState } from "./settingsBackend";
import { normalizeThemeId, DANGOFBT_THEMES } from "../../themes/presets";

const serialLabels: Record<SerialCommand, string> = {
  reboot: "settings-serial-reboot",
  "factory-reset": "settings-serial-factory_reset",
  "clear-pairing": "settings-serial-clear_pairing",
  calibrate: "settings-serial-calibrate",
  "6-side": "settings-serial-six_side_calibrate",
  pair: "settings-serial-enter_pairing",
  exit: "settings-serial-exit_pairing",
  dfu: "settings-serial-dfu",
  "get-info": "settings-serial-device_info",
  "wifi-scan": "settings-serial-get_wifi_scan",
  meow: "settings-serial-meow",
};

const ALL_MODULES = "*";
const MAX_COMMAND_HISTORY = 50;

type LevelFilterValue = SerialLogLevel | "all";

interface ParsedSerialRow {
  readonly id: string;
  readonly timeText: string;
  readonly level: SerialLogLevel | null;
  readonly module: string | null;
  readonly moduleColor: string | null;
  readonly message: string;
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

function levelMessageColor(level: SerialLogLevel | null): string | undefined {
  switch (level) {
    case "warn":
      return token("warning");
    case "error":
    case "fatal":
      return token("destructive");
    default:
      return undefined;
  }
}

function InlineSerialLogRow(props: {
  row: ParsedSerialRow;
  moduleWidth: number;
  palette: AnsiPaletteOptions;
  isLast: boolean;
}) {
  const isUserCommand = () => props.row.message.startsWith("> ");
  const commandBody = () => props.row.message.slice(2);
  const spans = computed(() => parseAnsiSpans(props.row.message));
  const mutedFg = () => token("muted-foreground");
  const fallbackColor = () => levelMessageColor(props.row.level);
  const paddedModule = () => {
    const raw = props.row.module ?? "-";
    return raw.length > props.moduleWidth
      ? `${raw.slice(0, props.moduleWidth - 1)}…`
      : raw.padEnd(props.moduleWidth, " ");
  };

  return (
    <Text>
      <Text style={{ color: mutedFg() }}>{`${props.row.timeText}  `}</Text>
      <Text style={{ color: isUserCommand() ? token("primary") : (props.row.moduleColor ?? mutedFg()) }}>
        {isUserCommand() ? "❯ " : (props.row.moduleColor ? "● " : "○ ")}
      </Text>
      <Text style={{ color: isUserCommand() ? token("primary") : mutedFg() }}>
        {isUserCommand() ? `${"cmd".padEnd(props.moduleWidth, " ")}  ` : `${paddedModule()}  `}
      </Text>
      <If when={isUserCommand()} else={(
        <Each of={spans()}>
          {(span) => {
            const style = () => {
              const resolved = resolveAnsiSpanStyle(span().style, props.palette);
              if (!resolved.color && fallbackColor()) {
                return { ...resolved, color: fallbackColor() };
              }
              return resolved;
            };
            return <Text style={style()}>{span().text}</Text>;
          }}
        </Each>
      )}>
        <Text style={{ color: token("primary"), fontWeight: "600" }}>{`> ${commandBody()}`}</Text>
      </If>
      {props.isLast ? "" : "\n"}
    </Text>
  );
}

/** USB Serial Console settings page with structured log parsing, level/module filters, command menu, and Wi-Fi provisioning. */
export function SerialSettings(props: ScrollableSettingsFormProps) {
  const action = createAction();
  const wifiAction = createAction();
  const t = props.store.t;
  const state = signal<SerialState | null>(null);
  const sessionError = signal<string | null>(null);
  const searchQuery = signal("");
  const minLevel = signal<LevelFilterValue>("debug");
  const selectedModule = signal<string>(ALL_MODULES);
  const commandDraft = signal("");
  const commandHistory = signal<readonly string[]>([]);
  const historyIndex = signal<number | null>(null);
  const commandsOpen = signal(false);
  const lastSelection = signal<{ value: string; title: string } | null>(null);
  const autoScroll = signal(true);
  const pausedSnapshot = signal<readonly SerialLine[] | null>(null);
  const clearedAfterNumericId = signal<number | null>(null);
  const clearedIds = signal<ReadonlySet<string>>(new Set());
  const copiedFeedback = signal(false);
  const savedLogPath = signal<string | null>(null);
  const wifiDialogOpen = signal(false);
  const wifiSsid = signal("");
  const wifiPassword = signal("");
  let scrollRef: ScrollRef | undefined;
  let logTextRef: ViewRef | undefined;
  let scrollY = 0;
  let scrollViewportHeight = 0;
  let scrollContentHeight = 0;

  function reportSerialEdges() {
    if (visibleRows().length === 0 || scrollViewportHeight <= 0 || scrollContentHeight <= 0) {
      props.onScrollEdge?.({ atTop: true, atBottom: true });
      return;
    }
    const maxY = Math.max(0, scrollContentHeight - scrollViewportHeight);
    props.onScrollEdge?.({ atTop: scrollY <= 4, atBottom: maxY <= 2 || scrollY >= maxY - 6 });
  }
  let copyFeedbackTimer: ReturnType<typeof setTimeout> | null = null;
  let saveFeedbackTimer: ReturnType<typeof setTimeout> | null = null;

  cleanup(() => {
    if (copyFeedbackTimer !== null) {
      clearTimeout(copyFeedbackTimer);
      copyFeedbackTimer = null;
    }
    if (saveFeedbackTimer !== null) {
      clearTimeout(saveFeedbackTimer);
      saveFeedbackTimer = null;
    }
  });

  const palette = computed<AnsiPaletteOptions>(() => {
    const theme = normalizeThemeId(props.store.themeId());
    return {
      defaultFg: token("foreground"),
      defaultBg: token("muted"),
      lightTheme: DANGOFBT_THEMES[theme].appearance === "light",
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
          selectedModule.set(ALL_MODULES);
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
    activeRawLines().map((line) => {
      const parsed = parseSerialLogLine(line.text);
      return {
        id: line.id,
        timeText: formatSerialTimestamp(line.timeMs),
        level: parsed.level,
        module: parsed.module,
        moduleColor: parsed.module ? serialModuleColor(parsed.module) : null,
        message: parsed.message,
        plain: parsed.plain,
      };
    }),
  );

  const availableModules = computed<readonly string[]>(() => {
    const names = new Set<string>();
    for (const row of parsedRows()) {
      if (row.module) names.add(row.module);
    }
    return [...names].sort((a, b) => a.localeCompare(b));
  });

  const moduleColWidth = computed(() => {
    let maxLen = 10;
    for (const name of availableModules()) {
      if (name.length > maxLen) maxLen = name.length;
    }
    return Math.min(18, maxLen);
  });

  const levelItems = computed(() => [
    { value: "all", title: t("settings-logs-level-all") },
    { value: "debug", title: t("settings-logs-level-debug") },
    { value: "info", title: t("settings-logs-level-info") },
    { value: "warn", title: t("settings-logs-level-warn") },
    { value: "error", title: t("settings-logs-level-error") },
  ]);

  const moduleItems = computed(() => [
    { value: ALL_MODULES, title: t("settings-serial-module-all") },
    ...availableModules().map((name) => ({ value: name, title: name })),
  ]);

  const visibleRows = computed<readonly ParsedSerialRow[]>(() => {
    const level = minLevel();
    const mod = selectedModule();
    const needle = searchQuery().trim().toLowerCase();
    return parsedRows().filter((row) =>
      passesSerialLevel(row.level, level)
      && (mod === ALL_MODULES || row.module === mod)
      && (needle.length === 0 || row.plain.toLowerCase().includes(needle)),
    );
  });

  effect(() => {
    const count = visibleRows().length;
    if (count === 0) {
      props.onScrollEdge?.({ atTop: true, atBottom: true });
    } else {
      reportSerialEdges();
    }
    if (autoScroll() && pausedSnapshot() === null && count > 0) {
      scrollRef?.scrollToEnd({ animated: false });
    }
  });

  const supportsWifiProvisioning = computed(() => {
    const port = state()?.openedPort;
    return Boolean(port?.commands.includes("wifi-scan") && props.settings?.sendSerialWifi);
  });

  const selectedValue = () => {
    const id = state()?.selection;
    return id ? `port:${id}` : lastSelection()?.value ?? "auto";
  };
  const needsPortSelection = computed(() => selectedValue() === "auto" && (state()?.ports.length ?? 0) > 1);
  const canConnect = () => {
    const selected = selectedValue();
    return selected === "auto"
      ? state()?.ports.length === 1
      : ports().some((port) => port.value === selected);
  };

  function selectPort(value: string | null) {
    const select = props.settings?.selectSerialPort;
    const option = ports().find((item) => item.value === value);
    if (!select || !option || !value) return;
    lastSelection.set(option);
    clearedAfterNumericId.set(null);
    clearedIds.set(new Set());
    pausedSnapshot.set(null);
    void action.run(() => select(value === "auto" ? null : value.slice("port:".length)));
  }

  function disconnectPort() {
    const disconnect = props.settings?.disconnectSerial;
    if (!disconnect) return;
    void action.run(() => disconnect());
  }

  function connectionLabel() {
    const snapshot = state();
    if (sessionError()) return t("settings-serial-connection_failed");
    if (!props.settings?.observeSerial) return t("settings-driver-status-badge-unavailable");
    if (!snapshot) return t("settings-serial-opening");
    if (snapshot.reconnecting) return t("settings-serial-connection_lost");
    if (!snapshot.openedPort) {
      return t(needsPortSelection() ? "settings-serial-serial_select" : "settings-diagnostics-reason-disconnected");
    }
    return snapshot.selection ? t("settings-driver-status-badge-connected") : snapshot.openedPort.label;
  }

  function submitCustomCommand() {
    const port = state()?.openedPort;
    const sendRaw = props.settings?.sendSerialRawCommand;
    const cmd = commandDraft().trim();
    if (!port || !sendRaw || cmd.length === 0) return;
    if (cmd.toLowerCase() === "clear" && port.commands.includes("clear-pairing")) {
      runCommand("clear-pairing");
      return;
    }
    void action.run(async () => {
      await sendRaw(port.id, cmd);
      commandHistory.update((prev) =>
        [...prev.filter((entry) => entry !== cmd), cmd].slice(-MAX_COMMAND_HISTORY),
      );
      historyIndex.set(null);
      commandDraft.set("");
    });
  }

  function browseCommandHistory(key: string) {
    const history = commandHistory();
    if (history.length === 0) return;
    if (key === "ArrowUp") {
      const idx = historyIndex();
      const next = idx === null ? history.length - 1 : Math.max(0, idx - 1);
      historyIndex.set(next);
      commandDraft.set(history[next] ?? "");
    } else if (key === "ArrowDown") {
      const idx = historyIndex();
      if (idx === null) return;
      const next = idx + 1;
      if (next >= history.length) {
        historyIndex.set(null);
        commandDraft.set("");
      } else {
        historyIndex.set(next);
        commandDraft.set(history[next] ?? "");
      }
    }
  }

  async function saveLogsToFile() {
    const exportLogs = props.settings?.exportSerialLogs;
    if (!exportLogs) return;
    const content = visibleRows().map((row) => row.plain).join("\n");
    if (content.length === 0) return;
    void action.run(async () => {
      const path = await exportLogs(content);
      savedLogPath.set(path);
      if (saveFeedbackTimer !== null) clearTimeout(saveFeedbackTimer);
      saveFeedbackTimer = setTimeout(() => {
        savedLogPath.set(null);
        saveFeedbackTimer = null;
      }, 3000);
    });
  }

  function runCommand(kind: SerialCommand) {
    const port = state()?.openedPort;
    const send = props.settings?.sendSerialCommand;
    if (!port?.commands.includes(kind) || !send) return;
    void action.run(async () => {
      if (kind === "factory-reset" || kind === "clear-pairing") {
        const isClearPairing = kind === "clear-pairing";
        const choice = await AlertDialog.show({
          title: t(
            isClearPairing ? "settings-serial-clear_pairing-confirm" : "settings-serial-factory_reset-confirm",
            { tracker: port.label },
          ),
          description: t(isClearPairing ? "settings-serial-clear_pairing-loss" : "settings-serial-factory_reset-loss"),
          actions: [
            { id: "cancel", label: t("settings-serial-factory_reset-warning-cancel"), role: "cancel" },
            {
              id: "reset",
              label: t(isClearPairing ? "settings-serial-clear_pairing" : "settings-serial-factory_reset"),
              role: "destructive",
            },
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
            class="w-80 max-w-full"
            accessibilityLabel={t("settings-serial-serial_select")}
            items={ports()}
            value={selectedValue()}
            placeholder={lastSelection()?.title}
            disabled={!props.settings?.selectSerialPort || state() === null || action.pending()}
            onChange={({ value }) => selectPort(value)}
          />
          <If when={props.settings?.disconnectSerial}>
            <If
              when={state()?.openedPort || state()?.reconnecting}
              else={
                <Button
                  testID="serial-console-connect"
                  size="sm"
                  variant="primary"
                  label={t("settings-serial-connect")}
                  disabled={!props.settings?.selectSerialPort || action.pending() || !canConnect()}
                  onPress={() => selectPort(selectedValue())}
                />
              }
            >
              <Button
                testID="serial-console-disconnect"
                size="sm"
                variant="secondary"
                label={t(state()?.reconnecting ? "settings-serial-send_command-warning-cancel" : "settings-serial-disconnect")}
                disabled={state() === null || action.pending()}
                onPress={disconnectPort}
              />
            </If>
          </If>
          {/* Wrap the connection details together; only the port label can give up space. */}
          <View class="min-w-0 max-w-full flex-row items-center gap-2">
            <Badge
              class={state()?.openedPort ? "min-w-0 max-w-64 shrink" : "min-w-0 shrink"}
              textClass="min-w-0 shrink"
              label={connectionLabel()}
              status={sessionError() ? "error" : state()?.openedPort ? "ok" : state()?.reconnecting ? "timed-out" : "disconnected"}
            />
            <Text class="shrink-0 font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
              {t("settings-serial-baud", { baud: "115200" })}
            </Text>
          </View>

          <View class="min-w-48 flex-1 flex-row flex-wrap items-center justify-end gap-2">
            <Select
              size="sm"
              class="w-28"
              accessibilityLabel={t("settings-logs-level")}
              items={levelItems()}
              value={minLevel()}
              onChange={({ value }) => {
                if (value) minLevel.set(value as LevelFilterValue);
              }}
            />
            <If when={availableModules().length > 0}>
              <Select
                size="sm"
                class="w-36"
                accessibilityLabel={t("settings-serial-module")}
                items={moduleItems()}
                value={selectedModule()}
                onChange={({ value }) => {
                  if (value) selectedModule.set(value);
                }}
              />
            </If>
            <Input
              size="sm"
              class="min-w-36 max-w-56 flex-1"
              value={searchQuery()}
              placeholder={t("settings-serial-search")}
              accessibilityLabel={t("settings-serial-search")}
              onChange={({ value }) => searchQuery.set(value)}
            />
          </View>
        </View>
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
                      : state()?.openedPort || state()?.reconnecting
                        ? "settings-serial-waiting_output"
                        : needsPortSelection()
                          ? "settings-serial-no_port"
                          : "settings-serial-connect_tracker",
                )}
              </Text>
            </View>
          }
        >
          <Scroll
            ref={(el) => { scrollRef = el; }}
            class="min-h-0 flex-1"
            contentClass="px-2.5 py-2"
            onLayout={({ bounds }) => {
              scrollViewportHeight = bounds.size.height;
              reportSerialEdges();
            }}
            onScroll={(e) => {
              scrollY = e.offset.y;
              scrollViewportHeight = e.size.height;
              scrollContentHeight = e.contentSize.height;
              reportSerialEdges();
            }}
            onKeyDown={(event) => {
              if ((event.modifiers.control || event.modifiers.platform) && event.key.toLowerCase() === "a") {
                logTextRef?.selectAll();
              }
            }}
          >
            <View
              onLayout={({ bounds }) => {
                scrollContentHeight = bounds.size.height;
                reportSerialEdges();
              }}
            >
              <Text ref={(el) => { logTextRef = el; }} style={{ userSelect: "text" }} class="font-mono text-(length:--type-xs) leading-4 text-foreground">
                <Each of={visibleRows()} key={(line) => line.id}>
                  {(line, index) => (
                    <InlineSerialLogRow
                      row={line()}
                      moduleWidth={moduleColWidth()}
                      palette={palette()}
                      isLast={index() === visibleRows().length - 1}
                    />
                  )}
                </Each>
              </Text>
            </View>
          </Scroll>
        </If>

        <If when={props.settings?.sendSerialRawCommand || (state()?.openedPort?.commands.length ?? 0) > 0 || supportsWifiProvisioning()}>
          <View class="flex-row items-center gap-2 border-t border-border px-3 py-2">
            <If when={props.settings?.sendSerialRawCommand}>
              <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
                <Text class="shrink-0 font-mono text-(length:--type-xs) text-muted-foreground">{">"}</Text>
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
                  onChange={({ value }) => {
                    commandDraft.set(value);
                    historyIndex.set(null);
                  }}
                  onKeyDown={(event) => browseCommandHistory(event.key)}
                  onSubmit={submitCustomCommand}
                />
                <Button
                  testID="serial-console-command-send"
                  size="sm"
                  variant="secondary"
                  label={t("settings-serial-send_command")}
                  disabled={!state()?.openedPort || commandDraft().trim().length === 0 || action.pending()}
                  onPress={submitCustomCommand}
                />
              </View>
            </If>
            <If when={(state()?.openedPort?.commands.length ?? 0) > 0 || supportsWifiProvisioning()}>
              <Popover
                open={commandsOpen()}
                onOpenChange={({ open }) => commandsOpen.set(open)}
                trigger={
                  <Button
                    testID="serial-console-commands-menu"
                    size="sm"
                    variant="primary"
                    icon="chevron-down"
                    label={t("settings-serial-commands")}
                    disabled={!state()?.openedPort || action.pending()}
                  />
                }
              >
                <View class="min-w-44 gap-1">
                  <Each of={(state()?.openedPort?.commands ?? []).filter((c) => c !== "factory-reset" && c !== "clear-pairing")}>
                    {(kind) => (
                      <Button
                        size="sm"
                        variant="ghost"
                        class="w-full justify-start"
                        label={t(serialLabels[kind()])}
                        disabled={action.pending() || !props.settings?.sendSerialCommand}
                        onPress={() => {
                          commandsOpen.set(false);
                          runCommand(kind());
                        }}
                      />
                    )}
                  </Each>
                  <If when={supportsWifiProvisioning()}>
                    <Button
                      size="sm"
                      variant="ghost"
                      class="w-full justify-start"
                      icon="wifi"
                      label={t("official-import-serial-set_wifi")}
                      disabled={action.pending()}
                      onPress={() => {
                        commandsOpen.set(false);
                        wifiAction.clearError();
                        wifiDialogOpen.set(true);
                      }}
                    />
                  </If>
                  <If when={state()?.openedPort?.commands.includes("clear-pairing")}>
                    <View class="border-t border-border/60 pt-1">
                      <Button
                        size="sm"
                        variant="destructive"
                        class="w-full justify-start"
                        label={`${t("settings-serial-clear_pairing")}…`}
                        disabled={action.pending() || !props.settings?.sendSerialCommand}
                        onPress={() => {
                          commandsOpen.set(false);
                          runCommand("clear-pairing");
                        }}
                      />
                    </View>
                  </If>
                  <If when={state()?.openedPort?.commands.includes("factory-reset")}>
                    <View class="border-t border-border/60 pt-1">
                      <Button
                        size="sm"
                        variant="destructive"
                        class="w-full justify-start"
                        label={`${t("settings-serial-factory_reset")}…`}
                        disabled={action.pending() || !props.settings?.sendSerialCommand}
                        onPress={() => {
                          commandsOpen.set(false);
                          runCommand("factory-reset");
                        }}
                      />
                    </View>
                  </If>
                </View>
              </Popover>
            </If>
          </View>
        </If>

        <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border px-3 py-2">
          <View class="min-w-0 flex-row items-center gap-2">
            <If when={state()?.openedPort || pausedSnapshot() !== null}>
              <Badge
                label={t(pausedSnapshot() !== null ? "settings-logs-status-paused" : "settings-logs-status-live")}
                status={pausedSnapshot() !== null ? "warning" : "ok"}
              />
            </If>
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
            <Switch
              size="sm"
              label={t("official-import-serial-autoscroll")}
              checked={autoScroll()}
              onChange={({ checked }) => autoScroll.set(checked)}
            />
            <If when={props.settings?.exportSerialLogs}>
              <Button
                testID="serial-console-save"
                size="sm"
                variant="secondary"
                icon={savedLogPath() ? "check" : "download"}
                label={t("settings-serial-save_logs")}
                disabled={visibleRows().length === 0 || action.pending()}
                onPress={() => {
                  void saveLogsToFile();
                }}
              />
            </If>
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
