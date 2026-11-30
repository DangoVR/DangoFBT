import { expect, open, test } from "nsh/test";
import { createEngineStore, type OverviewDelta, type SlimeNativeBridge } from "../../store";
import { createNativeSettingsBackend } from "../settings/liveSettingsBackend";
import {
  clampColumnWidth,
  DEFAULT_HOME_COLUMN_ORDER,
  normalizeHomeTableColumnOrder,
  parseHomeTableColumnOrder,
  parseHomeTableColumnWidths,
  reorderHomeTableColumns,
  serializeHomeTableColumnOrder,
  serializeHomeTableColumnWidths,
} from "./TrackerTable";

function createTestStore() {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  const bridge: SlimeNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      return () => { deliverOverview = null; };
    },
    onUiState(listener) {
      listener({ trackingPaused: false, bvhRecording: false, themeId: "slime", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() {
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  };
  const store = createEngineStore(bridge);
  return {
    store,
    pushOverview: (delta: OverviewDelta) => deliverOverview?.(delta),
  };
}

test("battery default width fits runtime + percentage and width serialization clamps and strips defaults", () => {
  expect(clampColumnWidth("battery", 128)).toBe(128);
  expect(clampColumnWidth("battery", 20)).toBe(80);
  expect(clampColumnWidth("battery", 999)).toBe(320);

  const parsed = parseHomeTableColumnWidths(
    JSON.stringify({
      battery: 152,
      ping: 128,
      tps: 10,
      unknownCol: 200,
      badType: "140",
      nanVal: null,
    }),
  );
  expect(parsed).toEqual({ battery: 152, tps: 44 });
  expect(parseHomeTableColumnWidths("not-json")).toEqual({});
  expect(parseHomeTableColumnWidths("[1,2]")).toEqual({});

  expect(serializeHomeTableColumnWidths({})).toBe("");
  expect(serializeHomeTableColumnWidths({ battery: 128 })).toBe("");
  expect(serializeHomeTableColumnWidths({ battery: 164, ping: 128 })).toBe(JSON.stringify({ battery: 164 }));
});

test("liveSettingsBackend persists homeTableColumnWidths preference", async () => {
  const { store } = createTestStore();
  const savedPrefs: Record<string, unknown> = {};
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => savedPrefs,
    setPreference: (key, value) => { savedPrefs[key] = value; return { ...savedPrefs }; },
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    setEngineSetting: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "",
  });

  expect(backend.values?.()?.homeTableColumnWidths).toBe("");
  await backend.set?.("homeTableColumnWidths", JSON.stringify({ battery: 160 }), 1);
  expect(backend.values?.()?.homeTableColumnWidths).toBe(JSON.stringify({ battery: 160 }));
  await backend.set?.("homeTableColumnWidths", "", 1);
  expect(backend.values?.()?.homeTableColumnWidths).toBe("");

  expect(backend.values?.()?.homeTableColumnOrder).toBe("");
  await backend.set?.("homeTableColumnOrder", JSON.stringify(["ping", "battery"]), 1);
  expect(backend.values?.()?.homeTableColumnOrder).toBe(JSON.stringify(["ping", "battery"]));
  await backend.set?.("homeTableColumnOrder", "", 1);
  expect(backend.values?.()?.homeTableColumnOrder).toBe("");
  store.dispose();
});

test("column order helpers normalize, parse, serialize, and reorder columns", () => {
  expect(normalizeHomeTableColumnOrder(undefined)).toEqual(DEFAULT_HOME_COLUMN_ORDER);
  expect(normalizeHomeTableColumnOrder(["ping", "battery", "ping", "unknown"])).toEqual([
    "ping",
    "battery",
    "type",
    "tps",
    "rotation",
    "temperature",
    "linearAcceleration",
    "position",
    "stayAligned",
    "url",
  ]);
  expect(parseHomeTableColumnOrder("not-json")).toEqual(DEFAULT_HOME_COLUMN_ORDER);
  expect(parseHomeTableColumnOrder(JSON.stringify(["url", "tps"]))[0]).toBe("url");
  expect(serializeHomeTableColumnOrder(DEFAULT_HOME_COLUMN_ORDER)).toBe("");
  const swapped = reorderHomeTableColumns(DEFAULT_HOME_COLUMN_ORDER, "battery", "ping");
  expect(swapped.slice(0, 3)).toEqual(["type", "ping", "battery"]);
  expect(serializeHomeTableColumnOrder(swapped)).toBe(JSON.stringify(swapped));
});

