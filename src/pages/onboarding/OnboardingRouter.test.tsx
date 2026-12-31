import { cleanup, host, mount, nativeModule, signal, Storage, Text } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import type { OverviewDelta, TrackerSummary, Translate } from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { Button } from "../../ui";
import {
  createDeviceManagementController, type DeviceAction, type DeviceManagementBridge, type DeviceManagementSnapshot,
  type PairedTrackerNotice, type ReceiverManagementSnapshot,
} from "../../store/deviceManagement";
import { createRouter } from "../../store/router";
import { applyDangoFbtTheme } from "../../themes/presets";
import { computeWelcomeIllustrationLayout, OnboardingRouter } from "./OnboardingRouter";
import { evaluateStageReadiness, resolveSmartStartStage } from "./wizardStages";

const receiver: ReceiverManagementSnapshot = {
  serial: "RX42", online: true, firmwareVersion: null, pairing: "idle", rssiScan: "idle",
  channel: { currentChannel: null, autoChannel: null, onlineTrackers: 0 },
  capabilities: {
    family: "slimeNrfCustom", pairing: { fullBinary: { maxSlots: 20 } }, channel: "none",
    rssiScan: "unsupported", autoChannel: "unsupported", trackerEvents: true, firmwareUpdate: "none",
    channels: { mainHidOut: true, hidConsole: false, cdcSerial: false, remoteForwarded: false },
    actions: { reboot: false, enterDfu: false, clearAllPairings: false, relayDiag: false },
    remoteTrackerCommands: {
      identify: true, unpair: false, scanImu: false, fusionReset: false, calZro: false, calAccel: false,
      calGyroSens: false, magToggle: false, magCal: false, magAuto: false, tcalSettings: false, tcalHeat: false,
      resetScopes: false, enterDfuUf2: false, enterDfuBle: false, womSleep: false, womTimeout: false, shutdown: false, reboot: false,
      testMode: false, tdma: false, meow: false,
    },
  },
};
const notice: PairedTrackerNotice = { persistentId: "hid:00010203ABCE", rfAddr: [0, 1, 2, 3, 171, 206], slot: 4 };
const inventory: DeviceManagementSnapshot = { receivers: [receiver], trackers: [], untrackedDevices: [] };

function DongleFixture() {
  applyDangoFbtTheme("dango-dark");
  const router = createRouter("/onboarding/home", host.params.compact ? 390 : 960);
  if (!host.params.home) router.navigate(host.params.chooser ? "/onboarding/add-trackers" : "/onboarding/dongle", { alonePage: !!host.params.alone });
  const t: Translate = (key, args) => [key, ...Object.values(args ?? {})].join(" ");
  const fixture = createTestStore();
  const store = { ...fixture.store, t };
  cleanup(host.on<OverviewDelta>("overview", fixture.pushOverview));
  const pendingWifi = signal(0);
  cleanup(host.on<number>("pendingWifi", (count) => pendingWifi.set(count)));
  const allowLeave = signal(!host.params.block);
  cleanup(host.on<boolean>("allow", (allow) => allowLeave.set(allow)));
  cleanup(host.on("logo", () => router.navigate("/onboarding/done", { replace: true })));
  cleanup(router.registerBeforeNavigate!(async () => router.route() !== "/onboarding/body-proportions/game-offsets" || allowLeave()));
  const actions: DeviceAction[] = [];
  let first = true;
  const bridge: Pick<DeviceManagementBridge, "inspect" | "onSnapshot" | "executeAction"> = {
    onSnapshot(listener) {
      listener({ ...inventory, receivers: [] });
      return host.on<DeviceManagementSnapshot>("snapshot", listener);
    },
    async inspect() {
      if (host.params.retry && first) {
        first = false;
        throw new Error("device response timed out");
      }
      return inventory;
    },
    async executeAction(action) {
      actions.push(action);
      await Storage.setItem("actions", JSON.stringify(actions));
      if (host.params.delay && actions.length === 1) {
        await new Promise<void>((resolve) => {
          const stop = host.on("ack", () => { stop(); resolve(); });
        });
      }
      return "accepted";
    },
  };
  const controller = createDeviceManagementController(bridge as DeviceManagementBridge);
  cleanup(controller.dispose);
  return (
    <If when={router.route() !== "/"} else={<Text>Home</Text>}>
      <OnboardingRouter store={store} router={router} alonePage={router.alonePage()}
        pendingWifiCount={pendingWifi()} renderPendingWifi={() => <Button label="Approve tracker" onPress={() => pendingWifi.set(0)} />}
        setupWizardHandled={!!host.params.returning} mountingMethod={host.params.mounted ? "manual" : "unknown"}
        proportionsReady={!!host.params.measured} mocapMode={!!host.params.mocap}
        deviceMgmt={host.params.absent ? undefined : controller}
        onComplete={async (outcome) => { await Storage.setItem("outcome", JSON.stringify(outcome)); }}
        onLocaleChange={(locale) => void Storage.setItem("locale", locale)}
        renderHandoff={(step) => (
          <>
            <Text>{step.route}</Text>
            <If when={step.route === "/onboarding/mounting/choose"}>
              <Button label="Manual" onPress={() => router.navigate("/onboarding/mounting/manual")} />
            </If>
            <If when={step.route === "/onboarding/mounting/manual"}>
              <Button label="Apply mounting" onPress={() => step.bindNextEnabled?.(() => true)} />
            </If>
            <If when={step.route === "/onboarding/body-proportions/scaled"}>
              <If when={step.showGameOffsets}><Text>Game fit available</Text></If>
              <Button label="Measure" onPress={() => step.bindNextEnabled?.(() => true)} />
              <Button label="Manual" onPress={() => router.navigate("/onboarding/body-proportions/manual")} />
            </If>
          </>
        )} />
    </If>
  );
}

