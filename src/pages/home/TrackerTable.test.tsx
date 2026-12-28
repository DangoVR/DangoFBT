import { expect, open, test } from "nsh/test";
import { createEngineStore, type OverviewDelta, type DangoFbtNativeBridge } from "../../store";
import { createNativeSettingsBackend } from "../settings/liveSettingsBackend";
import { batteryIcon, batteryTone, signalIcon, signalTone } from "./TrackerCard";
import {
  boneSortRank,
  clampColumnWidth,
  DEFAULT_HOME_COLUMN_ORDER,
  normalizeHomeTableColumnOrder,
  parseHomeTableColumnOrder,
  parseHomeTableColumnWidths,
  parseHomeTableSort,
  reorderHomeTableColumns,
  serializeHomeTableColumnOrder,
  serializeHomeTableColumnWidths,
  serializeHomeTableSort,
} from "./TrackerTable";

function createTestStore() {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      return () => { deliverOverview = null; };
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
    "continuousCalibration",
    "url",
    "pairingId",
  ]);
  expect(parseHomeTableColumnOrder("not-json")).toEqual(DEFAULT_HOME_COLUMN_ORDER);
  expect(parseHomeTableColumnOrder(JSON.stringify(["url", "tps"]))[0]).toBe("url");
  expect(serializeHomeTableColumnOrder(DEFAULT_HOME_COLUMN_ORDER)).toBe("");
  const swapped = reorderHomeTableColumns(DEFAULT_HOME_COLUMN_ORDER, "battery", "ping");
  expect(swapped.slice(0, 3)).toEqual(["type", "ping", "battery"]);
  expect(serializeHomeTableColumnOrder(swapped)).toBe(JSON.stringify(swapped));
});

