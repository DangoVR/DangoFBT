import { cleanup, host, mount, nativeModule, Storage, Text } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import type { EngineStore, Translate } from "../../store";
import {
  createDeviceManagementController, type DeviceAction, type DeviceManagementBridge, type DeviceManagementSnapshot,
  type PairedTrackerNotice, type ReceiverManagementSnapshot,
} from "../../store/deviceManagement";
import { createRouter } from "../../store/router";
import { applyDangoFbtTheme } from "../../themes/presets";
import { computeWelcomeIllustrationLayout, OnboardingRouter } from "./OnboardingRouter";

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
  const router = createRouter("/onboarding/home", 960);
  router.navigate(host.params.chooser ? "/onboarding/add-trackers" : "/onboarding/dongle", { alonePage: !!host.params.alone });
  const t: Translate = (key, args) => [key, ...Object.values(args ?? {})].join(" ");
  const store: Pick<EngineStore, "t" | "dongles" | "trackerKeys"> = { t, dongles: () => [], trackerKeys: () => [] };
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
      <OnboardingRouter store={store as EngineStore} router={router} alonePage={router.alonePage()}
        deviceMgmt={host.params.absent ? undefined : controller} onComplete={() => router.navigate("/")}
        onLocaleChange={(locale) => void Storage.setItem("locale", locale)} renderHandoff={(step) => <Text>{step.route}</Text>} />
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
    width: 960, height: 800, platform: "linux", reducedMotion: true,
    host: { params: { ...params, onboardingDongleFixture: true } },
  });
  const commands = (app: Testing.App) => JSON.parse(app.storage().actions ?? "[]");
  const start = { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: null } } } };
  const stop = { receiver: { receiverSerial: "RX42", action: "stopPairing" } };
  const active = { receiverSerial: "RX42", startedAtMs: 20, targetCount: null, newlyPaired: [notice] };

  test("Skipping connection keeps the wizard running and opens the set choice", async () => {
    const app = await wizard();
    await app.waitFor("onboarding-dongle-skip");
    expect(app.shows("onboarding-continue")).toBe(false);
    app.onDialog(() => "onboarding-quiz-more_sets_modal-confirm");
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
    app.onDialog(() => "onboarding-quiz-more_sets_modal-confirm");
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