function intersects(
  a: { x: number; y: number; width: number; height: number },
  b: { x: number; y: number; width: number; height: number },
): boolean {
  return a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
}

if (host.params.onboardingDongleFixture) {
  mount(() => <Window id="main" title="Onboarding"><DongleFixture /></Window>);
} else {
  const { expect, open, test } = nativeModule<typeof Testing>("nsh/test");
  const wizard = (params: Record<string, boolean> = {}) => open("./OnboardingRouter.test.tsx", {
    width: params.compact ? 390 : 960, height: 800, platform: params.android ? "android" : "linux", reducedMotion: true,
    host: { params: { ...params, onboardingDongleFixture: true } },
  });
  const commands = (app: Testing.App) => JSON.parse(app.storage().actions ?? "[]");
  const start = { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: null } } } };
  const stop = { receiver: { receiverSerial: "RX42", action: "stopPairing" } };
  const active = { receiverSerial: "RX42", startedAtMs: 20, targetCount: null, newlyPaired: [notice] };

  const tracker: TrackerSummary = {
    key: { slot: 1, generation: 1 }, rowRevision: 1, status: { kind: "Active", status: "Ok" }, tps: 60,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", sensorIndex: 0, deviceMacOrHost: "tracker" } },
  };
  const assigned: TrackerSummary = { ...tracker, assignedBone: "Hip", rowRevision: 2 };
  const overview = (app: Testing.App, updatedTrackers: TrackerSummary[], checklistBits = 0) =>
    app.host.send("overview", { initial: true, updatedTrackers, removedTrackers: [], checklistBits });
  const scaled = "/onboarding/body-proportions/scaled";
  const editor = "/onboarding/body-proportions/game-offsets";

  test("Mounting needs a known method and neither pending checklist bit; empty hardware never counts as assigned", () => {
    const setup = { online: 2, assigned: 2, pairedReceiver: false, mountingMethod: "step", checklistBits: 0, usageReady: true, proportionsReady: true };
    for (const checklistBits of [1 << 5, 1 << 6]) {
      expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, checklistBits })).id).toBe("mounting");
    }
    expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, mountingMethod: "unknown" })).id).toBe("mounting");
    expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, checklistBits: 1 << 7 })).id).toBe("proportions");
    expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, usageReady: false })).id).toBe("usage");
    expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, online: 0, assigned: 0, pairedReceiver: true })).id).toBe("assign");
    expect(resolveSmartStartStage(evaluateStageReadiness({ ...setup, online: 0, assigned: 0 })).id).toBe("connect");
  });

  test("Fresh setup locks later stages, discovers hardware live and skips only fully restored assignments", async () => {
    const app = await wizard({ home: true });
    expect(app.shows("id:onboarding-hub-summary")).toBe(false);
    await app.press("id:onboarding-start");
    await app.press("id:onboarding-stage-mounting");
    await app.waitFor("id:onboarding-stage-locked");
    expect(app.shows("id:onboarding-next")).toBe(false);
    await app.host.send("snapshot", inventory);
    await app.waitFor("id:onboarding-detected-dongle-slime");
    await app.host.send("pendingWifi", 1);
    await app.waitFor("id:onboarding-detected-wifi-slime");
    await app.press("id:onboarding-slime-set-wifi-slime");
    await app.press("Approve tracker");
    expect(app.shows("Approve tracker")).toBe(false);
    await app.press("id:onboarding-back");
    expect(app.shows("id:onboarding-detected-wifi-slime")).toBe(false);
    await overview(app, [assigned]);
    await app.waitFor("onboarding-wizard-detected 1 onboarding-stage-mounting");
    expect(app.shows("id:onboarding-stage-locked")).toBe(false);
    await app.press("id:onboarding-next");
    await app.waitFor("/onboarding/mounting/choose");
    await app.press("id:onboarding-review-skipped");
    await app.waitFor("/onboarding/trackers-assign");
    await overview(app, []);
    await app.press("id:onboarding-stage-mounting");
    await app.waitFor("/onboarding/mounting/choose");
    await app.press("id:onboarding-back");
    await app.waitFor("/onboarding/trackers-assign");
    await app.press("id:onboarding-stage-connect");
    await overview(app, [assigned, { ...tracker, key: { slot: 2, generation: 1 } }]);
    await app.press("id:onboarding-next");
    await app.waitFor("/onboarding/trackers-assign");
  });

  test("Compact stage picker keeps Escape local and lets a returning user jump to any stage", async () => {
    const app = await wizard({ returning: true, home: true, compact: true });
    await app.press("id:onboarding-jump-connect");
    expect(app.layout("id:onboarding-stage-picker")!.height).toBeGreaterThanOrEqual(48);
    await app.press("id:onboarding-stage-picker");
    await app.waitFor("id:onboarding-stage-usage");
    await app.keyboard.press("escape");
    expect(app.dialogs()).toHaveLength(0);
    expect(app.shows("id:onboarding-stage-usage")).toBe(false);
    await app.press("id:onboarding-stage-picker");
    await app.press("id:onboarding-stage-usage");
    await app.waitFor("id:onboarding-usage-vr");
    await app.press("id:onboarding-back");
    await app.waitFor("id:onboarding-slime-set-butterfly");
  });

  test("Android Back dismisses the stage sheet and VR continues without a SteamVR question", async () => {
    const app = await wizard({ home: true, mounted: true, compact: true, android: true });
    await app.press("id:onboarding-jump-usage");
    await app.press("id:onboarding-stage-picker");
    await app.waitFor("id:onboarding-stage-assign");
    await app.back();
    expect(app.shows("id:onboarding-stage-assign")).toBe(false);
    await app.press("id:onboarding-usage-vr");
    await app.waitFor(scaled);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.waitFor("id:onboarding-bridge");
    await app.press("id:onboarding-next");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "completed", usage: "vr-gaming", runtime: "standalone" });
  });

  test("A remembered assignment resumes at pending mounting, preserves the scenario and resets delegated readiness", async () => {
    const app = await wizard({ home: true, returning: true, mounted: true, measured: true, mocap: true });
    await overview(app, [assigned], 1 << 6);
    await app.waitFor("onboarding-wizard-resume onboarding-stage-mounting");
    await app.press("id:onboarding-start");
    await app.press("Manual");
    expect(app.accessibility("id:onboarding-next")?.disabled).toBe(true);
    await app.press("Apply mounting");
    await app.press("id:onboarding-next");
    await app.waitFor(scaled);
    expect(app.shows("Game fit available")).toBe(false);
    await app.press("Measure");
    await app.press("Manual");
    await app.waitFor("/onboarding/body-proportions/manual");
    expect(app.accessibility("id:onboarding-next")?.disabled).toBe(true);
    await app.press("id:onboarding-back");
    await app.waitFor(scaled);
    expect(app.accessibility("id:onboarding-next")?.disabled).toBe(true);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "completed" });
  });

  test("A paired receiver resumes at assignment; a headset cannot stand in for an IMU", async () => {
    const app = await wizard({ home: true });
    await overview(app, [{ ...assigned, identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "hmd" } } }]);
    expect(app.shows("id:onboarding-hub-summary")).toBe(false);
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, channel: { ...receiver.channel, onlineTrackers: 1 } }] });
    await app.waitFor("onboarding-wizard-resume onboarding-stage-assign");
    await app.press("id:onboarding-start");
    await app.waitFor("/onboarding/trackers-assign");
  });

  test("Mocap asks for playspace before physical setup and finishes without game fitting", async () => {
    const app = await wizard({ home: true, mounted: true });
    await overview(app, [assigned]);
    await app.press("id:onboarding-start");
    await app.press("id:onboarding-usage-mocap");
    expect(app.accessibility("id:onboarding-next")?.disabled).toBe(true);
    await app.press("onboarding-quiz-mocap_preferences-head_tracker-no");
    await app.press("onboarding-quiz-mocap_preferences-playspace-standing");
    await app.press("id:onboarding-next");
    await app.waitFor(scaled);
    expect(app.shows("Game fit available")).toBe(false);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "completed", usage: "mocap", playspace: "standing", headTracker: "none" });
  });

  test("VR keeps physical setup first, offers game fitting and waits for the async editor guard", async () => {
    const app = await wizard({ home: true, mounted: true, block: true });
    await app.press("id:onboarding-jump-usage");
    await app.press("id:onboarding-usage-vr");
    await app.press("id:onboarding-runtime-standalone");
    await app.waitFor(scaled);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.waitFor("id:onboarding-bridge");
    await app.press("id:onboarding-back");
    await app.waitFor(scaled);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.press("id:onboarding-game-fit");
    await app.waitFor(editor);
    await app.press("id:onboarding-stage-connect");
    await app.press("id:onboarding-back");
    await app.press("id:onboarding-next");
    expect(app.shows(editor)).toBe(true);
    expect(app.storage().outcome).toBe(undefined);
    await app.host.send("allow", true);
    await app.press("id:onboarding-next");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "completed", usage: "vr-gaming", runtime: "standalone" });
  });

  test("Reviewing a saved VR setup can finish at the bridge without rewriting the saved usage", async () => {
    const app = await wizard({ home: true, returning: true, mounted: true, measured: true });
    await overview(app, [assigned]);
    await app.waitFor("onboarding-wizard-review");
    await app.press("id:onboarding-start");
    await app.waitFor(scaled);
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.waitFor("id:onboarding-bridge");
    await app.press("id:onboarding-next");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "completed" });
  });

  test("An accepted logo exit after a cancelled editor finish skips rather than saving the quiz", async () => {
    const app = await wizard({ home: true, returning: true, block: true });
    await app.press("id:onboarding-jump-proportions");
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.press("id:onboarding-game-fit");
    await app.press("id:onboarding-next");
    expect(app.storage().outcome).toBe(undefined);
    await app.host.send("allow", true);
    await app.host.send("logo");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "skipped" });
  });

  test("Confirming Skip still requires the editor's leave guard to allow navigation", async () => {
    const app = await wizard({ home: true, returning: true, block: true });
    await app.press("id:onboarding-jump-proportions");
    await app.press("Measure");
    await app.press("id:onboarding-next");
    await app.press("id:onboarding-game-fit");
    app.onDialog((dialog) => dialog.buttons[1] ?? null);
    await app.press("id:onboarding-skip");
    expect(app.shows(editor)).toBe(true);
    expect(app.storage().outcome).toBe(undefined);
    await app.host.send("allow", true);
    await app.press("id:onboarding-skip");
    await app.waitFor("Home");
    expect(JSON.parse(app.storage().outcome!)).toEqual({ kind: "skipped" });
  });

  test("Adding a second tracker type stays in the wizard without a modal", async () => {
    const app = await wizard();
    await app.press("id:onboarding-add-type");
    await app.press("id:onboarding-slime-set-dongle-slime");
    await app.press("onboarding-dongle-skip");
    await app.waitFor("/onboarding/trackers-assign");
    expect(app.dialogs()).toHaveLength(0);
  });

  test("Skipping connection keeps the wizard running and opens assignment", async () => {
    const app = await wizard();
    await app.waitFor("onboarding-dongle-skip");
    expect(app.shows("onboarding-continue")).toBe(false);
    await app.press("onboarding-dongle-skip");
    expect(app.texts()).toContain("/onboarding/trackers-assign");
    expect(commands(app)).toEqual([]);
  });

  test("Plug, refresh, pair and identify a live arrival before continuing to assignment", async () => {
    const app = await wizard({ retry: true });
    await app.waitFor("onboarding-dongle-plug");
    expect(app.shows("onboarding-wifi_creds-dongle-wip")).toBe(false);
    await app.press("id:onboarding-dongle-refresh");
    expect(app.shows("devices-error-timeout")).toBe(true);
    await app.press("id:onboarding-dongle-refresh");
    expect(app.shows("devices-error-timeout")).toBe(false);
    expect(app.shows("RX42")).toBe(true);
    expect(app.shows("devices-family-custom")).toBe(true);
    expect(app.shows("text:dongle-settings-paired_trackers: 0")).toBe(true);
    expect(app.shows("onboarding-dongle-skip")).toBe(true);
    expect(app.shows("onboarding-continue")).toBe(false);
    await app.press("id:onboarding-pair-start-RX42");
    expect(app.shows("id:onboarding-pair-start-RX42")).toBe(false);
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing: { active } }] });
    await app.waitFor("onboarding-dongle-ready 1");
    expect(app.shows("onboarding-dongle-skip")).toBe(false);
    expect(app.shows(`text:${notice.persistentId}`)).toBe(true);
    await app.press(`id:onboarding-identify-${notice.persistentId}`);
    await app.press("onboarding-continue");
    expect(app.texts()).toContain("/onboarding/trackers-assign");
    expect(commands(app)).toEqual([
      start, { tracker: { target: { wireless: { ...notice, receiverSerial: "RX42" } }, action: "identify" } }, stop,
    ]);
  });

  test("Read-only receivers use physical instructions and report connected trackers without commands", async () => {
    const app = await wizard({ alone: true });
    for (const pairing of ["physicalButtonOnly", "clearOnlyV3", "none"]) {
      await app.host.send("snapshot", { ...inventory, receivers: [{
        ...receiver, capabilities: { ...receiver.capabilities, pairing }, channel: { ...receiver.channel, onlineTrackers: 2 },
      }] });
      expect(app.shows("onboarding-dongle-manual")).toBe(true);
      expect(app.shows("onboarding-dongle-ready 2")).toBe(true);
      expect(app.shows("id:onboarding-pair-start-RX42")).toBe(false);
    }
    await app.press("id:onboarding-dongle-continue");
    expect(app.shows("Home")).toBe(true);
    expect(commands(app)).toEqual([]);
  });

  test("Standalone chooser opens the receiver step without a controller and can skip connection", async () => {
    const app = await wizard({ alone: true, chooser: true, absent: true });
    expect(app.shows("onboarding-wifi_creds-dongle-wip")).toBe(false);
    await app.press("id:onboarding-add-dongle");
    await app.waitFor("onboarding-dongle-plug");
    expect(app.shows("onboarding-wifi_creds-dongle-wip")).toBe(false);
    expect(app.shows("id:onboarding-dongle-refresh")).toBe(false);
    expect(app.shows("id:onboarding-stage-connect")).toBe(false);
    expect(app.shows("id:onboarding-skip")).toBe(false);
    await app.press("onboarding-dongle-skip");
    expect(app.shows("Home")).toBe(true);
  });

  test("Leaving before start is acknowledged stops pairing once the receiver accepts", async () => {
    const app = await wizard({ alone: true, delay: true });
    await app.host.send("snapshot", inventory);
    await app.press("id:onboarding-pair-start-RX42");
    await app.press("id:onboarding-dongle-continue");
    expect(commands(app)).toEqual([start]);
    await app.host.send("ack");
    expect(commands(app)).toEqual([start, stop]);
  });

  test("Stopping explicitly prevents a second stop on leave", async () => {
    const app = await wizard({ alone: true });
    await app.host.send("snapshot", inventory);
    await app.press("id:onboarding-pair-start-RX42");
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing: { active } }] });
    await app.press("id:onboarding-pair-stop-RX42");
    for (const pairing of ["completed", "idle"]) {
      await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing }] });
      expect(app.shows("onboarding-dongle-ready 1")).toBe(true);
      expect(app.shows("onboarding-continue")).toBe(true);
      expect(app.shows(`id:onboarding-identify-${notice.persistentId}`)).toBe(false);
    }
    await app.press("id:onboarding-dongle-continue");
    expect(commands(app)).toEqual([start, stop]);
  });

  test("A previous arrival cannot mark a different or reconnected receiver ready", async () => {
    const app = await wizard();
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing: { active } }] });
    await app.host.send("snapshot", inventory);
    expect(app.shows("onboarding-dongle-ready 1")).toBe(true);
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, serial: "RX43" }] });
    expect(app.shows("onboarding-dongle-skip")).toBe(true);
    await app.host.send("snapshot", { ...inventory, receivers: [] });
    expect(app.shows("onboarding-dongle-plug")).toBe(true);
    await app.host.send("snapshot", inventory);
    expect(app.shows("onboarding-continue")).toBe(false);
    expect(app.shows("id:onboarding-pair-start-RX42")).toBe(true);
  });

  test("computeWelcomeIllustrationLayout switches cleanly between framed desktop and stacked compact modes", () => {
    const desktop = computeWelcomeIllustrationLayout(1280, 704);
    expect(desktop.mode).toBe("framed");
    expect(desktop.mascotWidth).toBeGreaterThanOrEqual(300);
    expect(desktop.mascotHeight).toBeGreaterThanOrEqual(200);
    expect(desktop.familyWidth).toBeGreaterThanOrEqual(400);
    expect(Math.abs(desktop.mascotWidth / desktop.mascotHeight - 883 / 614)).toBeLessThan(0.02);
    expect(Math.abs(desktop.familyWidth / desktop.familyHeight - 1269 / 332)).toBeLessThan(0.05);

    const shortDesktop = computeWelcomeIllustrationLayout(1280, 340);
    expect(shortDesktop.mode).toBe("stacked");

    const mobile = computeWelcomeIllustrationLayout(390, 740);
    expect(mobile.mode).toBe("stacked");
    expect(mobile.mascotWidth + mobile.familyWidth + 16).toBeLessThanOrEqual(390);
  });

  test("Welcome screen frames mascot and dango group along a shared floor without overlapping controls", async () => {
    for (const size of [{ width: 1280, height: 800 }, { width: 840, height: 640 }]) {
      const app = await open("../../test/fixtures/configuredApp.tsx", {
        ...size,
        platform: "linux",
        reducedMotion: true,
        host: { params: { startInSetup: true } },
      });
      await app.waitFor("id:onboarding-home-mascot");
      await app.waitFor("id:onboarding-home-family");

      const mascot = app.layout("id:onboarding-home-mascot")!;
      const family = app.layout("id:onboarding-home-family")!;
      const startBtn = app.layout("id:onboarding-start")!;
      const langSelect = app.layout("id:onboarding-language")!;

      expect(mascot.width).toBeGreaterThanOrEqual(size.width >= 1200 ? 300 : 190);
      expect(mascot.height).toBeGreaterThanOrEqual(size.width >= 1200 ? 200 : 130);
      expect(family.width).toBeGreaterThanOrEqual(size.width >= 1200 ? 360 : 220);
      expect(mascot.x + mascot.width).toBeLessThan(startBtn.x);
      expect(Math.abs((mascot.y + mascot.height) - (family.y + family.height))).toBeLessThanOrEqual(2);
      expect(intersects(mascot, startBtn)).toBe(false);
      expect(intersects(mascot, langSelect)).toBe(false);
      expect(intersects(family, startBtn)).toBe(false);
      expect(intersects(family, langSelect)).toBe(false);
    }
  });

  test("compact mobile Welcome screen stacks illustrations below CTA and Slime Set cards size tracker art cleanly", async () => {
    const mobile = await open("../../test/fixtures/configuredApp.tsx", {
      width: 390,
      height: 844,
      platform: "linux",
      reducedMotion: true,
      host: { params: { startInSetup: true } },
    });
    await mobile.waitFor("id:onboarding-home-mascot");
    await mobile.waitFor("id:onboarding-home-family");

    const mascot = mobile.layout("id:onboarding-home-mascot")!;
    const family = mobile.layout("id:onboarding-home-family")!;
    const startBtn = mobile.layout("id:onboarding-start")!;
    expect(mascot.y).toBeGreaterThanOrEqual(startBtn.y + startBtn.height);
    expect(family.x + family.width).toBeLessThanOrEqual(390);
    expect(Math.abs((mascot.y + mascot.height) - (family.y + family.height))).toBeLessThanOrEqual(2);

    await mobile.press("id:onboarding-start");
    await mobile.waitFor("id:onboarding-slime-set-slime-v1");
    const regularCard = mobile.layout("id:onboarding-slime-set-slime-v1")!;
    const butterflyCard = mobile.layout("id:onboarding-slime-set-butterfly")!;
    expect(regularCard.height).toBeGreaterThanOrEqual(160);
    expect(butterflyCard.height).toBeGreaterThanOrEqual(160);
  });
}
