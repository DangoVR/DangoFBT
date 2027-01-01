import { cleanup, computed, signal } from "nsh";
import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  findManagedReceiver,
  findManagedTracker,
  formatActionError,
  isSlimeNrfFamily,
} from "../helpers";
import type {
  DangoFbtPluginApi,
  PluginDongleContext,
  PluginQuickActionRunContext,
  PluginTrackerContext,
  ReceiverManagementSnapshot,
  TrackerManagementSnapshot,
} from "../host";
import {
  confirmReceiverPowerAction,
  resolveLiveWirelessTarget,
  sameWirelessTarget,
  supportsWirelessTrackerCommand,
  type ReceiverPowerAction,
  type WirelessTarget,
} from "./ReceiverBatchCommandsDialog";
import { SlimeNrfReceiverControls } from "./SlimeNrfReceiverControls";
import { SlimeNrfTrackerControls, type SlimeNrfMagState } from "./SlimeNrfTrackerControls";

const RECEIVER_MAINTENANCE = [
  {
    action: "reboot",
    capKey: "reboot",
    labelKey: "devices-reboot",
    warningKey: "devices-reboot-warning",
    icon: "rotate-ccw",
    tone: "foreground",
    destructive: false,
    order: 10,
  },
  {
    action: "enterDfu",
    capKey: "enterDfu",
    labelKey: "devices-update-mode",
    warningKey: "devices-update-mode-warning",
    icon: "usb",
    tone: "foreground",
    destructive: false,
    order: 20,
  },
  {
    action: "relayDiagnostics",
    capKey: "relayDiag",
    labelKey: "devices-relay-diagnostics",
    warningKey: null,
    icon: "activity",
    tone: "foreground",
    destructive: false,
    order: 30,
  },
  {
    action: "clearAllPairings",
    capKey: "clearAllPairings",
    labelKey: "devices-clear-all",
    warningKey: "devices-clear-all-warning",
    icon: "trash",
    tone: "destructive",
    destructive: true,
    order: 40,
  },
] as const;

function LiveSlimeNrfReceiverControls(props: {
  host: DangoFbtPluginApi;
  dongleId: string;
  pluginId: string;
  showBatchButton?: boolean;
  batchOpenSerial: () => string | null;
  onBatchClose: () => void;
  disposed: () => boolean;
}) {
  const receiver = computed(() =>
    findManagedReceiver(props.host.devices.snapshot(), props.dongleId),
  );
  return (
    <If when={!props.disposed() ? receiver() : undefined}>
      {(rx) => {
        const serial = rx().serial;
        cleanup(() => {
          if (props.batchOpenSerial() === serial) props.onBatchClose();
        });
        return (
          <SlimeNrfReceiverControls
            receiver={rx()}
            host={props.host}
            pluginId={props.pluginId}
            showBatchButton={props.showBatchButton}
            externalBatchOpen={() => props.batchOpenSerial() === rx().serial}
            onExternalBatchClose={props.onBatchClose}
            isExtensionDisposed={props.disposed}
          />
        );
      }}
    </If>
  );
}

interface PairedContext {
  readonly rx: ReceiverManagementSnapshot;
  readonly managed: TrackerManagementSnapshot;
  readonly persistentId: string;
}

function resolvePairedSlimeNrfTracker(
  host: DangoFbtPluginApi,
  tracker: PluginTrackerContext,
): PairedContext | null {
  if (!tracker.persistentId || !tracker.capabilities) return null;
  if (!isSlimeNrfFamily(tracker.capabilities.family) || tracker.capabilities.link !== "wireless") {
    return null;
  }
  const snapshot = host.devices.snapshot();
  const managed = findManagedTracker(snapshot, tracker.persistentId);
  if (!managed || !isSlimeNrfFamily(managed.capabilities.family)) return null;
  const link = managed.capabilities.link;
  if (link === "external" || !("wirelessViaReceiver" in link)) return null;
  const rx = findManagedReceiver(snapshot, link.wirelessViaReceiver.receiverSerial);
  if (!rx || !isSlimeNrfFamily(rx.capabilities.family)) return null;
  return { rx, managed, persistentId: managed.persistentId };
}