test("battery and signal icons and tones scale dynamically with level", () => {
  expect(batteryIcon({ batteryPct: 0.9, batteryVolts: 4.35 })).toBe("battery-charging");
  expect(batteryTone({ batteryPct: 0.9, batteryVolts: 4.35 })).toBe("success");
  expect(batteryIcon({ batteryPct: 1.0, batteryVolts: 4.15 })).toBe("battery");
  expect(batteryTone({ batteryPct: 1.0, batteryVolts: 4.15 })).toBe("success");
  expect(batteryIcon({ batteryPct: 0.6, batteryVolts: 3.85 })).toBe("battery-2");
  expect(batteryTone({ batteryPct: 0.6, batteryVolts: 3.85 })).toBe("success");
  expect(batteryIcon({ batteryPct: 0.3, batteryVolts: 3.7 })).toBe("battery-1");
  expect(batteryTone({ batteryPct: 0.3, batteryVolts: 3.7 })).toBe("warning");
  expect(batteryIcon({ batteryPct: 0.1, batteryVolts: 3.5 })).toBe("battery-0");
  expect(batteryTone({ batteryPct: 0.1, batteryVolts: 3.5 })).toBe("destructive");
  expect(batteryIcon({ batteryPct: null, batteryVolts: null })).toBe("battery-0");
  expect(batteryTone({ batteryPct: null, batteryVolts: null })).toBe("muted-foreground");

  expect(signalIcon({ rssiDbm: -35 })).toBe("wifi");
  expect(signalTone({ rssiDbm: -35 })).toBe("success");
  expect(signalIcon({ rssiDbm: -60 })).toBe("wifi-2");
  expect(signalTone({ rssiDbm: -60 })).toBe("success");
  expect(signalIcon({ rssiDbm: -78 })).toBe("wifi-1");
  expect(signalTone({ rssiDbm: -78 })).toBe("warning");
  expect(signalIcon({ rssiDbm: -90 })).toBe("wifi-0");
  expect(signalTone({ rssiDbm: -90 })).toBe("destructive");
  expect(signalIcon({ pingMs: 5 })).toBe("wifi");
  expect(signalTone({ pingMs: 5 })).toBe("success");
  expect(signalIcon({})).toBe("wifi-0");
  expect(signalTone({})).toBe("muted-foreground");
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

test("RTL column handles grow toward the left and drag past the next column", async () => {
  const app = await open("./TrackerTable.harness.tsx", {
    width: 1280, height: 800, platform: "linux", host: { params: { uiLocale: "ar" } },
  });
  const handle = "id:tracker-col-resize-battery";
  const battery = "id:tracker-col-header-battery";
  const ping = "id:tracker-col-header-ping";
  await app.waitFor(handle);
  expect(app.layout(handle)!.x).toBeLessThan(app.layout(battery)!.x);
  const width = app.layout(battery)!.width;
  await app.drag(handle, { x: -40, y: 0 });
  const wider = app.layout(battery)!.width;
  expect(wider).toBeGreaterThan(width + 30);
  await app.press(handle);
  await app.keyboard.press("right");
  expect(app.layout(battery)!.width).toBeLessThan(wider);
  await app.drag(battery, { x: -160, y: 0 });
  expect(app.layout(ping)!.x).toBeGreaterThan(app.layout(battery)!.x);
  expect(app.layout("text:-38 dBm")!.x).toBeGreaterThan(app.layout("text:27h 23m")!.x);
});

test("home table sort helpers, boneSortRank hierarchy, and homeTableSort/dateFormat persistence", async () => {
  expect(parseHomeTableSort("")).toBeNull();
  expect(parseHomeTableSort(null)).toBeNull();
  expect(parseHomeTableSort("invalid")).toBeNull();
  expect(parseHomeTableSort("unknown:asc")).toBeNull();
  expect(parseHomeTableSort("bodyPart:sideways")).toBeNull();

  const sort = { key: "bodyPart" as const, dir: "asc" as const };
  const serialized = serializeHomeTableSort(sort);
  expect(serialized).toBe("bodyPart:asc");
  expect(parseHomeTableSort(serialized)).toEqual(sort);
  expect(serializeHomeTableSort(null)).toBe("");

  expect(boneSortRank("Head")).toBeLessThan(boneSortRank("Neck"));
  expect(boneSortRank("Neck")).toBeLessThan(boneSortRank("UpperChest"));
  expect(boneSortRank("UpperChest")).toBeLessThan(boneSortRank("LowerWaist"));
  expect(boneSortRank("LowerWaist")).toBeLessThan(boneSortRank("Hip"));
  expect(boneSortRank("Hip")).toBeLessThan(boneSortRank("LeftUpperLeg"));
  expect(boneSortRank("LeftUpperLeg")).toBeLessThan(boneSortRank("RightFoot"));
  expect(boneSortRank("RightFoot")).toBeLessThan(boneSortRank("LeftShoulder"));
  expect(boneSortRank("LeftShoulder")).toBeLessThan(boneSortRank("RightThumbDistal"));
  expect(boneSortRank("RightThumbDistal")).toBeLessThan(boneSortRank("RightLittleDistal"));
  expect(boneSortRank("RightLittleDistal")).toBeLessThan(boneSortRank(null));
  expect(boneSortRank(null)).toBe(boneSortRank(undefined));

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

  await backend.set?.("showMountingAngle", false, 1);
  await backend.set?.("showTrackerStatusDetails", true, 1);
  expect(savedPrefs.showMountingAngle).toBe(false);
  expect(savedPrefs.showTrackerStatusDetails).toBe(true);
  await backend.set?.("developerMode", true, 1);
  await backend.set?.("developerMode", false, 1);
  expect(backend.values?.()?.showTrackerStatusDetails).toBe(true);
  expect(backend.values?.()?.showMountingAngle).toBe(false);

  await backend.set?.("homeTableSort", serialized, 1);
  expect(backend.values?.()?.homeTableSort).toBe(serialized);
  expect(parseHomeTableSort(backend.values?.()?.homeTableSort)).toEqual(sort);

  await backend.set?.("dateFormat", "DD.MM.YYYY", 1);
  expect(backend.values?.()?.dateFormat).toBe("DD.MM.YYYY");
  store.dispose();
});

test("Home shows the calibrated mount in rows and cards without the continuous calibration column", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 960, height: 800, platform: "linux" });
  await app.waitFor("id:tracker-row-0:1 >> text:-179.9 deg");
  expect(app.shows("text:0.0 deg")).toBe(false);
  await app.press("id:home-layout-toggle");
  await app.waitFor("id:tracker-card-0:1 >> text:-179.9 deg");
  await app.press("id:mount-back");
  await app.waitFor("id:tracker-card-0:1 >> text:0.0 deg");
  expect(app.shows("id:tracker-card-1:1 >> text:0.0 deg")).toBe(false);
  await app.press("id:home-layout-toggle");
  await app.waitFor("id:tracker-row-0:1 >> text:0.0 deg");
});

