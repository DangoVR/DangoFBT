import { host, mount, signal } from "nsh";
import { setLocale } from "nsh/i18n";
import { createEngineStore, createRouter, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../../store";
import { TrackerTable, type HomeTableColumnWidths, type HomeTableDataColumnId } from "./TrackerTable";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const bridge: DangoFbtNativeBridge = {
  onOverview(listener) {
    overviewRef.current = listener;
    return () => { overviewRef.current = null; };
  },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  async dispatchCommand() {
    return { kind: "Applied", acceptedRev: 1 };
  },
  format: (_locale, key) => key,
  formatRich: (_locale, key) => [{ kind: "Text", text: key }],
};

if (typeof host.params.uiLocale === "string") setLocale(host.params.uiLocale);
const store = createEngineStore(bridge);
const router = createRouter("/");
const tracker: TrackerSummary = {
  key: { slot: 0, generation: 1 },
  rowRevision: 1,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "UpperChest",
  batteryPct: 0.58,
  batteryVolts: 3.74,
  batteryRuntimeUs: (27 * 60 + 23) * 60_000_000,
  tps: 100,
  rssiDbm: -38,
  packetsLost: 0,
  packetsReceived: 10,
};

overviewRef.current?.({
  initial: true,
  profileEpoch: 1,
  updatedTrackers: [tracker],
  removedTrackers: [],
});

const widths = signal<HomeTableColumnWidths>({});
const order = signal<readonly HomeTableDataColumnId[] | undefined>(undefined);

mount(() => (
  <TrackerTable
    store={store}
    router={router}
    groups={[{ id: "g1", label: "Dongle", icon: "usb", trackerKeys: ["0:1"] }]}
    layout="table"
    columnWidths={widths()}
    onColumnWidthsChange={widths.set}
    columnOrder={order()}
    onColumnOrderChange={order.set}
  />
));