function hasReceiverControlSurface(
  host: DangoFbtPluginApi,
  rx: ReceiverManagementSnapshot,
): boolean {
  const caps = rx.capabilities;
  const hasRemote = Object.values(caps.remoteTrackerCommands).some(Boolean);
  const hasSelfOta =
    Boolean(host.devices.openFirmwareFor)
    && typeof caps.firmwareUpdate === "object"
    && "selfOta" in caps.firmwareUpdate;
  return hasRemote || hasSelfOta;
}

const EMPTY_HOME_TARGETS: readonly WirelessTarget[] = Object.freeze([]);

function sameWirelessTargetList(
  a: readonly WirelessTarget[],
  b: readonly WirelessTarget[],
): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (!sameWirelessTarget(a[i]!, b[i]!)) return false;
  }
  return true;
}

function collectHomeTargets(
  host: DangoFbtPluginApi,
  rx: ReceiverManagementSnapshot | undefined,
  op: ReceiverPowerAction,
): WirelessTarget[] {
  if (!rx?.online || !isSlimeNrfFamily(rx.capabilities.family)) return [];
  const trackers = host.devices.snapshot()?.trackers ?? [];
  const result: WirelessTarget[] = [];
  for (const tracker of trackers) {
    const link = tracker.capabilities.link;
    if (
      link === "external"
      || !("wirelessViaReceiver" in link)
      || link.wirelessViaReceiver.receiverSerial !== rx.serial
    ) {
      continue;
    }
    const target = resolveLiveWirelessTarget(host, rx, tracker, op);
    if (target) result.push(target);
  }
  return result;
}

/**
 * Registers SlimeNRF tracker controls panel, receiver remote controls panel
 * (with batch commands dialog), Home quick power actions, unified receiver
 * maintenance menu actions, and paired-row per-tracker menu actions.
 */
