import { cleanup, computed, mount, platform, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../../store";
import { Button } from "../../../ui";
import { MainLayout } from "../../shell";
import { SettingsLayout } from "../SettingsLayout";
import { SerialSettings } from "../UtilitiesSettings";
import type {
  SerialBackgroundStatus,
  SerialLine,
  SerialPort,
  SerialState,
  SerialUiSessionState,
  SettingsBackend,
  SettingValues,
} from "../settingsBackend";

function SerialConsoleFixture() {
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

  const router = createRouter("/settings/serial", windowSize().width);
  const receiver: SerialPort = {
    id: "/dev/cu.usbmodemSLIMENRF00123456789",
    label: "SlimeNRF Receiver USB Serial Interface — /dev/cu.usbmodemSLIMENRF00123456789 (VID:1209 PID:7690)",
    commands: [],
    matchedDongleId: "SLIMENRF00123456789",
    matchedName: "Desk Dongle",
    online: true,
  };
  const tracker: SerialPort = {
    id: "COM4",
    label: "COM4 — SlimeNRF Tracker ProMicro (VID:1209 PID:7692)",
    commands: ["reboot"],
    online: true,
  };
  const offlinePort: SerialPort = {
    id: "COM9",
    label: "COM9 — SlimeNRF Tracker (VID:1209 PID:7692)",
    commands: ["reboot"],
    online: false,
  };
  const keepOpen = signal(false);
  const histories = new Map<string, SerialLine[]>();
  const portInfo = new Map<string, SerialPort>([
    [receiver.id, receiver],
    [tracker.id, tracker],
  ]);
  let nextId = 1;
  let viewedPort: string | null = platform.os === "macos" ? receiver.id : null;
  const uiState: SerialUiSessionState = {
    commandHistory: [],
    commandHistoryByPort: {},
    minLevel: "debug",
    autoScroll: true,
    searchQuery: "",
    moduleByPort: {},
    lastSelection: null,
  };

  function appendLine(portId: string, line: Omit<SerialLine, "id">) {
    const list = histories.get(portId) ?? [];
    list.push({ ...line, id: String(nextId++) });
    histories.set(portId, list);
  }

  let onlinePorts: SerialPort[] = [receiver, tracker];
  const stateSig = signal<SerialState>({
    ports: onlinePorts,
    offlineLoggedPorts: [],
    selection: null,
    viewedPort,
    openedPort: platform.os === "macos" ? receiver : null,
    reconnecting: false,
    lines: [],
  });
  let notify: ((state: SerialState) => void) | null = null;

  function buildSnapshot(override: Partial<SerialState> = {}): SerialState {
    const prev = stateSig();
    const nextOnline = override.ports ?? onlinePorts;
    onlinePorts = [...nextOnline];
    const nextOpened = override.openedPort !== undefined ? override.openedPort : prev.openedPort;
    const nextSelection = override.selection !== undefined ? override.selection : prev.selection;
    const nextReconnecting = override.reconnecting !== undefined ? override.reconnecting : prev.reconnecting;
    const nextViewed = override.viewedPort !== undefined
      ? override.viewedPort
      : (nextOpened?.id ?? viewedPort);
    viewedPort = nextViewed;

    const enrichedOnline = onlinePorts.map((port) => ({
      ...port,
      online: true,
      logCount: histories.get(port.id)?.length ?? 0,
    }));
    const offlineLoggedPorts: SerialPort[] = [];
    for (const [id, list] of histories) {
      if (list.length > 0 && !onlinePorts.some((p) => p.id === id)) {
        const meta = portInfo.get(id) ?? offlinePort;
        offlineLoggedPorts.push({ ...meta, online: false, logCount: list.length });
      }
    }
    const activeLines = nextViewed ? [...(histories.get(nextViewed) ?? [])] : [];
    const next: SerialState = {
      ports: enrichedOnline,
      offlineLoggedPorts,
      selection: nextSelection,
      viewedPort: nextViewed,
      openedPort: nextOpened,
      reconnecting: nextReconnecting,
      lines: activeLines,
    };
    stateSig.set(next);
    return next;
  }

  function publish(change: Partial<SerialState> = {}) {
    const next = buildSnapshot(change);
    notify?.(next);
  }

  const backgroundStatus = computed<SerialBackgroundStatus>(() => {
    const s = stateSig();
    if (!s.openedPort && !s.reconnecting) {
      return { active: false, reconnecting: false, portId: null, label: null };
    }
    const portId = s.openedPort?.id ?? s.selection ?? s.viewedPort ?? null;
    const label = s.openedPort?.matchedName ?? portId;
    return { active: true, reconnecting: Boolean(s.reconnecting && !s.openedPort), portId, label };
  });

  const values = computed(() => ({
    serialKeepOpen: keepOpen(),
  }) as unknown as SettingValues);

  const settings: SettingsBackend = {
    values,
    async set(key, value) {
      if (key === "serialKeepOpen") keepOpen.set(Boolean(value));
    },
    serialUiState: uiState,
    serialBackgroundStatus: () => backgroundStatus(),
    observeSerial(listener) {
      notify = listener;
      listener(buildSnapshot());
      return () => {
        if (notify !== listener) return;
        notify = null;
        if (!keepOpen()) {
          const prev = stateSig();
          if (prev.openedPort) {
            appendLine(prev.openedPort.id, {
              text: "Disconnected",
              timeMs: 2000,
              kind: "system",
              systemEvent: { code: "disconnected" },
            });
          }
          buildSnapshot({ openedPort: null, reconnecting: false });
        }
      };
    },
    async selectSerialPort(selection) {
      const openedPort = selection === null
        ? onlinePorts.length === 1 ? onlinePorts[0]! : null
        : onlinePorts.find((port) => port.id === selection);
      if (openedPort === undefined) throw new Error("Port unavailable");
      const prevOpen = stateSig().openedPort;
      if (prevOpen && prevOpen.id !== openedPort?.id) {
        appendLine(prevOpen.id, {
          text: "Disconnected",
          timeMs: 1500,
          kind: "system",
          systemEvent: { code: "disconnected" },
        });
      }
      if (openedPort) {
        appendLine(openedPort.id, {
          text: `Connected to ${openedPort.id} (115200 baud)`,
          timeMs: 1600,
          kind: "system",
          systemEvent: { code: "connected", portId: openedPort.id, baud: 115200 },
        });
      }
      publish({
        selection,
        openedPort,
        viewedPort: openedPort?.id ?? (selection === null ? null : selection),
        reconnecting: false,
      });
    },
    async inspectSerialPort(port) {
      publish({ selection: port, viewedPort: port, openedPort: null, reconnecting: false });
    },
    async disconnectSerial() {
      const prevOpen = stateSig().openedPort;
      if (prevOpen) {
        appendLine(prevOpen.id, {
          text: "Disconnected",
          timeMs: 1900,
          kind: "system",
          systemEvent: { code: "disconnected" },
        });
      }
      publish({ selection: null, openedPort: null, reconnecting: false });
    },
    async clearSerialLogs(port) {
      const target = port ?? stateSig().viewedPort;
      if (target) histories.delete(target);
      publish();
    },
    async sendSerialRawCommand(port, command) {
      if (port !== tracker.id && port !== receiver.id) throw new Error("Unexpected port");
      if (command === "fail" || command.startsWith("fail ")) {
        throw new Error("Command failed");
      }
      appendLine(port, { text: `> ${command}`, timeMs: 1700, kind: "command" });
      if (command === "info") {
        appendLine(port, {
          text: port === receiver.id ? "<inf> main: Receiver ready" : "<inf> main: Tracker ready",
          timeMs: 1710,
          kind: "device",
        });
        publish();
        return;
      }
      if (port === tracker.id && command === "reboot") {
        appendLine(port, { text: "Rebooting nRF", timeMs: 1720, kind: "device" });
        appendLine(port, {
          text: "Connection lost (port disappeared); reconnecting...",
          timeMs: 1730,
          kind: "system",
          systemEvent: { code: "connection_lost", reason: "port disappeared" },
        });
        publish({ ports: [receiver], openedPort: null, reconnecting: true });
        setTimeout(() => {
          if (!stateSig().reconnecting) {
            publish({ ports: [receiver, tracker] });
            return;
          }
          appendLine(tracker.id, {
            text: "Reconnected to COM4 (115200 baud)",
            timeMs: 3730,
            kind: "system",
            systemEvent: { code: "reconnected", portId: tracker.id, baud: 115200 },
          });
          publish({
            ports: [receiver, tracker],
            openedPort: tracker,
            reconnecting: false,
          });
        }, 2000);
        return;
      }
      appendLine(port, { text: `<inf> main: ok (${command})`, timeMs: 1715, kind: "device" });
      publish();
    },
  };

  return (
    <MainLayout
      store={store}
      router={router}
      serialBackground={settings.serialBackgroundStatus}
      onDisconnectSerial={settings.disconnectSerial}
    >
      <If when={router.route() === "/settings/serial"} else={(
        <View testID="fixture-home-page" class="flex-1 items-center justify-center gap-3 p-4">
          <Text>Fixture Home</Text>
          <Button
            testID="fixture-back-to-serial"
            label="Open Device Console"
            onPress={() => router.navigate("/settings/serial")}
          />
        </View>
      )}>
        <SettingsLayout router={router} route="/settings/serial" t={store.t}>
          <SerialSettings store={store} settings={settings} />
        </SettingsLayout>
      </If>
    </MainLayout>
  );
}

mount(() => <SerialConsoleFixture />);
