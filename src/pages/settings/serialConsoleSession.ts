import { cleanup, computed, effect, signal, untracked } from "nsh";
import { formatSerialPortLabel } from "../../lib/serialDisplay";
import type { Translate } from "../../store";
import type {
  SerialBackgroundStatus,
  SerialCommand,
  SerialPort,
  SerialState,
  SerialUiSessionState,
} from "./settingsBackend";

export interface SerialConsoleSessionOptions {
  readonly t?: Translate;
  readonly getLocale?: () => string;
}

export interface SerialNativeHooks {
  serialStart(selection: string | null, baud: number): unknown;
  serialResumeAfterTool?(selection: string | null, baud: number): unknown;
  serialPoll(): unknown;
  serialPollStatus?(): unknown;
  serialInspect?(port: string | null): unknown;
  serialDisconnect?(): unknown;
  serialCloseSession?(): unknown;
  serialPauseForTool?(): unknown;
  serialClear?(port: string | null): void;
  serialSendCommand?(port: string, command: SerialCommand): void | Promise<void>;
  serialSendRawCommand?(port: string, command: string): void | Promise<void>;
  serialSetWifi?(port: string, ssid: string, password: string): void | Promise<void>;
  serialExportLogs?(content: string): string | Promise<string>;
  serialStop(): void;
}

export interface SerialConsoleSession {
  readonly uiState: SerialUiSessionState;
  observe(listener: (state: SerialState) => void, baud: 115200): () => void;
  selectPort(port: string | null): Promise<void>;
  inspectPort(port: string | null): Promise<void>;
  disconnect(): Promise<void>;
  clearLogs(port?: string | null): Promise<void>;
  sendCommand(port: string, command: SerialCommand): Promise<void>;
  sendRawCommand(port: string, command: string): Promise<void>;
  sendWifi(port: string, ssid: string, password: string): Promise<void>;
  exportLogs(content: string): Promise<string>;
  backgroundStatus(): SerialBackgroundStatus;
  requestPort(portId: string): void;
  findPortForDongle(dongleId: string): SerialPort | null;
  suspendForTool(): void;
  resumeAfterTool(): void;
  dispose(): void;
}

const FOREGROUND_POLL_MS = 250;
const BACKGROUND_POLL_MS = 1000;

function formatPort(port: SerialPort, t?: Translate): SerialPort {
  const rawLabel = port.rawLabel ?? port.label;
  return {
    ...port,
    rawLabel,
    label: formatSerialPortLabel({ ...port, rawLabel }, t),
  };
}

function formatSerialSnapshot(snapshot: SerialState, t?: Translate): SerialState {
  return {
    ...snapshot,
    ports: snapshot.ports.map((port) => formatPort(port, t)),
    offlineLoggedPorts: snapshot.offlineLoggedPorts?.map((port) => formatPort(port, t)),
    openedPort: snapshot.openedPort ? formatPort(snapshot.openedPort, t) : null,
  };
}

function samePortList(a: readonly SerialPort[] | undefined, b: readonly SerialPort[] | undefined): boolean {
  const left = a ?? [];
  const right = b ?? [];
  if (left.length !== right.length) return false;
  for (let i = 0; i < left.length; i++) {
    const p = left[i]!;
    const q = right[i]!;
    if (
      p.id !== q.id
      || p.label !== q.label
      || p.rawLabel !== q.rawLabel
      || p.product !== q.product
      || p.kind !== q.kind
      || p.transport !== q.transport
      || p.online !== q.online
      || (p.logCount ?? 0) !== (q.logCount ?? 0)
      || p.matchedDongleId !== q.matchedDongleId
      || p.matchedName !== q.matchedName
    ) {
      return false;
    }
  }
  return true;
}