test("TrackerTable widens battery column by default and supports drag, keyboard, and reset resizing", async () => {
  const app = await open("./TrackerTable.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:tracker-col-resize-battery");

  expect(app.shows("text:27h 23m")).toBe(true);
  expect(app.shows("text:58% · 3.74V")).toBe(true);

  const initialNameHeader = app.layout("id:tracker-col-header-name");
  const initialBatteryHeader = app.layout("id:tracker-col-header-battery");
  const initialPingHeader = app.layout("id:tracker-col-header-ping");
  const initialNameHandle = app.layout("id:tracker-col-resize-name");
  const initialBatteryHandle = app.layout("id:tracker-col-resize-battery");
  expect(initialNameHeader).not.toBeNull();
  expect(initialBatteryHeader).not.toBeNull();
  expect(initialPingHeader).not.toBeNull();
  expect(initialNameHandle).not.toBeNull();
  expect(initialBatteryHandle).not.toBeNull();
  expect(initialBatteryHeader!.width).toBe(128);
  expect(initialNameHandle!.width).toBe(8);
  expect(initialNameHandle!.x).toBe(initialNameHeader!.x + initialNameHeader!.width);
  expect(initialBatteryHeader!.x).toBe(initialNameHandle!.x + initialNameHandle!.width);
  expect(initialBatteryHandle!.x).toBe(initialBatteryHeader!.x + initialBatteryHeader!.width);
  expect(initialPingHeader!.x).toBe(initialBatteryHandle!.x + initialBatteryHandle!.width);
  const initialBatterySpan = initialBatteryHandle!.x - initialNameHandle!.x;

  // Drag battery resize handle right by 40px.
  await app.drag("id:tracker-col-resize-battery", { x: 40, y: 0 });
  const afterDragName = app.layout("id:tracker-col-resize-name");
  const afterDragBattery = app.layout("id:tracker-col-resize-battery");
  const afterDragSpan = afterDragBattery!.x - afterDragName!.x;
  expect(afterDragSpan).toBeGreaterThan(initialBatterySpan + 30);

  // Press on handle (focuses) and adjust with ArrowLeft / ArrowRight / Home.
  await app.press("id:tracker-col-resize-battery");
  await app.keyboard.press("right");
  const afterArrowRight = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterArrowRight).toBeGreaterThan(afterDragSpan);

  await app.keyboard.press("left");
  const afterArrowLeft = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterArrowLeft).toBe(afterDragSpan);

  await app.keyboard.press("home");
  const afterHome = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterHome).toBe(initialBatterySpan);

  // Double-tap reset after keyboard resize.
  await app.keyboard.press("right");
  expect(app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x).toBeGreaterThan(initialBatterySpan);
  await app.press("id:tracker-col-resize-battery");
  await app.press("id:tracker-col-resize-battery");
  expect(app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x).toBe(initialBatterySpan);

  // Clicking a sortable column header still sorts without reordering.
  await app.press("id:tracker-col-header-battery >> text:tracker-table-column-battery");
  expect(app.layout("id:tracker-col-header-battery")!.x).toBeLessThan(app.layout("id:tracker-col-header-ping")!.x);

  // Dragging battery header rightwards past ping reorders ping before battery in both header and rows.
  await app.drag("id:tracker-col-header-battery", { x: 160, y: 0 });
  expect(app.layout("id:tracker-col-header-ping")!.x).toBeLessThan(app.layout("id:tracker-col-header-battery")!.x);
  expect(app.layout("text:-38 dBm")!.x).toBeLessThan(app.layout("text:27h 23m")!.x);
});
