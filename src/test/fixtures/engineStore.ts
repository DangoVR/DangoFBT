import {
  createEngineStore,
  type DangoFbtNativeBridge,
  type EngineStore,
  type OverviewDelta,
  type TrackerKeyId,
  type TrackerSummary,
} from "../../store";

export function createTestStore() {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  let deliverUi: ((state: { bvhRecording: boolean; themeId: "dango-dark"; locale: string; fastMode: boolean }) => void) | null = null;
  const dispatched: unknown[] = [];
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      return () => { deliverOverview = null; };
    },
    onUiState(listener) {
      deliverUi = listener;
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => { deliverUi = null; };
    },
    async dispatchCommand(command) {
      dispatched.push(command);
      return { kind: "Applied", acceptedRev: dispatched.length };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  };
  const store = createEngineStore(bridge);
  return {
    store,
    dispatched,
    pushOverview: (delta: OverviewDelta) => deliverOverview?.(delta),
    setFastMode: (fastMode: boolean) => deliverUi?.({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode }),
  };
}

export function mockStore(): EngineStore {
  let epoch = 3;
  const trackers = new Map<TrackerKeyId, TrackerSummary>([
    ["0:1", {
      key: { slot: 0, generation: 1 }, rowRevision: 1, tps: 100,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
    }],
    ["1:1", {
      key: { slot: 1, generation: 1 }, rowRevision: 1, tps: 0,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "11:22:33:44:55:66", sensorIndex: 0 } },
      status: { kind: "Disconnected" },
    }],
  ]);
  return {
    applyDelta: () => {},
    tracker: (key) => trackers.get(typeof key === "string" ? key : `${key.slot}:${key.generation}`),
    trackerKeys: () => [...trackers.keys()],
    trackersByKey: () => trackers,
    dongles: () => [],
    activeSettingsProfile: () => "default",
    activeUserProfile: () => "default",
    profileEpoch: () => epoch,
    checklistBits: () => 0,
    acceptedRevision: () => 1,
    appliedRevision: () => 1,
    durableRevision: () => 1,
    revisions: () => ({ accepted: 1, applied: 1, durable: 1 }),
    trackingPaused: () => false,
    bvhRecording: () => false,
    themeId: () => "dango-dark",
    locale: () => "en",
    fastMode: () => false,
    availableLocales: () => ["en", "zh-Hans"],
    setThemeId: () => {},
    setLocale: () => {},
    setFastMode: () => {},
    t: (key) => key,
    tRich: (key) => [{ kind: "Text", text: key }],
    requestReset: async () => ({ kind: "Applied", acceptedRev: 1 }),
    calibrateGlove: async () => { throw new Error("Unexpected glove calibration"); },
    assignTracker: async () => ({ kind: "Applied", acceptedRev: 1 }),
    swapTrackerAssignments: async () => { throw new Error("Unexpected assignment swap"); },
    setPauseTracking: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchSettingsProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    switchUserProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    toggleBvhRecording: async () => ({ kind: "Applied", acceptedRev: 1 }),
    startHeightCalibration: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recenterMocap: async () => ({ kind: "Applied", acceptedRev: 1 }),
    dispose: () => {},
  };
}
