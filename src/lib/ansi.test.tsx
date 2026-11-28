import { expect, test } from "nsh/test";
import {
  ansiIndexedToCss,
  DEFAULT_ANSI_STYLE,
  hasAnsi,
  isDefaultAnsiStyle,
  parseAnsiSpans,
  resolveAnsiSpanStyle,
  stripAnsi,
} from "./ansi";
import {
  createEngineStore,
  type DiscoveredOfficialConfig,
  type OfficialImportOptions,
  type OfficialImportResult,
  type OverviewDelta,
  type SlimeNativeBridge,
} from "../store";
import { formatSerialPlainText, SerialSettings } from "../pages/settings/UtilitiesSettings";
import { OfficialConfigImportCard } from "../pages/settings/OfficialConfigImportCard";
import type { SerialLine, SerialState, SettingsBackend } from "../pages/settings/settingsBackend";

function createMockStore(
  overrides?: Partial<SlimeNativeBridge> & {
    discoverOfficialConfigs?: () => Promise<readonly DiscoveredOfficialConfig[]>;
    importOfficialConfigPath?: (
      path: string,
      options: OfficialImportOptions,
    ) => Promise<OfficialImportResult>;
    importOfficialConfigContent?: (
      fileName: string,
      content: string,
      options: OfficialImportOptions,
    ) => Promise<OfficialImportResult>;
  },
) {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  const bridge: SlimeNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      listener({
        initial: true,
        revisions: { accepted: 1, applied: 1, durable: 1 },
        profileEpoch: 1,
        activeSettingsProfile: "default",
        activeUserProfile: "default",
        updatedTrackers: [],
        removedTrackers: [],
      });
      return () => {
        deliverOverview = null;
      };
    },
    onUiState(listener) {
      listener({
        trackingPaused: false,
        bvhRecording: false,
        themeId: "slime",
        locale: "en",
        fastMode: false,
      });
      return () => {};
    },
    async dispatchCommand() {
      return { kind: "Applied", acceptedRev: 2 };
    },
    format: (_locale, key, args) => {
      if (!args) return key;
      const pairs = Object.entries(args)
        .map(([k, v]) => `${k}=${v}`)
        .join(",");
      return `${key}(${pairs})`;
    },
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
    ...overrides,
  };
  const store = createEngineStore({
    ...bridge,
    discoverOfficialConfigs: overrides?.discoverOfficialConfigs,
    importOfficialConfigPath: overrides?.importOfficialConfigPath,
    importOfficialConfigContent: overrides?.importOfficialConfigContent,
  });
  return {
    store,
    pushOverview: (delta: OverviewDelta) => deliverOverview?.(delta),
  };
}

test("parseAnsiSpans decodes 16-color, 256-color, 24-bit RGB, attributes, and selective resets", () => {
  const zephyrLine =
    "\x1b[1;31m<err> imu: fault\x1b[22;2;3;4;38;5;208m <wrn>\x1b[22;23;24;7;48;2;16;32;64m inv\x1b[27;39;49m plain\x1b[0m";
  expect(hasAnsi(zephyrLine)).toBe(true);
  expect(hasAnsi("plain line")).toBe(false);

  const spans = parseAnsiSpans(zephyrLine);
  expect(spans.length).toBe(4);

  expect(spans[0]!.text).toBe("<err> imu: fault");
  expect(spans[0]!.style.bold).toBe(true);
  expect(spans[0]!.style.fg).toEqual({ kind: "indexed", index: 1 });

  expect(spans[1]!.text).toBe(" <wrn>");
  expect(spans[1]!.style.bold).toBe(false);
  expect(spans[1]!.style.dim).toBe(true);
  expect(spans[1]!.style.italic).toBe(true);
  expect(spans[1]!.style.underline).toBe(true);
  expect(spans[1]!.style.fg).toEqual({ kind: "indexed", index: 208 });

  const resolvedDim = resolveAnsiSpanStyle(spans[1]!.style, {
    defaultFg: "#ffffff",
    defaultBg: "#00101c",
  });
  expect(resolvedDim.opacity).toBe(0.65);
  expect(resolvedDim.fontStyle).toBe("italic");
  expect(resolvedDim.textDecorationLine).toBe("underline");

  expect(spans[2]!.text).toBe(" inv");
  expect(spans[2]!.style.dim).toBe(false);
  expect(spans[2]!.style.italic).toBe(false);
  expect(spans[2]!.style.underline).toBe(false);
  expect(spans[2]!.style.inverse).toBe(true);
  expect(spans[2]!.style.bg).toEqual({ kind: "rgb", r: 16, g: 32, b: 64 });

  // Inverse swaps resolved foreground and background colors.
  const resolvedInv = resolveAnsiSpanStyle(spans[2]!.style, {
    defaultFg: "#ffffff",
    defaultBg: "#00101c",
  });
  expect(resolvedInv.color).toBe("rgb(16, 32, 64)");
  expect(resolvedInv.backgroundColor).toBe(ansiIndexedToCss(208, false));

  expect(spans[3]!.text).toBe(" plain");
  expect(spans[3]!.style).toEqual(DEFAULT_ANSI_STYLE);
  expect(isDefaultAnsiStyle(spans[3]!.style)).toBe(true);
});