test("Home toggles mounting and firmware details independently without hiding connection state", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 960, height: 800, platform: "linux" });
  for (const layout of ["row", "card"]) {
    const cell = `id:tracker-${layout}-0:1 >> text:`;
    await app.waitFor(`${cell}-179.9 deg`);
    const height = app.layout(`id:tracker-${layout}-0:1`)!.height;
    await app.press("id:toggle-details");
    await app.waitFor(`${cell}OK · Moving · VQF Rest`);
    const name = app.layout(`${cell}Right foot`)!;
    const angle = app.layout(`${cell}-179.9 deg`)!;
    expect(angle.x).toBeGreaterThan(name.x + name.width);
    expect(angle.y).toBeLessThan(name.y + name.height);
    expect(app.layout(`id:tracker-${layout}-0:1`)!.height).toBe(height);
    expect(app.shows(`${cell}-179.9 deg`)).toBe(true);
    await app.press("id:toggle-angle");
    await app.waitUntil(() => !app.shows(`${cell}-179.9 deg`));
    expect(app.shows(`${cell}OK · Moving · VQF Rest`)).toBe(true);
    await app.press("id:toggle-details");
    await app.waitUntil(() => !app.shows(`${cell}OK · Moving · VQF Rest`));
    expect(app.shows(`${cell}OK`)).toBe(true);
    expect(app.shows(`${cell}-179.9 deg`)).toBe(false);
    await app.press("id:toggle-angle");
    if (layout === "row") await app.press("id:home-layout-toggle");
  }
});

test("TrackerTable renders flat body-order sorting across groups and reverses cleanly", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("text:90%");

  // Default grouped order places GroupA (RightFoot / 90%) above GroupB (Head / 20%).
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);

  // Body-part asc flattens groups and sorts Head (20%) before RightFoot (90%).
  await app.press("id:sort-body-asc");
  await app.waitUntil(() => app.layout("text:20%")!.y < app.layout("text:90%")!.y);
  expect(app.layout("text:20%")!.y).toBeLessThan(app.layout("text:90%")!.y);

  // Body-part desc reverses to RightFoot (90%) before Head (20%).
  await app.press("id:sort-body-desc");
  await app.waitUntil(() => app.layout("text:90%")!.y < app.layout("text:20%")!.y);
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);

  // Clearing sort restores original group ordering.
  await app.press("id:sort-clear");
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);
});

test("Home shows readable receiver model with ID and keeps Receivers section visible in bodyPart sort", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  const dongleLabel = "SlimeNRF Receiver ProMicro #2EEA292D0E56F7D4";
  const receiverRow = "id:home-receiver-row-2EEA292D0E56F7D4";

  // Default grouped view displays the readable receiver model + ID and hides the bodyPart Receivers section.
  await app.waitFor(`text:${dongleLabel}`);
  expect(app.shows("id:home-body-part-receivers")).toBe(false);

  // Switching to bodyPart sort keeps body-ordered trackers at the top and renders Receivers below them.
  await app.press("id:sort-body-asc");
  await app.waitFor("id:home-body-part-receivers");
  await app.waitFor("id:home-body-part-receivers >> text:devices-receivers");
  await app.waitFor(`${receiverRow} >> text:${dongleLabel}`);
  expect(app.layout("text:20%")!.y).toBeLessThan(app.layout("text:75%")!.y);
  expect(app.layout("text:75%")!.y).toBeLessThan(app.layout("text:90%")!.y);
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("id:home-body-part-receivers")!.y);
  expect(app.shows(`${receiverRow} >> label:tracker-connection-collapse`)).toBe(false);
  expect(app.shows(`${receiverRow} >> label:tracker-connection-expand`)).toBe(false);

  // Opening the receiver's live radio metrics chart from the Receivers section works.
  await app.press(`${receiverRow} >> label:tracker-connection-metrics`);
  await app.waitFor("label:home-settings-close");
  await app.press("label:home-settings-close");
  await app.waitUntil(() => !app.shows("label:home-settings-close"));

  // Pressing the receiver row navigates to the receiver detail route.
  await app.press(`${receiverRow} >> label:tracker-connection-dongle_settings`);
  await app.waitFor("text:route:/dongle/2EEA292D0E56F7D4");

  // Clearing sort hides the bodyPart Receivers section and restores grouped view.
  await app.press("id:sort-clear");
  await app.waitUntil(() => !app.shows("id:home-body-part-receivers"));
  expect(app.shows(`text:${dongleLabel}`)).toBe(true);
});