function sameSerialSnapshot(a: SerialState | null, b: SerialState): boolean {
  if (!a) return false;
  if (a.linesRevision === undefined || b.linesRevision === undefined) return false;
  return (
    a.linesRevision === b.linesRevision
    && a.selection === b.selection
    && (a.viewedPort ?? null) === (b.viewedPort ?? null)
    && (a.openedPort?.id ?? null) === (b.openedPort?.id ?? null)
    && (a.openedPort?.label ?? null) === (b.openedPort?.label ?? null)
    && a.reconnecting === b.reconnecting
    && a.lines.length === b.lines.length
    && samePortList(a.ports, b.ports)
    && samePortList(a.offlineLoggedPorts, b.offlineLoggedPorts)
  );
}
function shortPortName(portId: string): string {
  const slash = portId.lastIndexOf("/");
  if (slash >= 0 && slash + 1 < portId.length) {
    const base = portId.slice(slash + 1);
    return base.startsWith("cu.") ? base.slice(3) : base;
  }
  return portId;
}

function resolvePortDisplayName(state: SerialState, portId: string | null): string | null {
  if (!portId) return null;
  if (state.openedPort?.id === portId && state.openedPort.matchedName) {
    return state.openedPort.matchedName;
  }
  for (const list of [state.ports, state.offlineLoggedPorts ?? []]) {
    const found = list.find((port) => port.id === portId);
    if (found?.matchedName) return found.matchedName;
  }
  return shortPortName(portId);
}

/**
 * Owns the app-session serial console lifecycle, adaptive foreground/background polling,
 * session-persistent filter/history state, and tool contention handoff (e.g. Wi-Fi setup).
 */
