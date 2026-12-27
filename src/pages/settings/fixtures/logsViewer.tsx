import { cleanup, host, mount, signal, Storage, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../../store";
import { MainLayout } from "../../shell";
import { LogsSettings } from "../DiagnosticsSettings";
import type { ScrollEdgeState } from "../SettingsControls";
import { SettingsLayout } from "../SettingsLayout";
import type { LogEntry, LogFileItem, LogSortOrder, LogsViewState, SettingsBackend } from "../settingsBackend";

const INITIAL_LOGS: readonly LogEntry[] = [
  {
    id: "1",
    timestamp: "2026-11-28T12:00:01.000Z",
    source: "runtime",
    origin: "dangofbt_server",
    level: "info",
    message: "first-entry",
  },
  {
    id: "ext:openvr_driver:dangofbt-openvr-driver.log:1",
    timestamp: "2026-11-28T12:00:02.000Z",
    source: "openvr_driver",
    origin: "openvr_driver",
    level: "warn",
    message: "second-entry",
  },
  {
    id: "2",
    timestamp: "2026-11-28T12:00:03.000Z",
    source: "udp",
    origin: "dangofbt_server",
    level: "info",
    message: "third-entry",
  },
];

function LogsViewerFixture() {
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

  const route = "/settings/logs";
  const router = createRouter(route, windowSize().width);
  const sortPref = signal<LogSortOrder>("asc");
  const viewState = signal<LogsViewState>("inactive");
  const logs = signal(INITIAL_LOGS);
  const edges: ScrollEdgeState[] = [];
  const files = Array.from({ length: Number(host.params.fileCount ?? 1) }, (_, index): LogFileItem => {
    const name = index === 0 ? "dangofbt-openvr-driver.log" : `driver-${index}.log`;
    return { id: `openvr_driver:${name}`, name, source: "openvr_driver", sizeBytes: 2048 };
  });
  cleanup(host.on<{ count: number; lines: number }>("append", ({ count, lines }) => {
    const start = logs().length;
    const batch = Array.from({ length: count }, (_, i) => ({
      ...INITIAL_LOGS[0]!,
      id: `extra-${start + i}`,
      message: Array(lines).fill(`entry-${start + i}`).join("\n"),
    }));
    logs.set([...logs(), ...batch]);
  }));

  const settings: SettingsBackend = {
    values: () => ({ dateFormat: "YYYY-MM-DD", logSortOrder: sortPref() }),
    set: async (key, value) => {
      if (key === "logSortOrder" && (value === "asc" || value === "desc")) {
        sortPref.set(value);
      }
    },
    logs,
    logFiles: () => files,
    readLogFile: async () => [
      {
        id: "f1",
        timestamp: "2026-11-28T12:00:00.000Z",
        source: "openvr_driver",
        origin: "openvr_driver",
        level: "error",
        message: "file-entry",
      },
    ],
    clearLogs: async () => { logs.set([]); },
    setLogsViewState: (state) => {
      viewState.set(state);
    },
  };

  return (
    <MainLayout store={store} router={router}>
      <SettingsLayout router={router} route={route} t={store.t}>
        <View class="min-h-0 flex-1 gap-2">
          <LogsSettings store={store} settings={settings}
            onScrollEdge={(edge) => {
              edges.push(edge);
              void Storage.setItem("edges", JSON.stringify(edges));
            }} />
          <View class="flex-row items-center gap-3">
            <Text testID="fixture-sort-order" class="text-(length:--type-xs) text-muted-foreground">
              {`sort:${sortPref()}`}
            </Text>
            <Text testID="fixture-view-state" class="text-(length:--type-xs) text-muted-foreground">
              {`view:${viewState()}`}
            </Text>
          </View>
        </View>
      </SettingsLayout>
    </MainLayout>
  );
}

mount(() => <LogsViewerFixture />);
