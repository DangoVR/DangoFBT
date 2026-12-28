import { Clipboard, cleanup, computed, effect, keymap, linkedSignal, Scroll, signal, Text, token, untracked, View, type InputRef, type ScrollRef, type ViewRef, type WheelEvent } from "nsh";
import { AlertDialog, Badge, Button, Card, Dialog, IconButton, Input, Popover, Select, Switch, Tooltip } from "../../ui";
import {
  parseAnsiSpans,
  resolveAnsiSpanStyle,
  stripAnsi,
  type AnsiPaletteOptions,
} from "../../lib/ansi";
import {
  ConsoleCommandHistory,
  recentUniqueCommands,
  WheelStepAccumulator,
} from "../../lib/consoleCommandHistory";
import {
  formatSerialTimestamp,
  parseSerialLogLine,
  passesSerialLevel,
  serialModuleColor,
  type SerialLogLevel,
} from "../../lib/serialLogParser";
import type { Translate } from "../../store";
import { createAction, SettingsError, type ScrollableSettingsFormProps } from "./SettingsControls";
import type { SerialCommand, SerialLine, SerialLineKind, SerialPort, SerialState, SerialSystemEvent } from "./settingsBackend";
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
const DEFAULT_HISTORY_PORT = "__default__";

type LevelFilterValue = SerialLogLevel | "all";

interface ParsedSerialRow {
  readonly id: string;
  readonly kind: SerialLineKind;
  readonly systemEvent: SerialSystemEvent | null;
  readonly timeText: string;
  readonly level: SerialLogLevel | null;
  readonly module: string | null;
  readonly moduleColor: string | null;
  readonly message: string;
  readonly plain: string;
}

function formatSystemEventText(
  event: SerialSystemEvent,
  fallbackText: string,
  t: Translate,
): string {
  switch (event.code) {
    case "connected":
      return t("settings-serial-event-connected", { port: event.portId ?? "", baud: String(event.baud ?? 115200) });
    case "reconnected":
      return t("settings-serial-event-reconnected", { port: event.portId ?? "", baud: String(event.baud ?? 115200) });
    case "disconnected":
      return t("settings-serial-event-disconnected");
    case "connection_lost":
      return t("settings-serial-event-connection_lost", { reason: event.reason ?? "" });
    case "reconnect_failed":
      return t("settings-serial-event-reconnect_failed", { port: event.portId ?? "", reason: event.reason ?? "" });
    case "open_failed":
      return t("settings-serial-event-open_failed", { port: event.portId ?? "", reason: event.reason ?? "" });
    case "scan_failed":
      return t("settings-serial-event-scan_failed", { reason: event.reason ?? "" });
    case "paused_for_tool":
      return t("settings-serial-event-paused_for_tool");
    case "resumed_after_tool":
      return t("settings-serial-event-resumed_after_tool", { port: event.portId ?? "", baud: String(event.baud ?? 115200) });
    default:
      return fallbackText;
  }
}

function systemEventColor(event: SerialSystemEvent | null): string {
  switch (event?.code) {
    case "connected":
    case "reconnected":
    case "resumed_after_tool":
      return token("success");
    case "connection_lost":
    case "paused_for_tool":
      return token("warning-text");
    case "reconnect_failed":
    case "open_failed":
    case "scan_failed":
      return token("destructive");
    default:
      return token("muted-foreground");
  }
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
  const isUserCommand = () => props.row.kind === "command";
  const isSystem = () => props.row.kind === "system";
  const commandBody = () => (props.row.message.startsWith("> ") ? props.row.message.slice(2) : props.row.message);
  const spans = computed(() => parseAnsiSpans(props.row.message));
  const mutedFg = () => token("muted-foreground");
  const fallbackColor = () => levelMessageColor(props.row.level);
  const sysColor = () => systemEventColor(props.row.systemEvent);
  const paddedModule = () => {
    const raw = props.row.module ?? "-";
    return raw.length > props.moduleWidth
      ? `${raw.slice(0, props.moduleWidth - 1)}…`
      : raw.padEnd(props.moduleWidth, " ");
  };

  return (
    <Text>
      <Text style={{ color: mutedFg() }}>{`${props.row.timeText}  `}</Text>
      <If when={isSystem()} else={(
        <>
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
        </>
      )}>
        <>
          <Text style={{ color: sysColor() }}>{"◆ "}</Text>
          <Text style={{ color: mutedFg() }}>{`${"sys".padEnd(props.moduleWidth, " ")}  `}</Text>
          <Text style={{ color: sysColor(), fontWeight: "600" }}>{`─── ${props.row.message} ───`}</Text>
        </>
      </If>
      {props.isLast ? "" : "\n"}
    </Text>
  );
}