export function registerSlimeNrfRemoteControlPanels(
  host: DangoFbtPluginApi,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): () => void {
  let disposed = false;
  const disposedSignal = signal(false);
  const batchOpenSerial = signal<string | null>(null);
  const magStates = new Map<string, SlimeNrfMagState>();
  const pendingConfirmSerials = new Map<string, string>();
  const homePending = signal<ReadonlyMap<string, ReceiverPowerAction>>(new Map());
  const homeConfirming = new Set<string>();
  const homeTargetsCache = new Map<string, () => readonly WirelessTarget[]>();

  const isGone = () => disposed || host.isExtensionActive?.(pluginId) === false;

  function getHomeTargets(serial: string, op: ReceiverPowerAction): readonly WirelessTarget[] {
    if (disposed) return EMPTY_HOME_TARGETS;
    const cacheKey = `${serial}:${op}`;
    let accessor = homeTargetsCache.get(cacheKey);
    if (!accessor) {
      const created = computed<readonly WirelessTarget[]>(
        () => {
          if (disposedSignal()) return EMPTY_HOME_TARGETS;
          const rx = findManagedReceiver(host.devices.snapshot(), serial);
          if (!rx?.online || !isSlimeNrfFamily(rx.capabilities.family)) {
            return EMPTY_HOME_TARGETS;
          }
          const list = collectHomeTargets(host, rx, op);
          return list.length === 0 ? EMPTY_HOME_TARGETS : Object.freeze(list);
        },
        { equals: sameWirelessTargetList },
      );
      accessor = created;
      homeTargetsCache.set(cacheKey, created);
      try {
        cleanup(() => {
          if (homeTargetsCache.get(cacheKey) === created) {
            homeTargetsCache.delete(cacheKey);
          }
        });
      } catch {
        // Outside a reactive component owner (e.g. unit call); cleared on plugin disposal.
      }
    }
    return accessor();
  }

  function getMagState(persistentId: string): SlimeNrfMagState {
    let entry = magStates.get(persistentId);
    if (!entry) {
      entry = {
        busy: signal(false),
        error: signal<string | null>(null),
        refs: 0,
      };
      magStates.set(persistentId, entry);
    }
    return entry;
  }

  function releaseMagState(persistentId: string): void {
    void Promise.resolve().then(() => {
      if (disposed) return;
      const entry = magStates.get(persistentId);
      if (entry && entry.refs === 0 && !entry.busy()) {
        magStates.delete(persistentId);
      }
    });
  }

  function resolveHomeReceiver(dongle: PluginDongleContext): ReceiverManagementSnapshot | undefined {
    if (!dongle.connected) return undefined;
    if (dongle.capabilities && !isSlimeNrfFamily(dongle.capabilities.family)) return undefined;
    const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
    return rx?.online && isSlimeNrfFamily(rx.capabilities.family) ? rx : undefined;
  }

  function setHomePending(serial: string, action: ReceiverPowerAction | null): void {
    homePending.update((prev) => {
      const next = new Map(prev);
      if (action === null) next.delete(serial);
      else next.set(serial, action);
      return next;
    });
  }

  async function runHomePowerAction(
    dongle: PluginDongleContext,
    op: ReceiverPowerAction,
    runCtx?: { readonly isActive?: () => boolean },
  ): Promise<string | void> {
    if (isGone() || runCtx?.isActive?.() === false) return;
    const rx = resolveHomeReceiver(dongle);
    if (!rx) return;
    const serial = rx.serial;
    if (homeConfirming.has(serial) || homePending().has(serial) || host.devices.busy()) return;
    const frozen = collectHomeTargets(host, rx, op);
    if (frozen.length === 0) return;

    const t = host.i18n.t;
    const receiverName = host.devices.receiverDisplayName?.(serial) || serial;
    const singleName = frozen.length === 1
      ? host.devices.trackerDisplayName(frozen[0]!.wireless.persistentId)
      : undefined;

    homeConfirming.add(serial);
    let confirmed = false;
    try {
      confirmed = await confirmReceiverPowerAction({
        ui: host.ui,
        t,
        action: op,
        count: frozen.length,
        singleName,
        receiverName,
      });
    } finally {
      homeConfirming.delete(serial);
    }
    if (!confirmed || isGone() || runCtx?.isActive?.() === false) return;

    const liveRx = findManagedReceiver(host.devices.snapshot(), dongle.id);
    const liveTargets = liveRx && liveRx.serial === serial ? collectHomeTargets(host, liveRx, op) : [];
    if (
      !liveRx?.online
      || liveRx.serial !== serial
      || !frozen.every((target) => liveTargets.some((live) => sameWirelessTarget(target, live)))
    ) {
      throw new Error("targetChanged");
    }

    setHomePending(serial, op);
    try {
      const results = await host.devices.executeBatchTrackerActions(frozen, op, { pluginId });
      if (isGone()) return;
      const actionLabel = t(op === "shutdown" ? "devices-shutdown" : "devices-sleep");
      let okCount = 0;
      let firstError: string | null = null;
      for (const result of results) {
        if ("Ok" in result) {
          okCount += 1;
        } else if (firstError === null) {
          firstError = formatActionError(result.Err, t);
        }
      }
      if (okCount === frozen.length && firstError === null) {
        return t("devices-batch-sent-count", { action: actionLabel, count: frozen.length });
      }
      if (okCount > 0) {
        const summary = t("devices-batch-partial-failure", {
          action: actionLabel,
          ok: okCount,
          total: frozen.length,
        });
        throw new Error(firstError ? `${summary} ${firstError}` : summary);
      }
      throw new Error(firstError ?? formatActionError(new Error(""), t));
    } finally {
      if (!disposed) setHomePending(serial, null);
    }
  }

  const disposers: (() => void)[] = [
    host.registerTrackerPanel({
      id: `${pluginId}.tracker-controls`,
      pluginId,
      title: () => host.i18n.t("devices-tracker-controls"),
      selfTitled: true,
      order: 10,
      matches: (tracker: PluginTrackerContext) =>
        Boolean(
          tracker.persistentId
          && tracker.capabilities
          && isSlimeNrfFamily(tracker.capabilities.family),
        ),
      render: (tracker: PluginTrackerContext) => (
        <If when={!disposedSignal() ? tracker.persistentId : undefined}>
          {(persistentId) => (
            <SlimeNrfTrackerControls
              host={host}
              persistentId={persistentId()}
              pluginId={pluginId}
              magnetometer={() => tracker.magnetometer}
              magState={getMagState(persistentId())}
              onMagStateRelease={() => releaseMagState(persistentId())}
              isExtensionDisposed={disposedSignal}
            />
          )}
        </If>
      ),
    }),

    host.registerDonglePanel({
      id: `${pluginId}.receiver-controls`,
      pluginId,
      title: () => host.i18n.t("devices-batch-commands"),
      selfTitled: true,
      order: 10,
      placement: "both",
      matches: (dongle: PluginDongleContext) => {
        if (!dongle.connected || !dongle.capabilities || !isSlimeNrfFamily(dongle.capabilities.family)) {
          return false;
        }
        const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
        return Boolean(rx?.online && hasReceiverControlSurface(host, rx));
      },
      render: (dongle: PluginDongleContext) => (
        <LiveSlimeNrfReceiverControls
          host={host}
          dongleId={dongle.id}
          pluginId={pluginId}
          showBatchButton={false}
          batchOpenSerial={batchOpenSerial}
          onBatchClose={() => batchOpenSerial.set(null)}
          disposed={disposedSignal}
        />
      ),
    }),

    host.registerReceiverMenuAction({
      id: `${pluginId}.rx-batch-commands`,
      pluginId,
      label: () => host.i18n.t("dongle-detail-batch-commands"),
      icon: "terminal",
      tone: "foreground",
      order: 5,
      matches: (dongle: PluginDongleContext) => {
        if (!dongle.connected) return false;
        if (dongle.capabilities && !isSlimeNrfFamily(dongle.capabilities.family)) return false;
        const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
        return Boolean(
          rx?.online
          && isSlimeNrfFamily(rx.capabilities.family)
          && Object.values(rx.capabilities.remoteTrackerCommands).some(Boolean),
        );
      },
      disabled: (dongle: PluginDongleContext) => {
        const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
        return host.devices.busy() || !rx?.online;
      },
      onRun: (dongle: PluginDongleContext) => {
        if (isGone()) return;
        const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
        if (!rx?.online) return;
        batchOpenSerial.set(rx.serial);
      },
    }),

    ...RECEIVER_MAINTENANCE.map((item) =>
      host.registerReceiverMenuAction({
        id: `${pluginId}.rx-${item.action}`,
        pluginId,
        label: () => host.i18n.t(item.labelKey),
        icon: item.icon,
        tone: item.tone,
        destructive: item.destructive,
        order: item.order,
        ...(item.warningKey
          ? {
              confirmMessage: (dongle: PluginDongleContext) => {
                const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
                const serial = rx?.serial ?? dongle.id;
                pendingConfirmSerials.set(`${item.action}:${dongle.id}`, serial);
                return host.i18n.t(item.warningKey, { serial });
              },
            }
          : {}),
        matches: (dongle: PluginDongleContext) => {
          if (!dongle.connected) return false;
          if (dongle.capabilities && !isSlimeNrfFamily(dongle.capabilities.family)) return false;
          const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
          return Boolean(
            rx?.online
            && isSlimeNrfFamily(rx.capabilities.family)
            && rx.capabilities.actions[item.capKey],
          );
        },
        disabled: (dongle: PluginDongleContext) => {
          const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
          return host.devices.busy() || !rx?.online || !rx.capabilities.actions[item.capKey];
        },
        onRun: async (dongle: PluginDongleContext) => {
          const confirmKey = `${item.action}:${dongle.id}`;
          const expectedSerial = pendingConfirmSerials.get(confirmKey);
          pendingConfirmSerials.delete(confirmKey);
          if (isGone()) return;
          const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
          if (
            !rx?.online
            || !isSlimeNrfFamily(rx.capabilities.family)
            || !rx.capabilities.actions[item.capKey]
            || (expectedSerial !== undefined && rx.serial !== expectedSerial)
          ) {
            throw new Error("targetChanged");
          }
          await host.devices.executeReceiverAction(rx.serial, item.action, { pluginId });
        },
      }),
    ),

    host.registerTrackerMenuAction({
      id: `${pluginId}.tracker-identify`,
      pluginId,
      label: () => host.i18n.t("devices-identify"),
      icon: "zap",
      order: 10,
      matches: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return Boolean(pair && supportsWirelessTrackerCommand(pair.rx, pair.managed, "identify"));
      },
      disabled: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return !pair || host.devices.busy() || !resolveLiveWirelessTarget(host, pair.rx, pair.managed, "identify");
      },
      onRun: async (tracker: PluginTrackerContext) => {
        if (isGone()) return;
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        const target = pair && resolveLiveWirelessTarget(host, pair.rx, pair.managed, "identify");
        if (!target) throw new Error("notConnected");
        await host.devices.executeTrackerAction(target, "identify", { pluginId });
      },
    }),

    host.registerTrackerMenuAction({
      id: `${pluginId}.tracker-calibrate`,
      pluginId,
      label: () => host.i18n.t("settings-serial-calibrate"),
      icon: "sliders",
      order: 15,
      matches: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return Boolean(
          pair
          && host.devices.openCalibrationFor
          && Object.values(pair.managed.capabilities.calibrations).includes("available"),
        );
      },
      disabled: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return !pair || host.devices.busy() || !pair.rx.online || !pair.managed.online;
      },
      onRun: (tracker: PluginTrackerContext) => {
        if (isGone()) return;
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        if (!pair) return;
        host.devices.openCalibrationFor?.(pair.persistentId);
      },
    }),

    host.registerTrackerMenuAction({
      id: `${pluginId}.tracker-firmware`,
      pluginId,
      label: () => host.i18n.t("firmware-update-title"),
      icon: "download",
      order: 18,
      matches: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        if (!pair || !host.devices.openFirmwareFor) return false;
        const fw = pair.managed.capabilities.firmwareUpdate;
        return fw.esbApp || fw.esbBootloader;
      },
      disabled: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return !pair || host.devices.busy() || !pair.rx.online || !pair.managed.online;
      },
      onRun: (tracker: PluginTrackerContext) => {
        if (isGone()) return;
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        if (!pair) return;
        host.devices.openFirmwareFor?.(pair.persistentId);
      },
    }),

    host.registerTrackerMenuAction({
      id: `${pluginId}.tracker-sleep`,
      pluginId,
      label: () => host.i18n.t("devices-sleep"),
      icon: "moon",
      order: 40,
      matches: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return Boolean(pair && supportsWirelessTrackerCommand(pair.rx, pair.managed, "enterWomSleep"));
      },
      disabled: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return !pair || host.devices.busy() || !resolveLiveWirelessTarget(host, pair.rx, pair.managed, "enterWomSleep");
      },
      onRun: async (tracker: PluginTrackerContext) => {
        if (isGone()) return;
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        const target = pair && resolveLiveWirelessTarget(host, pair.rx, pair.managed, "enterWomSleep");
        if (!pair || !target) throw new Error("notConnected");
        const confirmed = await confirmReceiverPowerAction({
          ui: host.ui,
          t: host.i18n.t,
          action: "enterWomSleep",
          count: 1,
          singleName: host.devices.trackerDisplayName(pair.persistentId),
        });
        if (!confirmed || isGone()) return;
        const livePair = resolvePairedSlimeNrfTracker(host, tracker);
        const liveTarget = livePair && resolveLiveWirelessTarget(host, livePair.rx, livePair.managed, "enterWomSleep");
        if (!liveTarget || !sameWirelessTarget(target, liveTarget)) {
          throw new Error("targetChanged");
        }
        await host.devices.executeTrackerAction(target, "enterWomSleep", { pluginId });
      },
    }),

    host.registerTrackerMenuAction({
      id: `${pluginId}.tracker-shutdown`,
      pluginId,
      label: () => host.i18n.t("devices-shutdown"),
      icon: "power",
      tone: "destructive",
      destructive: true,
      order: 50,
      matches: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return Boolean(pair && supportsWirelessTrackerCommand(pair.rx, pair.managed, "shutdown"));
      },
      disabled: (tracker: PluginTrackerContext) => {
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        return !pair || host.devices.busy() || !resolveLiveWirelessTarget(host, pair.rx, pair.managed, "shutdown");
      },
      onRun: async (tracker: PluginTrackerContext) => {
        if (isGone()) return;
        const pair = resolvePairedSlimeNrfTracker(host, tracker);
        const target = pair && resolveLiveWirelessTarget(host, pair.rx, pair.managed, "shutdown");
        if (!pair || !target) throw new Error("notConnected");
        const confirmed = await confirmReceiverPowerAction({
          ui: host.ui,
          t: host.i18n.t,
          action: "shutdown",
          count: 1,
          singleName: host.devices.trackerDisplayName(pair.persistentId),
        });
        if (!confirmed || isGone()) return;
        const livePair = resolvePairedSlimeNrfTracker(host, tracker);
        const liveTarget = livePair && resolveLiveWirelessTarget(host, livePair.rx, livePair.managed, "shutdown");
        if (!liveTarget || !sameWirelessTarget(target, liveTarget)) {
          throw new Error("targetChanged");
        }
        await host.devices.executeTrackerAction(target, "shutdown", { pluginId });
      },
    }),
  ];

  if (host.registerReceiverQuickAction) {
    disposers.push(
      host.registerReceiverQuickAction({
        id: `${pluginId}.home-sleep-all`,
        pluginId,
        icon: "moon",
        iconTone: "warning-text",
        order: 10,
        testID: (dongle) => `home-receiver-sleep-${dongle.id}`,
        tooltip: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return host.i18n.t("home-receiver-sleep-all-tooltip", {
            count: rx ? getHomeTargets(rx.serial, "enterWomSleep").length : 0,
          });
        },
        matches: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return Boolean(rx?.capabilities.remoteTrackerCommands.womSleep);
        },
        busy: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return Boolean(rx && homePending().get(rx.serial) === "enterWomSleep");
        },
        disabled: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return !rx
            || host.devices.busy()
            || homePending().has(rx.serial)
            || getHomeTargets(rx.serial, "enterWomSleep").length === 0;
        },
        onRun: ((dongle: PluginDongleContext, runCtx?: PluginQuickActionRunContext) =>
          runHomePowerAction(dongle, "enterWomSleep", runCtx)) as (
          dongle: PluginDongleContext,
          context?: PluginQuickActionRunContext,
        ) => Promise<void>,
      }),
      host.registerReceiverQuickAction({
        id: `${pluginId}.home-shutdown-all`,
        pluginId,
        icon: "power",
        iconTone: "destructive",
        order: 20,
        testID: (dongle) => `home-receiver-shutdown-${dongle.id}`,
        tooltip: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return host.i18n.t("home-receiver-shutdown-all-tooltip", {
            count: rx ? getHomeTargets(rx.serial, "shutdown").length : 0,
          });
        },
        matches: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return Boolean(rx?.capabilities.remoteTrackerCommands.shutdown);
        },
        busy: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return Boolean(rx && homePending().get(rx.serial) === "shutdown");
        },
        disabled: (dongle) => {
          const rx = resolveHomeReceiver(dongle);
          return !rx
            || host.devices.busy()
            || homePending().has(rx.serial)
            || getHomeTargets(rx.serial, "shutdown").length === 0;
        },
        onRun: ((dongle: PluginDongleContext, runCtx?: PluginQuickActionRunContext) =>
          runHomePowerAction(dongle, "shutdown", runCtx)) as (
          dongle: PluginDongleContext,
          context?: PluginQuickActionRunContext,
        ) => Promise<void>,
      }),
    );
  }

  return () => {
    disposed = true;
    disposedSignal.set(true);
    batchOpenSerial.set(null);
    homeTargetsCache.clear();
    magStates.clear();
    pendingConfirmSerials.clear();
    homeConfirming.clear();
    homePending.set(new Map());
    for (const dispose of disposers) {
      dispose();
    }
  };
}