test("parseAnsiSpans supports bright 16-color, 256 grayscale, colon SGR, and strips CSI/OSC/DCS control noise", () => {
  const brightAndGray = "\x1b[90;107mdebug\x1b[38;5;244;48;5;232m gray\x1b[0m";
  const bgSpans = parseAnsiSpans(brightAndGray);
  expect(bgSpans.length).toBe(2);
  expect(bgSpans[0]!.style.fg).toEqual({ kind: "indexed", index: 8 });
  expect(bgSpans[0]!.style.bg).toEqual({ kind: "indexed", index: 15 });
  expect(bgSpans[1]!.style.fg).toEqual({ kind: "indexed", index: 244 });
  expect(bgSpans[1]!.style.bg).toEqual({ kind: "indexed", index: 232 });
  expect(ansiIndexedToCss(232, false)).toBe("rgb(8, 8, 8)");

  const noisy =
    "\x1b]0;Zephyr Shell\x07\x1b[2J\x1b[H\x1bP1$r0m\x1b\\\x1b[38:2::12:34:56;48:5:93mprompt\x1b[m\x1b[?25h";
  expect(stripAnsi(noisy)).toBe("prompt");

  const spans = parseAnsiSpans(noisy);
  expect(spans.length).toBe(1);
  expect(spans[0]!.text).toBe("prompt");
  expect(spans[0]!.style.fg).toEqual({ kind: "rgb", r: 12, g: 34, b: 56 });
  expect(spans[0]!.style.bg).toEqual({ kind: "indexed", index: 93 });

  // Out-of-range RGB channel must consume all 3 slots without turning trailing '1' into bold.
  const malformedRgb = parseAnsiSpans("\x1b[32m\x1b[38;2;999;0;1mstill green");
  expect(malformedRgb.length).toBe(1);
  expect(malformedRgb[0]!.style.bold).toBe(false);
  expect(malformedRgb[0]!.style.fg).toEqual({ kind: "indexed", index: 2 });
});

test("SerialSettings plain-text formatter strips Zephyr SGR codes and subscribes cleanly", () => {
  const initialLines: readonly SerialLine[] = [
    { id: "1", text: "\x1b[1;31m<err> esb_event: packet timeout\x1b[0m" },
    { id: "2", text: "\x1b[0m<inf> esb_event: Total TPS: 12\x1b[0m" },
    { id: "3", text: "\x1b[32muart:~$ \x1b[mstatus ok" },
  ];

  expect(formatSerialPlainText(initialLines)).toBe(
    "<err> esb_event: packet timeout\n<inf> esb_event: Total TPS: 12\nuart:~$ status ok",
  );
  expect(formatSerialPlainText(initialLines, "tps")).toBe("<inf> esb_event: Total TPS: 12");

  const { store } = createMockStore();
  let subscribed = false;
  const settings: SettingsBackend = {
    observeSerial(listener) {
      subscribed = true;
      const snapshot: SerialState = {
        ports: [{ id: "COM5", label: "COM5 — SlimeNRF Receiver", commands: ["reboot", "wifi-scan"] }],
        selection: null,
        openedPort: { id: "COM5", label: "COM5 — SlimeNRF Receiver", commands: ["reboot", "wifi-scan"] },
        lines: initialLines,
      };
      listener(snapshot);
      return () => {
        subscribed = false;
      };
    },
  };

  const view = <SerialSettings store={store} settings={settings} />;
  expect(view).toBeTruthy();
  expect(subscribed).toBe(true);
  store.dispose();
});

test("EngineStore and OfficialConfigImportCard discover and import SlimeVR configurations", async () => {
  const calls: Array<{ kind: "path" | "content"; target: string; options: OfficialImportOptions }> = [];

  const discoveredFixtures: readonly DiscoveredOfficialConfig[] = [
    {
      path: "/home/user/.config/dev.slimevr.SlimeVR/vrconfig.yml",
      label: "Official Classic SlimeVR (v15)",
      kind: "vrconfig-yml",
      modifiedUnixSecs: 1_700_000_000,
      summary: {
        kind: "vrconfig-yml",
        modelVersion: 15,
        userHeightM: 1.70,
        customBoneCount: 16,
        assignedTrackerCount: 6,
        totalTrackerCount: 6,
        allowedUdpCount: 2,
        stayAlignedPoseCount: 2,
        settingsProfileNames: ["default"],
        userProfileNames: ["default"],
        vrcOscEnabled: true,
        vmcEnabled: false,
        stayAlignedEnabled: true,
      },
    },
  ];

  const makeResult = (options: OfficialImportOptions): OfficialImportResult => ({
    activeSettingsProfile: options.createNewProfile ? (options.profileName ?? "imported") : "default",
    activeUserProfile: options.createNewProfile ? (options.profileName ?? "imported") : "default",
    importedSettingsProfiles: [options.createNewProfile ? (options.profileName ?? "imported") : "default"],
    importedUserProfiles: [options.createNewProfile ? (options.profileName ?? "imported") : "default"],
    summary: discoveredFixtures[0]!.summary,
  });

  const { store } = createMockStore({
    async discoverOfficialConfigs() {
      return discoveredFixtures;
    },
    async importOfficialConfigPath(path, options) {
      calls.push({ kind: "path", target: path, options });
      return makeResult(options);
    },
    async importOfficialConfigContent(fileName, _content, options) {
      calls.push({ kind: "content", target: fileName, options });
      return makeResult(options);
    },
  });

  const found = await store.discoverOfficialConfigs!();
  expect(found.length).toBe(1);
  expect(found[0]!.summary.customBoneCount).toBe(16);

  const activeImport = await store.importOfficialConfigPath!(found[0]!.path, {
    createNewProfile: false,
    profileName: null,
  });
  expect(activeImport.activeUserProfile).toBe("default");

  const profileImport = await store.importOfficialConfigContent!(
    "vrconfig.yml",
    "modelVersion: 15\n",
    { createNewProfile: true, profileName: "classic" },
  );
  expect(profileImport.activeSettingsProfile).toBe("classic");
  expect(profileImport.activeUserProfile).toBe("classic");
  expect(calls.length).toBe(2);

  const card = <OfficialConfigImportCard store={store} />;
  expect(card).toBeTruthy();
  store.dispose();
});