export function createSerialConsoleSession(
  hooks: SerialNativeHooks,
  getKeepOpen: () => boolean,
  options?: SerialConsoleSessionOptions,
): SerialConsoleSession {
  const latest = signal<SerialState | null>(null);
  const uiState: SerialUiSessionState = {
    commandHistory: [],
    commandHistoryByPort: {},
    minLevel: "debug",
    autoScroll: true,
    searchQuery: "",
    moduleByPort: {},
    lastSelection: null,
  };

  let disposed = false;
  let pageMounted = false;
  let pageListener: ((state: SerialState) => void) | null = null;
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  let hasVisited = false;
  let manuallyDisconnected = false;
  let pendingPortTarget: string | null = null;
  let activeBaud: 115200 = 115200;
  let toolSuspendDepth = 0;
  let suspendedSession: { selection: string | null; portId: string | null; baud: number } | null = null;

  const stopTimer = () => {
    if (pollTimer !== null) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
  };

  const publish = (raw: unknown, keepPreviousLines = false, forceNotify = false): SerialState => {
    const next = formatSerialSnapshot(raw as SerialState, options?.t);
    const prev = untracked(() => latest());
    const merged: SerialState = keepPreviousLines && prev && next.lines.length === 0 && (next.lineCount ?? 0) > 0
      ? { ...next, lines: prev.lines }
      : next;
    if (!forceNotify && sameSerialSnapshot(prev, merged)) {
      return prev!;
    }
    latest.set(merged);
    if (pageListener) pageListener(merged);
    return merged;
  };

  const isSessionActive = (state: SerialState | null): boolean =>
    Boolean(state && (state.openedPort != null || state.reconnecting));

  const startBackgroundPolling = () => {
    stopTimer();
    if (disposed || pageMounted || toolSuspendDepth > 0) return;
    if (!getKeepOpen() || !isSessionActive(untracked(() => latest()))) return;
    pollTimer = setInterval(() => {
      if (disposed || pageMounted || toolSuspendDepth > 0) {
        stopTimer();
        return;
      }
      const next = publish(
        hooks.serialPollStatus ? hooks.serialPollStatus() : hooks.serialPoll(),
        Boolean(hooks.serialPollStatus),
      );
      if (!isSessionActive(next) || !getKeepOpen()) {
        stopTimer();
      }
    }, BACKGROUND_POLL_MS);
  };

  const startForegroundPolling = () => {
    stopTimer();
    if (disposed || !pageMounted || toolSuspendDepth > 0) return;
    pollTimer = setInterval(() => {
      if (disposed || !pageMounted || toolSuspendDepth > 0) return;
      publish(hooks.serialPoll());
    }, FOREGROUND_POLL_MS);
  };

  let seenLocale = untracked(() => options?.getLocale?.());
  effect(() => {
    const getLocale = options?.getLocale;
    if (!getLocale || disposed) return;
    const nextLocale = getLocale();
    if (nextLocale === seenLocale) return;
    seenLocale = nextLocale;
    untracked(() => {
      const current = latest();
      if (!current) return;
      const reformatted = formatSerialSnapshot(current, options?.t);
      latest.set(reformatted);
      if (pageListener) pageListener(reformatted);
    });
  });

  // Close a background-open port immediately if `serialKeepOpen` is turned off (e.g. via settings reset).
  effect(() => {
    const keepOpen = getKeepOpen();
    if (keepOpen || disposed || pageMounted || toolSuspendDepth > 0) return;
    untracked(() => {
      if (!isSessionActive(latest())) return;
      stopTimer();
      if (hooks.serialCloseSession) {
        publish(hooks.serialCloseSession(), true);
      } else {
        hooks.serialStop();
        latest.update((prev) => (prev ? { ...prev, openedPort: null, reconnecting: false } : prev));
      }
    });
  });

  const backgroundStatus = computed<SerialBackgroundStatus>(() => {
    const state = latest();
    if (!state || (!state.openedPort && !state.reconnecting)) {
      return { active: false, reconnecting: false, portId: null, label: null };
    }
    const portId = state.openedPort?.id ?? state.selection ?? state.viewedPort ?? null;
    return {
      active: true,
      reconnecting: Boolean(state.reconnecting && !state.openedPort),
      portId,
      label: resolvePortDisplayName(state, portId),
    };
  });

  const dispose = () => {
    if (disposed) return;
    disposed = true;
    pageMounted = false;
    pageListener = null;
    suspendedSession = null;
    stopTimer();
    hooks.serialStop();
  };

  cleanup(dispose);

  return {
    uiState,
    observe(listener, baud) {
      if (pageListener) throw new Error("The serial console is already open.");
      pageMounted = true;
      pageListener = listener;
      activeBaud = baud;
      stopTimer();

      const targetPort = pendingPortTarget;
      pendingPortTarget = null;

      try {
        if (targetPort) {
          hasVisited = true;
          manuallyDisconnected = false;
          publish(hooks.serialStart(targetPort, baud), false, true);
        } else if (toolSuspendDepth > 0) {
          hasVisited = true;
          publish(hooks.serialPoll(), false, true);
        } else if (!hasVisited) {
          hasVisited = true;
          manuallyDisconnected = false;
          publish(hooks.serialStart(null, baud), false, true);
        } else {
          const current = hooks.serialPoll() as SerialState;
          if (isSessionActive(current)) {
            publish(current, false, true);
          } else if (
            !manuallyDisconnected
            && current.selection === null
            && (current.viewedPort == null || current.ports.length === 1)
          ) {
            publish(hooks.serialStart(null, baud), false, true);
          } else {
            publish(current, false, true);
          }
        }
      } catch (err) {
        pageMounted = false;
        pageListener = null;
        if (!isSessionActive(untracked(() => latest()))) {
          if (hooks.serialCloseSession) hooks.serialCloseSession();
          else hooks.serialStop();
        }
        throw err;
      }

      startForegroundPolling();

      return () => {
        if (pageListener !== listener) return;
        pageMounted = false;
        pageListener = null;
        stopTimer();
        if (disposed || toolSuspendDepth > 0) return;

        const current = untracked(() => latest());
        if (getKeepOpen() && isSessionActive(current)) {
          startBackgroundPolling();
        } else if (hooks.serialCloseSession) {
          publish(hooks.serialCloseSession(), true);
        } else {
          hooks.serialStop();
        }
      };
    },

    async selectPort(port) {
      if (!pageListener && !isSessionActive(untracked(() => latest()))) {
        throw new Error("The serial console is not open.");
      }
      hasVisited = true;
      manuallyDisconnected = false;
      publish(hooks.serialStart(port, activeBaud), false, true);
    },

    async inspectPort(port) {
      if (!hooks.serialInspect) {
        if (port === null) {
          publish(hooks.serialStart(null, activeBaud), false, true);
        }
        return;
      }
      hasVisited = true;
      manuallyDisconnected = true;
      publish(hooks.serialInspect(port), false, true);
    },

    async disconnect() {
      if (!hooks.serialDisconnect) return;
      manuallyDisconnected = true;
      suspendedSession = null;
      const next = publish(hooks.serialDisconnect(), false, true);
      if (!pageMounted && !isSessionActive(next)) {
        stopTimer();
      }
    },

    async clearLogs(port) {
      if (!hooks.serialClear) return;
      hooks.serialClear(port ?? null);
      publish(hooks.serialPoll(), false, true);
    },

    async sendCommand(port, command) {
      if (!hooks.serialSendCommand) return;
      await hooks.serialSendCommand(port, command);
      if (pageMounted) publish(hooks.serialPoll());
    },

    async sendRawCommand(port, command) {
      if (!hooks.serialSendRawCommand) return;
      await hooks.serialSendRawCommand(port, command);
      publish(hooks.serialPoll());
    },

    async sendWifi(port, ssid, password) {
      if (!hooks.serialSetWifi) return;
      await hooks.serialSetWifi(port, ssid, password);
    },

    async exportLogs(content) {
      if (!hooks.serialExportLogs) throw new Error("Serial log export is unavailable.");
      return await hooks.serialExportLogs(content);
    },

    backgroundStatus() {
      return backgroundStatus();
    },

    requestPort(portId) {
      pendingPortTarget = portId;
      if (pageMounted && toolSuspendDepth === 0) {
        pendingPortTarget = null;
        hasVisited = true;
        try {
          publish(hooks.serialStart(portId, activeBaud));
        } catch {
          // Leave error handling to manual selection if the port disappeared before open.
        }
      }
    },

    findPortForDongle(dongleId) {
      const needle = dongleId.trim().toLowerCase();
      if (!needle) return null;
      const snap = (hooks.serialPollStatus ? hooks.serialPollStatus() : hooks.serialPoll()) as SerialState;
      const matched = snap.ports.find((port) =>
        port.matchedDongleId?.trim().toLowerCase() === needle
        || port.serialNumber?.trim().toLowerCase() === needle,
      );
      return matched ? formatPort(matched, options?.t) : null;
    },

    suspendForTool() {
      toolSuspendDepth += 1;
      if (toolSuspendDepth > 1) return;
      const current = untracked(() => latest());
      if (isSessionActive(current)) {
        suspendedSession = {
          selection: current!.selection,
          portId: current!.openedPort?.id ?? current!.viewedPort ?? null,
          baud: activeBaud,
        };
        stopTimer();
        if (hooks.serialPauseForTool) {
          publish(hooks.serialPauseForTool(), true);
        } else {
          hooks.serialStop();
          latest.update((prev) => (prev ? { ...prev, openedPort: null, reconnecting: false } : prev));
        }
      } else {
        stopTimer();
      }
    },

    resumeAfterTool() {
      if (toolSuspendDepth === 0) return;
      toolSuspendDepth -= 1;
      if (toolSuspendDepth > 0 || disposed) return;
      const saved = suspendedSession;
      suspendedSession = null;
      if (saved && (pageMounted || getKeepOpen())) {
        const target = saved.selection ?? saved.portId;
        try {
          const reopened = hooks.serialResumeAfterTool
            ? hooks.serialResumeAfterTool(target, saved.baud)
            : hooks.serialStart(target, saved.baud);
          publish(reopened);
        } catch {
          publish(hooks.serialPollStatus ? hooks.serialPollStatus() : hooks.serialPoll(), true);
        }
      }
      if (pageMounted) {
        startForegroundPolling();
      } else if (getKeepOpen() && isSessionActive(untracked(() => latest()))) {
        startBackgroundPolling();
      }
    },

    dispose,
  };
}