/** Device Console settings page with structured log parsing, level/module filters, command history, command menu, and Wi-Fi provisioning. */
export function SerialSettings(props: ScrollableSettingsFormProps) {
  const action = createAction();
  const wifiAction = createAction();
  const t = props.store.t;
  const session = computed(() => props.settings);
  const state = linkedSignal<SerialState | null>(() => {
    session();
    return null;
  });
  const sessionError = linkedSignal<string | null>(() => {
    session();
    return null;
  });
  const uiState = props.settings?.serialUiState;
  const openedPortId = computed(() => state()?.openedPort?.id ?? null);
  const viewedPortId = computed(() => openedPortId() ?? state()?.viewedPort ?? null);
  const activeHistoryPortId = computed(() => viewedPortId() ?? DEFAULT_HISTORY_PORT);
  function consoleSource() {
    session();
    viewedPortId();
  }
  const searchQuery = signal(uiState?.searchQuery ?? "");
  const minLevel = signal<LevelFilterValue>(uiState?.minLevel ?? "debug");
  const selectedModule = linkedSignal<string>(() => {
    consoleSource();
    const id = viewedPortId();
    return (id && uiState?.moduleByPort[id]) ? uiState.moduleByPort[id]! : ALL_MODULES;
  });
  const commandDraft = signal("");
  const commandInputFocused = signal(false);
  const commandComposing = signal(false);
  const historyRevision = signal(0);
  const historiesByPort = new Map<string, ConsoleCommandHistory>();
  let historySession = props.settings;
  const wheelAccumulator = new WheelStepAccumulator();
  let commandInputRef: InputRef | undefined;
  let pendingHistoryCaret: number | null = null;
  const commandsOpen = signal(false);
  const historyOpen = linkedSignal(() => {
    openedPortId();
    activeHistoryPortId();
    return false;
  });
  const lastSelection = signal<{ value: string; title: string } | null>(uiState?.lastSelection ?? null);
  const autoScroll = signal(uiState?.autoScroll ?? true);
  const pausedSnapshot = linkedSignal<readonly SerialLine[] | null>(() => {
    consoleSource();
    return null;
  });
  const cleared = linkedSignal<{ after: number | null; ids: ReadonlySet<string> } | null>(() => {
    consoleSource();
    return null;
  });

  function ensureUiHistoryMap(): Record<string, readonly string[]> | null {
    const currentUi = session()?.serialUiState;
    if (!currentUi) return null;
    if (!currentUi.commandHistoryByPort) {
      currentUi.commandHistoryByPort = {};
    }
    return currentUi.commandHistoryByPort;
  }

  function getPortHistory(portId: string): ConsoleCommandHistory {
    const currentSettings = session();
    if (currentSettings !== historySession) {
      historySession = currentSettings;
      historiesByPort.clear();
    }
    let history = historiesByPort.get(portId);
    if (!history) {
      const currentUi = currentSettings?.serialUiState;
      const byPort = currentUi?.commandHistoryByPort;
      const persisted = byPort?.[portId];
      const hasPerPortEntries = Boolean(byPort && Object.keys(byPort).length > 0);
      const seed = persisted ?? (!hasPerPortEntries ? currentUi?.commandHistory : undefined);
      history = new ConsoleCommandHistory(seed);
      historiesByPort.set(portId, history);
    }
    return history;
  }

  const activeHistoryEntries = computed<readonly string[]>(() => {
    historyRevision();
    return getPortHistory(activeHistoryPortId()).entries();
  });
  const recentHistoryEntries = computed<readonly string[]>(() => recentUniqueCommands(activeHistoryEntries()));

  effect(() => {
    const portId = activeHistoryPortId();
    wheelAccumulator.reset();
    untracked(() => {
      historiesByPort.get(portId)?.resetNavigation();
    });
  });

  effect(() => {
    if (!uiState) return;
    uiState.searchQuery = searchQuery();
    uiState.minLevel = minLevel();
    uiState.autoScroll = autoScroll();
    uiState.lastSelection = lastSelection();
    const id = viewedPortId();
    if (id) uiState.moduleByPort[id] = selectedModule();
  });
  const copiedFeedback = signal(false);
  const savedLogPath = signal<string | null>(null);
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

  function transportLabel(transport: SerialPort["transport"]) {
    if (transport === "hidConsole") return t("settings-serial-transport-hid");
    if (transport === "cdc") return t("settings-serial-transport-cdc");
    return "";
  }

  function portTitle(port: SerialPort, title = port.label) {
    const label = transportLabel(port.transport);
    return label ? `${title} · ${label}` : title;
  }

  const ports = computed(() => {
    const snap = state();
    const reconnectingId = snap?.reconnecting ? (snap.selection ?? snap.viewedPort ?? null) : null;
    const onlineItems = (snap?.ports ?? []).map((port) => ({
      value: `port:${port.id}`,
      title: portTitle(port),
      online: true as const,
    }));
    const offlineItems = (snap?.offlineLoggedPorts ?? [])
      .filter((port) => port.id !== reconnectingId)
      .map((port) => ({
        value: `port:${port.id}`,
        title: portTitle(port, `${port.label} (${t("settings-serial-port-offline_history", { count: port.logCount ?? 0 })})`),
        online: false as const,
      }));
    return [
      { value: "auto", title: t("settings-serial-auto"), online: true as const },
      ...onlineItems,
      ...offlineItems,
    ];
  });

  effect(() => {
    const observe = session()?.observeSerial;
    if (!observe) return;
    let active = true;
    return untracked(() => {
      try {
        const stop = observe((next) => {
          if (active) state.set(next);
        }, 115200);
        return () => {
          active = false;
          stop();
        };
      } catch (cause) {
        sessionError.set(cause instanceof Error ? cause.message : String(cause));
      }
    });
  });

  const activeRawLines = computed<readonly SerialLine[]>(() => {
    const base = pausedSnapshot() ?? state()?.lines ?? [];
    const hidden = cleared();
    if (!hidden) return base;
    return base.filter((line) => {
      if (hidden.ids.has(line.id)) return false;
      const numeric = Number(line.id);
      if (hidden.after !== null && Number.isFinite(numeric)) {
        return numeric > hidden.after;
      }
      return true;
    });
  });

  const parsedRows = computed<readonly ParsedSerialRow[]>(() =>
    activeRawLines().map((line) => {
      const timeText = formatSerialTimestamp(line.timeMs);
      const kind: SerialLineKind = line.kind ?? (line.text.startsWith("> ") ? "command" : "device");
      if (kind === "system") {
        const message = line.systemEvent
          ? formatSystemEventText(line.systemEvent, line.text, t)
          : line.text;
        return {
          id: line.id,
          kind: "system",
          systemEvent: line.systemEvent ?? null,
          timeText,
          level: null,
          module: null,
          moduleColor: null,
          message,
          plain: `[${timeText}] --- ${message} ---`,
        };
      }
      if (kind === "command") {
        const plain = stripAnsi(line.text);
        return {
          id: line.id,
          kind: "command",
          systemEvent: null,
          timeText,
          level: null,
          module: null,
          moduleColor: null,
          message: line.text,
          plain,
        };
      }
      const parsed = parseSerialLogLine(line.text);
      return {
        id: line.id,
        kind: "device",
        systemEvent: null,
        timeText,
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
    return parsedRows().filter((row) => {
      if (needle.length > 0 && !row.plain.toLowerCase().includes(needle)) return false;
      if (row.kind !== "device") return true;
      return passesSerialLevel(row.level, level)
        && (mod === ALL_MODULES || row.module === mod);
    });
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

  const commands = computed(() => state()?.openedPort?.commands ?? []);
  const wifiPortId = computed(() => {
    const port = state()?.openedPort;
    return port && port.transport !== "hidConsole" && port.commands.includes("wifi-scan") && props.settings?.sendSerialWifi
      ? port.id : undefined;
  });
  const wifiDialogOpen = linkedSignal(() => {
    wifiPortId();
    return false;
  });

  const selectedValue = () => {
    const snap = state();
    if (snap?.selection) return `port:${snap.selection}`;
    if (!snap?.openedPort && !snap?.reconnecting && snap?.viewedPort) {
      return `port:${snap.viewedPort}`;
    }
    return lastSelection()?.value ?? "auto";
  };
  const currentTransport = computed(() => {
    const snap = state();
    if (!snap || snap.openedPort) return snap?.openedPort?.transport;
    const selected = selectedValue();
    if (selected === "auto") return snap.ports.length === 1 ? snap.ports[0]?.transport : undefined;
    const id = selected.slice("port:".length);
    return (snap.ports.find((port) => port.id === id) ?? snap.offlineLoggedPorts?.find((port) => port.id === id))?.transport;
  });
  const needsPortSelection = computed(() => selectedValue() === "auto" && (state()?.ports.length ?? 0) > 1);
  const canConnect = () => {
    const selected = selectedValue();
    if (selected === "auto") return state()?.ports.length === 1;
    const id = selected.slice("port:".length);
    return Boolean(state()?.ports.some((port) => port.id === id));
  };

  function selectPort(value: string | null) {
    const select = props.settings?.selectSerialPort;
    const option = ports().find((item) => item.value === value);
    if (!select || !option || !value) return;
    lastSelection.set({ value: option.value, title: option.title });
    cleared.set(null);
    pausedSnapshot.set(null);
    if (value === "auto") {
      void action.run(() => select(null));
      return;
    }
    const port = value.slice("port:".length);
    if (!option.online && props.settings?.inspectSerialPort) {
      void action.run(() => props.settings!.inspectSerialPort!(port));
      return;
    }
    void action.run(() => select(port));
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

  function recordCommandForPort(portId: string, command: string) {
    const history = getPortHistory(portId);
    const changed = history.recordSubmission(command);
    const entries = history.entries();
    const currentUi = session()?.serialUiState;
    if (currentUi) {
      ensureUiHistoryMap()![portId] = entries;
      currentUi.commandHistory = entries;
    }
    if (changed) {
      historyRevision.update((n) => n + 1);
    }
  }

  function refocusCommandInput(portId: string) {
    if (state()?.openedPort?.id === portId) {
      commandInputRef?.focus();
    }
  }

  function recallHistory(older: boolean) {
    const portId = openedPortId();
    if (!portId || action.pending()) return;
    const next = getPortHistory(portId).navigate(older, commandDraft());
    if (next === null) return;
    commandDraft.set(next);
    commandInputRef?.setSelection(next.length);
  }

  function selectHistoryCommand(cmd: string) {
    const portId = openedPortId();
    if (portId) {
      getPortHistory(portId).resetNavigation();
    }
    pendingHistoryCaret = cmd.length;
    commandDraft.set(cmd);
    historyOpen.set(false);
    commandInputRef?.focus();
    commandInputRef?.setSelection(cmd.length);
  }

  function handleCommandWheel(event: WheelEvent) {
    if (!openedPortId() || action.pending() || commandComposing() || commandsOpen() || historyOpen() || wifiDialogOpen()) {
      return;
    }
    const { control, alt, shift, platform } = event.modifiers;
    if (control || alt || shift || platform) return;
    const step = wheelAccumulator.push(event.delta.x, event.delta.y, event.deltaMode);
    if (step !== null) {
      recallHistory(step === "older");
    }
  }

  effect(() => {
    if (!commandInputFocused() || commandComposing() || !openedPortId() || commandsOpen() || historyOpen() || wifiDialogOpen()) {
      return;
    }
    cleanup(keymap.bind(
      {
        up: () => recallHistory(true),
        down: () => recallHistory(false),
      },
      { when: "always", overFocused: true, repeat: true },
    ));
  });

  function submitCustomCommand() {
    commandInputRef?.commitComposition();
    const port = state()?.openedPort;
    const sendRaw = props.settings?.sendSerialRawCommand;
    const cmd = commandDraft().trim();
    if (!port || !sendRaw || cmd.length === 0 || action.pending()) return;
    if (cmd.toLowerCase() === "clear" && port.commands.includes("clear-pairing")) {
      void runCommand("clear-pairing").then((sent) => {
        if (sent) {
          recordCommandForPort(port.id, cmd);
          commandDraft.set("");
        }
        refocusCommandInput(port.id);
      });
      return;
    }
    void action.run(async () => {
      await sendRaw(port.id, cmd);
      recordCommandForPort(port.id, cmd);
      commandDraft.set("");
    }).then(() => {
      refocusCommandInput(port.id);
    });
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

  async function runCommand(kind: SerialCommand): Promise<boolean> {
    const port = state()?.openedPort;
    const send = props.settings?.sendSerialCommand;
    if (!port?.commands.includes(kind) || !send) return false;
    let sent = false;
    await action.run(async () => {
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
      sent = true;
    });
    return sent;
  }

  function clearConsole() {
    if (props.settings?.clearSerialLogs) {
      const target = viewedPortId();
      if (pausedSnapshot() !== null) pausedSnapshot.set([]);
      cleared.set(null);
      void action.run(() => props.settings!.clearSerialLogs!(target));
      return;
    }
    const current = state()?.lines ?? [];
    const previous = cleared();
    let maxNumeric = previous?.after ?? null;
    const nextHidden = new Set(previous?.ids);
    for (const line of current) {
      nextHidden.add(line.id);
      const n = Number(line.id);
      if (Number.isFinite(n) && (maxNumeric === null || n > maxNumeric)) {
        maxNumeric = n;
      }
    }
    if (nextHidden.size > 0) cleared.set({ ids: nextHidden, after: maxNumeric });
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
    const portId = wifiPortId();
    const sendWifi = props.settings?.sendSerialWifi;
    const ssid = wifiSsid().trim();
    if (!portId || !sendWifi || ssid.length === 0) return;
    void wifiAction.run(async () => {
      await sendWifi(portId, ssid, wifiPassword());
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
            <If when={currentTransport()}>
              <Badge class="shrink-0" label={transportLabel(currentTransport())} />
            </If>
            <If when={currentTransport() !== "hidConsole"}>
              <Text class="shrink-0 font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
                {t("settings-serial-baud", { baud: "115200" })}
              </Text>
            </If>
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

        <If when={props.settings?.sendSerialRawCommand || commands().length > 0}>
          <View class="flex-row items-center gap-2 border-t border-border px-3 py-2">
            <If when={props.settings?.sendSerialRawCommand}>
              <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
                <Text class="shrink-0 font-mono text-(length:--type-xs) text-muted-foreground">{">"}</Text>
                <View class="min-w-0 flex-1" onWheel={handleCommandWheel}>
                  <Input
                    testID="serial-console-command-input"
                    ref={(el) => { commandInputRef = el; }}
                    size="sm"
                    class="w-full font-mono"
                    value={commandDraft()}
                    placeholder={t("settings-serial-send_command-placeholder")}
                    accessibilityLabel={t("settings-serial-send_command-placeholder")}
                    autoCapitalize="none"
                    autoCorrect={false}
                    autoComplete="off"
                    returnKeyType="send"
                    submitBehavior="submit"
                    disabled={!openedPortId()}
                    readonly={action.pending()}
                    onFocus={() => commandInputFocused.set(true)}
                    onBlur={() => commandInputFocused.set(false)}
                    onCompositionChange={(event) => commandComposing.set(event.composing)}
                    onChange={({ value }) => {
                      commandDraft.set(value);
                    }}
                    onSubmit={() => {
                      if (commandComposing() || action.pending()) return;
                      submitCustomCommand();
                    }}
                  />
                </View>
                <Popover
                  open={historyOpen()}
                  onOpenChange={({ open }) => historyOpen.set(open)}
                  onClose={() => {
                    if (pendingHistoryCaret === null) return;
                    const caret = pendingHistoryCaret;
                    pendingHistoryCaret = null;
                    if (openedPortId()) {
                      commandInputRef?.focus();
                      commandInputRef?.setSelection(caret);
                    }
                  }}
                  trigger={
                    <IconButton
                      testID="serial-console-command-history"
                      size="sm"
                      icon="clock"
                      hasPopup
                      expanded={historyOpen()}
                      accessibilityLabel={t("settings-serial-history")}
                      tooltip={<Tooltip label={t("settings-serial-history")} />}
                      disabled={!openedPortId() || action.pending() || activeHistoryEntries().length === 0}
                    />
                  }
                >
                  <Scroll class="max-h-60 min-w-56" contentClass="gap-0.5">
                    <Each of={recentHistoryEntries()} key={(cmd) => cmd}>
                      {(cmd) => (
                        <Button
                          size="sm"
                          variant="ghost"
                          class="w-full justify-start font-mono"
                          label={cmd()}
                          onPress={() => selectHistoryCommand(cmd())}
                        />
                      )}
                    </Each>
                  </Scroll>
                </Popover>
                <Button
                  testID="serial-console-command-send"
                  size="sm"
                  variant="secondary"
                  label={t("settings-serial-send_command")}
                  disabled={!openedPortId() || commandDraft().trim().length === 0 || action.pending()}
                  onPress={submitCustomCommand}
                />
              </View>
            </If>
            <If when={commands().length > 0}>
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
                  <Each of={commands().filter((c) =>
                    c !== "factory-reset" && c !== "clear-pairing" && (c !== "wifi-scan" || currentTransport() !== "hidConsole"),
                  )}>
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
                  <If when={wifiPortId()}>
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
            <If when={props.settings?.set && props.settings?.values}>
              <Switch
                testID="serial-console-keep-open"
                size="sm"
                label={t("settings-serial-keep_open")}
                tooltip={<Tooltip label={t("settings-serial-keep_open-tooltip")} />}
                checked={props.settings?.values?.()?.serialKeepOpen === true}
                onChange={({ checked }) => {
                  void props.settings?.set?.("serialKeepOpen", checked, props.store.profileEpoch());
                }}
              />
            </If>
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
              testID="serial-console-clear"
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
