import { cleanup, computed, effect, Scroll, signal, Text, untracked, View } from "nsh";
import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  formatActionError,
  typeSmStyle,
  typeXsStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  CalibrationResetScope,
  DangoFbtPluginApi,
  DangoFbtPluginUi,
  FrozenTrackerTarget,
  ReceiverManagementSnapshot,
  RemoteTrackerCommands,
  TcalSetting,
  TrackerAction,
  TrackerManagementSnapshot,
} from "../host";

export type WirelessTarget = Extract<FrozenTrackerTarget, { readonly wireless: unknown }>;
export type WirelessTrackerCommand = keyof RemoteTrackerCommands | "enterWomSleep";
export type ReceiverPowerAction = "enterWomSleep" | "shutdown";

export interface ConfirmReceiverPowerActionOptions {
  readonly ui: Pick<DangoFbtPluginUi, "AlertDialog">;
  readonly t: PluginTranslate;
  readonly action: ReceiverPowerAction;
  readonly count: number;
  readonly singleName?: string;
  readonly receiverName?: string;
}

export function sameWirelessTarget(a: FrozenTrackerTarget, b: FrozenTrackerTarget): boolean {
  if (!("wireless" in a) || !("wireless" in b)) return false;
  const left = a.wireless;
  const right = b.wireless;
  return left.receiverSerial === right.receiverSerial
    && left.slot === right.slot
    && left.persistentId === right.persistentId
    && left.rfAddr.length === right.rfAddr.length
    && left.rfAddr.every((byte, i) => byte === right.rfAddr[i]);
}

export function supportsWirelessTrackerCommand(
  rx: ReceiverManagementSnapshot,
  tracker: TrackerManagementSnapshot,
  command: WirelessTrackerCommand,
): boolean {
  const remote = rx.capabilities.remoteTrackerCommands;
  const caps = tracker.capabilities;
  switch (command) {
    case "enterWomSleep":
    case "womSleep":
      return remote.womSleep && caps.power.womSleep;
    case "womTimeout":
      return remote.womTimeout && caps.power.womTimeout;
    case "shutdown":
      return remote.shutdown && caps.power.shutdown;
    case "reboot":
      return remote.reboot && caps.power.reboot;
    case "identify":
      return remote.identify && caps.identify;
    case "unpair":
      return remote.unpair && caps.unpair;
    case "scanImu":
      return remote.scanImu && caps.scanImu;
    case "fusionReset":
      return remote.fusionReset && caps.resets.fusion;
    case "calZro":
      return remote.calZro && caps.calibrations.zro === "available";
    case "calAccel":
      return remote.calAccel && caps.calibrations.accel18pose === "available";
    case "calGyroSens":
      return remote.calGyroSens
        && (caps.calibrations.gyroSensAuto === "available" || caps.calibrations.gyroSensManual === "available");
    case "magToggle":
      return remote.magToggle && caps.calibrations.magToggle === "available";
    case "magCal":
      return remote.magCal && caps.calibrations.magCal === "available";
    case "magAuto":
      return remote.magAuto && caps.calibrations.magOnline === "available";
    case "tcalSettings":
      return remote.tcalSettings && caps.calibrations.tcalSettings === "available";
    case "tcalHeat":
      return remote.tcalHeat && caps.calibrations.tcalHeat === "available";
    case "resetScopes":
      return remote.resetScopes
        && (caps.resets.zro || caps.resets.acc || caps.resets.bat || caps.resets.mag || caps.resets.tcal);
    case "enterDfuUf2":
      return remote.enterDfuUf2 && caps.enterDfu.uf2;
    case "enterDfuBle":
      return remote.enterDfuBle && caps.enterDfu.ble;
    case "testMode":
      return remote.testMode && caps.debug.testMode;
    case "tdma":
      return remote.tdma && caps.debug.tdma;
    case "meow":
      return remote.meow && caps.debug.meow;
  }
}

export function resolveLiveWirelessTarget(
  host: DangoFbtPluginApi,
  rx: ReceiverManagementSnapshot | undefined,
  tracker: TrackerManagementSnapshot | undefined,
  command?: WirelessTrackerCommand,
): WirelessTarget | undefined {
  if (!rx?.online || !tracker?.online) return undefined;
  if (command && !supportsWirelessTrackerCommand(rx, tracker, command)) return undefined;
  const resolved = host.devices.resolveWirelessTrackerTarget?.(rx.serial, tracker.persistentId);
  return resolved && "wireless" in resolved ? resolved : undefined;
}

function powerWarningText(options: ConfirmReceiverPowerActionOptions): string {
  const { t, action, count, singleName, receiverName } = options;
  if (action === "enterWomSleep") {
    if (receiverName) {
      return count === 1 && singleName
        ? t("devices-receiver-sleep-one-warning", { receiver: receiverName, name: singleName })
        : t("devices-receiver-sleep-all-warning", { receiver: receiverName, count });
    }
    return count === 1 && singleName
      ? t("devices-sleep-warning", { name: singleName })
      : t("devices-sleep-all-warning", { count });
  }
  if (receiverName) {
    return count === 1 && singleName
      ? t("devices-receiver-shutdown-one-warning", { receiver: receiverName, name: singleName })
      : t("devices-receiver-shutdown-all-warning", { receiver: receiverName, count });
  }
  if (count === 1) {
    return singleName
      ? t("devices-shutdown-tracker-warning", { name: singleName })
      : t("devices-shutdown-warning");
  }
  return t("devices-shutdown-all-warning", { count });
}

export async function confirmReceiverPowerAction(
  options: ConfirmReceiverPowerActionOptions,
): Promise<boolean> {
  const { ui, t, action } = options;
  const label = t(action === "shutdown" ? "devices-shutdown" : "devices-sleep");
  const choice = await ui.AlertDialog.show({
    title: label,
    description: powerWarningText(options),
    actions: [
      { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
      { id: action, label, role: action === "shutdown" ? "destructive" : "default" },
    ],
    closeOnEscape: true,
  });
  return choice.action === action;
}

export interface ReceiverBatchCommandsDialogProps {
  open: boolean;
  onClose: () => void;
  receiver: ReceiverManagementSnapshot | undefined;
  receiverName: string;
  host: DangoFbtPluginApi;
  pluginId?: string;
  isExtensionDisposed?: () => boolean;
}

interface BatchTrackerEntry {
  readonly tracker: TrackerManagementSnapshot;
  readonly persistentId: string;
  readonly name: string;
  readonly slot: number;
  readonly target: WirelessTarget | undefined;
}

type ReadyBatchEntry = BatchTrackerEntry & { readonly target: WirelessTarget };

const touch = "pointer-coarse:min-h-12";
const touchIcon = "pointer-coarse:min-h-12 pointer-coarse:min-w-12";
const rowWrap = "flex-row flex-wrap items-center gap-2";
const sectionClass = "gap-3 rounded-lg border border-border bg-card/50 p-3";
const TEST_MODE_PRESETS = [0, 50, 100, 200, 500] as const;
const RESET_SCOPES: readonly CalibrationResetScope[] = ["zro", "acc", "bat", "mag", "tcal"];
const SCOPE_LABELS: Record<CalibrationResetScope, string> = {
  zro: "devices-cal-zro",
  acc: "devices-cal-accel",
  bat: "devices-cal-battery",
  mag: "devices-cal-mag",
  tcal: "devices-cal-tcal",
};
const TCAL_SETTINGS: readonly { readonly setting: TcalSetting; readonly labelKey: string }[] = [
  { setting: "compensation", labelKey: "devices-cal-compensation" },
  { setting: "autoSampling", labelKey: "devices-cal-auto-sampling" },
  { setting: "onBoot", labelKey: "devices-cal-on-boot" },
];

export function ReceiverBatchCommandsDialog(props: ReceiverBatchCommandsDialogProps) {
  return (
    <If when={props.open ? props.receiver : undefined}>
      {(rx) => (
        <ReceiverBatchCommandsBody
          receiver={rx()}
          receiverName={props.receiverName}
          host={props.host}
          pluginId={props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID}
          isExtensionDisposed={props.isExtensionDisposed}
          onClose={props.onClose}
        />
      )}
    </If>
  );
}

interface ReceiverBatchCommandsBodyProps {
  receiver: ReceiverManagementSnapshot;
  receiverName: string;
  host: DangoFbtPluginApi;
  pluginId: string;
  isExtensionDisposed?: () => boolean;
  onClose: () => void;
}

function ReceiverBatchCommandsBody(props: ReceiverBatchCommandsBodyProps) {
  const {
    AlertDialog,
    Badge,
    Button,
    CardDescription,
    Checkbox,
    Collapsible,
    Dialog,
    Icon,
    IconButton,
    NumberInput,
    Tooltip,
  } = props.host.ui;

  const rx = () => props.receiver;
  const remote = () => rx().capabilities.remoteTrackerCommands;
  const t: PluginTranslate = (key, args) => props.host.i18n.t(key, args);

  const allSelected = signal(true);
  const customSelectedIds = signal<readonly string[]>([]);
  const testTps = signal<number | null>(0);
  const womMinutes = signal<number | null>(null);
  const selectedScopes = signal<readonly CalibrationResetScope[]>([]);
  const advancedOpen = signal(false);
  const pending = signal<string | null>(null);
  const feedback = signal<{ kind: "ok" | "error"; text: string } | null>(null);

  let mounted = true;
  cleanup(() => { mounted = false; });

  const busy = () => pending() !== null || props.host.devices.busy();

  const pairedEntries = computed<readonly BatchTrackerEntry[]>(() => {
    const currentRx = rx();
    const trackers = props.host.devices.snapshot()?.trackers ?? [];
    const list: BatchTrackerEntry[] = [];
    for (const tracker of trackers) {
      const link = tracker.capabilities.link;
      if (
        link === "external"
        || !("wirelessViaReceiver" in link)
        || link.wirelessViaReceiver.receiverSerial !== currentRx.serial
      ) {
        continue;
      }
      const target = resolveLiveWirelessTarget(props.host, currentRx, tracker);
      list.push({
        tracker,
        persistentId: tracker.persistentId,
        name: props.host.devices.trackerDisplayName(tracker.persistentId),
        slot: link.wirelessViaReceiver.slot,
        target,
      });
    }
    list.sort((a, b) => a.slot - b.slot);
    return list;
  });

  const onlineEntries = computed<readonly ReadyBatchEntry[]>(() =>
    pairedEntries().filter((entry): entry is ReadyBatchEntry => entry.target !== undefined),
  );
  const offlineEntries = computed(() =>
    pairedEntries().filter((entry) => entry.target === undefined),
  );

  effect(() => {
    const onlineIds = new Set(onlineEntries().map((entry) => entry.persistentId));
    untracked(() => {
      const current = customSelectedIds();
      if (!current.length) return;
      const pruned = current.filter((id) => onlineIds.has(id));
      if (pruned.length !== current.length) customSelectedIds.set(pruned);
    });
  });

  const selectedEntries = computed<readonly ReadyBatchEntry[]>(() => {
    const online = onlineEntries();
    if (allSelected()) return online;
    const chosen = new Set(customSelectedIds());
    return online.filter((entry) => chosen.has(entry.persistentId));
  });

  function isEntrySelected(persistentId: string): boolean {
    return allSelected() || customSelectedIds().includes(persistentId);
  }

  function toggleTarget(persistentId: string, checked: boolean) {
    if (allSelected()) {
      const base = onlineEntries().map((entry) => entry.persistentId);
      allSelected.set(false);
      customSelectedIds.set(checked ? base : base.filter((id) => id !== persistentId));
      return;
    }
    const current = customSelectedIds();
    customSelectedIds.set(
      checked
        ? (current.includes(persistentId) ? current : [...current, persistentId])
        : current.filter((id) => id !== persistentId),
    );
  }

  function selectAll() {
    allSelected.set(true);
    customSelectedIds.set([]);
  }

  function clearSelection() {
    allSelected.set(false);
    customSelectedIds.set([]);
  }

  function eligibleEntries(
    command: WirelessTrackerCommand,
    filter?: (entry: ReadyBatchEntry) => boolean,
  ): readonly ReadyBatchEntry[] {
    const currentRx = rx();
    if (!currentRx.online) return [];
    const entries = selectedEntries().filter((entry) =>
      supportsWirelessTrackerCommand(currentRx, entry.tracker, command),
    );
    return filter ? entries.filter(filter) : entries;
  }

  function verifyLiveTargets(
    frozen: readonly WirelessTarget[],
    command: WirelessTrackerCommand,
    filter?: (entry: ReadyBatchEntry) => boolean,
  ): boolean {
    if (!rx().online) return false;
    const live = eligibleEntries(command, filter).map((entry) => entry.target);
    return frozen.every((target) => live.some((candidate) => sameWirelessTarget(target, candidate)));
  }

  async function confirmDialog(
    title: string,
    description: string,
    destructive: boolean,
  ): Promise<boolean> {
    const choice = await AlertDialog.show({
      title,
      description,
      actions: [
        { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
        { id: "confirm", label: title, role: destructive ? "destructive" : "default" },
      ],
      closeOnEscape: true,
    });
    return mounted && choice.action === "confirm";
  }

  async function runBatchCommand(options: {
    id: string;
    command: WirelessTrackerCommand;
    action: TrackerAction;
    actionLabel: string;
    filter?: (entry: ReadyBatchEntry) => boolean;
    confirm?: (entries: readonly ReadyBatchEntry[]) => Promise<boolean>;
  }) {
    if (busy() || !rx().online) return;
    const entries = eligibleEntries(options.command, options.filter);
    if (!entries.length) return;
    const frozen = entries.map((entry) => entry.target);
    const devices = props.host.devices;
    const receiverSerial = rx().serial;
    pending.set(options.id);
    feedback.set(null);
    try {
      if (options.confirm) {
        const confirmed = await options.confirm(entries);
        if (!confirmed || !mounted || props.isExtensionDisposed?.() || props.host.isExtensionActive?.(props.pluginId) === false) {
          return;
        }
        if (
          devices !== props.host.devices
          || receiverSerial !== rx().serial
          || !verifyLiveTargets(frozen, options.command, options.filter)
        ) {
          throw new Error("targetChanged");
        }
      }
      if (props.isExtensionDisposed?.() || props.host.isExtensionActive?.(props.pluginId) === false) {
        return;
      }
      const results = await devices.executeBatchTrackerActions(frozen, options.action, {
        pluginId: props.pluginId,
      });
      if (!mounted) return;
      let okCount = 0;
      const errors: string[] = [];
      results.forEach((result, index) => {
        if ("Ok" in result) {
          okCount += 1;
        } else {
          const entry = entries[index];
          errors.push(
            `${entry ? entry.name : frozen[index]?.wireless.persistentId}: ${formatActionError(result.Err, t)}`,
          );
        }
      });
      if (errors.length === 0) {
        feedback.set({
          kind: "ok",
          text: t("devices-batch-sent-count", { action: options.actionLabel, count: okCount }),
        });
      } else if (okCount > 0) {
        feedback.set({
          kind: "error",
          text: `${t("devices-batch-partial-failure", { action: options.actionLabel, ok: okCount, total: frozen.length })}\n${errors.join("\n")}`,
        });
      } else {
        feedback.set({ kind: "error", text: errors.join("\n") });
      }
    } catch (cause) {
      if (mounted) feedback.set({ kind: "error", text: formatActionError(cause, t) });
    } finally {
      if (mounted) pending.set(null);
    }
  }

  const validTestTps = () => {
    const value = testTps();
    return value !== null && Number.isInteger(value) && value >= 0 && value <= 1000;
  };
  const validWomMinutes = () => {
    const value = womMinutes();
    return value !== null && Number.isInteger(value) && value >= 1 && value <= 35791;
  };

  async function runTestMode(enabled: boolean) {
    if (busy() || !rx().online || !remote().testMode) return;
    if (enabled && !validTestTps()) return;
    const rawTps = testTps() ?? 0;
    const tps = enabled && rawTps > 0 ? rawTps : null;
    const actionLabel = t(enabled ? "devices-test-mode-enable" : "devices-test-mode-disable");
    const id = enabled ? "testMode-on" : "testMode-off";
    if (allSelected()) {
      if (props.isExtensionDisposed?.() || props.host.isExtensionActive?.(props.pluginId) === false) return;
      const devices = props.host.devices;
      const receiverSerial = rx().serial;
      pending.set(id);
      feedback.set(null);
      try {
        if (!rx().online || !remote().testMode) throw new Error("targetChanged");
        await devices.executeReceiverAction(
          receiverSerial,
          { setAllTestMode: { enabled, tps } },
          { pluginId: props.pluginId },
        );
        if (mounted) {
          feedback.set({ kind: "ok", text: t("devices-batch-test-all-sent", { action: actionLabel }) });
        }
      } catch (cause) {
        if (mounted) feedback.set({ kind: "error", text: formatActionError(cause, t) });
      } finally {
        if (mounted) pending.set(null);
      }
      return;
    }
    await runBatchCommand({
      id,
      command: "testMode",
      action: { setTestMode: { enabled, tps } },
      actionLabel,
    });
  }

  const hasPowerSection = () =>
    remote().womSleep || remote().shutdown || remote().reboot;
  const hasQuickActions = () =>
    remote().identify || remote().meow || remote().scanImu || remote().fusionReset;
  const hasSettingsSection = () =>
    remote().magToggle || remote().magAuto || remote().tcalSettings;
  const hasAdvancedSection = () =>
    remote().womTimeout || remote().testMode || remote().tdma || hasSettingsSection() || remote().enterDfuUf2 || remote().enterDfuBle;

  const magToggleEligible = computed(() => eligibleEntries("magToggle"));
  const magAutoEligible = computed(() => eligibleEntries("magAuto"));
  const resetEligibleEntries = computed<readonly ReadyBatchEntry[]>(() => {
    const scopes = selectedScopes();
    if (!scopes.length) return [];
    return eligibleEntries("resetScopes", (entry) =>
      scopes.every((scope) => entry.tracker.capabilities.resets[scope]),
    );
  });
  const testModeCanEnable = () =>
    !busy() && rx().online && validTestTps() && (allSelected() || eligibleEntries("testMode").length > 0);
  const testModeCanDisable = () =>
    !busy() && rx().online && (allSelected() || eligibleEntries("testMode").length > 0);

  return (
    <Dialog
      open
      closeOnEscape={!busy()}
      closeOnBackdropPress={!busy()}
      onCancel={() => { if (!busy()) props.onClose(); }}
      accessibilityLabel={t("devices-batch-commands")}
      class="max-h-[90%] max-w-2xl"
      testID="receiver-batch-dialog"
    >
      <View class="gap-1">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text role="header" class="text-lg font-semibold text-foreground">
            {t("devices-batch-commands")}
          </Text>
          <Badge
            status={rx().online ? "ok" : "disconnected"}
            label={t(rx().online ? "dongle-status-connected" : "dongle-status-disconnected")}
          />
        </View>
        <Text class="text-muted-foreground" style={typeSmStyle()}>{props.receiverName}</Text>
      </View>

      <Scroll class="min-h-0 shrink">
        <View class="gap-3">
          <View class={sectionClass}>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <View class="flex-row flex-wrap items-center gap-2">
                <Text class="font-medium text-foreground">{t("devices-batch-targets")}</Text>
                <Badge
                  testID="batch-target-summary"
                  class="tabular-nums"
                  label={allSelected()
                    ? t("devices-batch-target-all", { count: onlineEntries().length })
                    : t("devices-batch-target-selected", { selected: selectedEntries().length, online: onlineEntries().length })}
                />
              </View>
              <View class={rowWrap}>
                <Button
                  class={touch}
                  size="sm"
                  testID="batch-target-select-all"
                  variant={allSelected() ? "primary" : "secondary"}
                  selected={allSelected()}
                  label={t("devices-cal-batch-select-all")}
                  disabled={busy()}
                  onPress={selectAll}
                />
                <Button
                  class={touch}
                  size="sm"
                  variant="ghost"
                  testID="batch-target-clear"
                  label={t("devices-cal-batch-clear")}
                  disabled={busy() || (!allSelected() && selectedEntries().length === 0)}
                  onPress={clearSelection}
                />
              </View>
            </View>

            <If when={onlineEntries().length === 0}>
              <CardDescription testID="batch-no-online">{t("devices-batch-no-online")}</CardDescription>
            </If>

            <If when={onlineEntries().length > 0}>
              <View class="gap-1">
                <Each of={onlineEntries()} key={(entry) => entry.persistentId}>
                  {(entry) => (
                    <Checkbox
                      class={touch}
                      testID={`batch-target-${entry().persistentId}`}
                      label={entry().name}
                      checked={isEntrySelected(entry().persistentId)}
                      disabled={busy()}
                      onChange={(event) => toggleTarget(entry().persistentId, event.checked)}
                    />
                  )}
                </Each>
              </View>
            </If>

            <If when={offlineEntries().length > 0}>
              <View class="gap-1 border-t border-border pt-2">
                <Each of={offlineEntries()} key={(entry) => entry.persistentId}>
                  {(entry) => (
                    <View class="flex-row flex-wrap items-center justify-between gap-2 opacity-60">
                      <Checkbox
                        class={touch}
                        testID={`batch-target-${entry().persistentId}`}
                        label={entry().name}
                        checked={false}
                        disabled
                      />
                      <Badge status="disconnected" label={t("devices-cal-offline")} />
                    </View>
                  )}
                </Each>
              </View>
            </If>
          </View>

          <If when={hasPowerSection()}>
            <View class={sectionClass}>
              <Text class="font-medium text-foreground">{t("devices-batch-section-power")}</Text>
              <If when={remote().womSleep || remote().shutdown || remote().reboot}>
                <View class={rowWrap}>
                  <If when={remote().womSleep}>
                    <Button
                      class={touch}
                      size="sm"
                      variant="warning"
                      icon="moon"
                      testID="batch-sleep"
                      label={t("devices-sleep")}
                      busy={pending() === "enterWomSleep"}
                      disabled={busy() || !eligibleEntries("enterWomSleep").length}
                      onPress={() => void runBatchCommand({
                        id: "enterWomSleep",
                        command: "enterWomSleep",
                        action: "enterWomSleep",
                        actionLabel: t("devices-sleep"),
                        confirm: (entries) => confirmReceiverPowerAction({
                          ui: props.host.ui,
                          t,
                          action: "enterWomSleep",
                          count: entries.length,
                          singleName: entries.length === 1 ? entries[0].name : undefined,
                          receiverName: props.receiverName,
                        }),
                      })}
                    />
                  </If>
                  <If when={remote().shutdown}>
                    <Button
                      class={touch}
                      size="sm"
                      variant="destructive"
                      icon="power"
                      testID="batch-shutdown"
                      label={t("devices-shutdown")}
                      busy={pending() === "shutdown"}
                      disabled={busy() || !eligibleEntries("shutdown").length}
                      onPress={() => void runBatchCommand({
                        id: "shutdown",
                        command: "shutdown",
                        action: "shutdown",
                        actionLabel: t("devices-shutdown"),
                        confirm: (entries) => confirmReceiverPowerAction({
                          ui: props.host.ui,
                          t,
                          action: "shutdown",
                          count: entries.length,
                          singleName: entries.length === 1 ? entries[0].name : undefined,
                          receiverName: props.receiverName,
                        }),
                      })}
                    />
                  </If>
                  <If when={remote().reboot}>
                    <Button
                      class={touch}
                      size="sm"
                      icon="refresh-cw"
                      testID="batch-reboot"
                      label={t("devices-reboot")}
                      busy={pending() === "reboot"}
                      disabled={busy() || !eligibleEntries("reboot").length}
                      onPress={() => void runBatchCommand({
                        id: "reboot",
                        command: "reboot",
                        action: "reboot",
                        actionLabel: t("devices-reboot"),
                        confirm: (entries) => confirmDialog(
                          t("devices-reboot"),
                          entries.length === 1
                            ? t("devices-tracker-reboot-warning", { name: entries[0].name })
                            : t("devices-batch-reboot-warning", { count: entries.length }),
                          false,
                        ),
                      })}
                    />
                  </If>
                </View>
              </If>
            </View>
          </If>

          <If when={hasQuickActions()}>
            <View class={sectionClass}>
              <Text class="font-medium text-foreground">{t("devices-batch-section-debug")}</Text>
              <View class={rowWrap}>
                <If when={remote().identify}>
                  <Button
                    class={touch}
                    size="sm"
                    icon="zap"
                    testID="batch-identify"
                    label={t("devices-identify")}
                    busy={pending() === "identify"}
                    disabled={busy() || !eligibleEntries("identify").length}
                    onPress={() => void runBatchCommand({
                      id: "identify",
                      command: "identify",
                      action: "identify",
                      actionLabel: t("devices-identify"),
                    })}
                  />
                </If>
                <If when={remote().meow}>
                  <Button
                    class={touch}
                    size="sm"
                    icon="bell"
                    testID="batch-meow"
                    label={t("devices-meow")}
                    busy={pending() === "meow"}
                    disabled={busy() || !eligibleEntries("meow").length}
                    onPress={() => void runBatchCommand({
                      id: "meow",
                      command: "meow",
                      action: "meow",
                      actionLabel: t("devices-meow"),
                    })}
                  />
                </If>
                <If when={remote().scanImu}>
                  <Button
                    class={touch}
                    size="sm"
                    icon="search"
                    testID="batch-scan-imu"
                    label={t("devices-scan-imu")}
                    busy={pending() === "scanImu"}
                    disabled={busy() || !eligibleEntries("scanImu").length}
                    onPress={() => void runBatchCommand({
                      id: "scanImu",
                      command: "scanImu",
                      action: "scanImu",
                      actionLabel: t("devices-scan-imu"),
                    })}
                  />
                </If>
                <If when={remote().fusionReset}>
                  <Button
                    class={touch}
                    size="sm"
                    icon="crosshair"
                    testID="batch-fusion-reset"
                    label={t("devices-fusion-reset")}
                    busy={pending() === "fusionReset"}
                    disabled={busy() || !eligibleEntries("fusionReset").length}
                    onPress={() => void runBatchCommand({
                      id: "fusionReset",
                      command: "fusionReset",
                      action: "fusionReset",
                      actionLabel: t("devices-fusion-reset"),
                      confirm: (entries) => confirmDialog(
                        t("devices-fusion-reset"),
                        entries.length === 1
                          ? t("devices-fusion-reset-warning", { name: entries[0].name })
                          : t("devices-batch-fusion-warning", { count: entries.length }),
                        false,
                      ),
                    })}
                  />
                </If>
              </View>
            </View>
          </If>

          <If when={remote().resetScopes}>
            <View class={sectionClass}>
              <Text class="font-medium text-foreground">{t("devices-batch-section-maintenance")}</Text>
              <View class="gap-2">
                <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                  {t("devices-cal-reset")}
                </Text>
                <View class={rowWrap}>
                  <Each of={RESET_SCOPES}>
                    {(scope) => (
                      <Checkbox
                        class={touch}
                        testID={`batch-reset-${scope()}`}
                        label={t(SCOPE_LABELS[scope()])}
                        checked={selectedScopes().includes(scope())}
                        disabled={busy()}
                        onChange={(event) => selectedScopes.set(
                          event.checked
                            ? [...selectedScopes(), scope()]
                            : selectedScopes().filter((item) => item !== scope()),
                        )}
                      />
                    )}
                  </Each>
                </View>
                <If
                  when={
                    selectedScopes().includes("mag")
                    && selectedEntries().length > 0
                    && resetEligibleEntries().length < selectedEntries().length
                  }
                >
                  <CardDescription testID="batch-reset-mag-eligible">
                    {t("devices-batch-mag-eligible", { count: resetEligibleEntries().length })}
                  </CardDescription>
                </If>
                <Button
                  class={`self-start ${touch}`}
                  size="sm"
                  variant="destructive"
                  testID="batch-reset-cal"
                  label={t("devices-cal-reset-confirm")}
                  busy={pending() === "resetCal"}
                  disabled={busy() || !resetEligibleEntries().length}
                  onPress={() => {
                    const scopes = [...selectedScopes()];
                    if (!scopes.length) return;
                    const scopesText = scopes.map((scope) => t(SCOPE_LABELS[scope])).join(", ");
                    void runBatchCommand({
                      id: "resetCal",
                      command: "resetScopes",
                      filter: (entry) => scopes.every((scope) => entry.tracker.capabilities.resets[scope]),
                      action: { resetCalibration: { scopes } },
                      actionLabel: t("devices-cal-reset-confirm"),
                      confirm: (entries) => confirmDialog(
                        t("devices-cal-reset-confirm"),
                        entries.length === 1
                          ? t("devices-cal-reset-warning", { scopes: scopesText })
                          : t("devices-batch-reset-cal-warning", { scopes: scopesText, count: entries.length }),
                        true,
                      ),
                    });
                  }}
                />
              </View>
            </View>
          </If>

          <If when={hasAdvancedSection()}>
            <View class="rounded-lg border border-border bg-secondary/20 px-3 py-1">
              <Collapsible
                open={advancedOpen()}
                onOpenChange={(event) => advancedOpen.set(event.open)}
                label={t("devices-batch-advanced-section")}
              >
                <View testID="batch-advanced-content" class="gap-3 pb-2">
                  <If when={remote().womTimeout}>
                    <View class="gap-2">
                      <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                        {t("devices-wom-minutes")}
                      </Text>
                      <View class={rowWrap}>
                        <NumberInput
                          testID="batch-wom-minutes"
                          class="w-36 pointer-coarse:min-h-12"
                          accessibilityLabel={t("devices-wom-minutes")}
                          value={womMinutes()}
                          min={1}
                          max={35791}
                          step={1}
                          disabled={busy()}
                          onChange={(event) => womMinutes.set(event.value)}
                        />
                        <Button
                          class={touch}
                          size="sm"
                          testID="batch-wom-set"
                          label={t("devices-wom-set")}
                          busy={pending() === "womSet"}
                          disabled={busy() || !validWomMinutes() || !eligibleEntries("womTimeout").length}
                          onPress={() => void runBatchCommand({
                            id: "womSet",
                            command: "womTimeout",
                            action: { setWomTimeout: { minutes: womMinutes()! } },
                            actionLabel: t("devices-wom-set"),
                          })}
                        />
                        <Button
                          class={touch}
                          size="sm"
                          variant="ghost"
                          testID="batch-wom-reset"
                          label={t("devices-wom-reset")}
                          busy={pending() === "womReset"}
                          disabled={busy() || !eligibleEntries("womTimeout").length}
                          onPress={() => void runBatchCommand({
                            id: "womReset",
                            command: "womTimeout",
                            action: "resetWomTimeout",
                            actionLabel: t("devices-wom-reset"),
                            confirm: (entries) => confirmDialog(
                              t("devices-wom-reset"),
                              entries.length === 1
                                ? t("devices-wom-reset-warning")
                                : t("devices-batch-wom-reset-warning", { count: entries.length }),
                              false,
                            ),
                          })}
                        />
                      </View>
                    </View>
                  </If>

                  <If when={remote().testMode}>
                    <View class={`gap-2${remote().womTimeout ? " border-t border-border pt-2" : ""}`}>
                      <View class="gap-0.5">
                        <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                          {t("devices-test-mode")}
                        </Text>
                        <CardDescription>{t("devices-test-mode-hint")}</CardDescription>
                      </View>
                      <View class="gap-1.5">
                        <Text class="text-muted-foreground" style={typeXsStyle()}>
                          {t("devices-test-mode-tps")}
                        </Text>
                        <View class={rowWrap}>
                          <NumberInput
                            testID="batch-test-mode-tps"
                            class="w-36 pointer-coarse:min-h-12"
                            accessibilityLabel={t("devices-test-mode-tps")}
                            value={testTps()}
                            min={0}
                            max={1000}
                            step={10}
                            disabled={busy()}
                            onChange={(event) => testTps.set(event.value)}
                          />
                          <Each of={TEST_MODE_PRESETS}>
                            {(preset) => (
                              <Button
                                class={touch}
                                size="sm"
                                testID={`batch-test-mode-tps-${preset()}`}
                                variant={testTps() === preset() ? "primary" : "secondary"}
                                selected={testTps() === preset()}
                                label={preset() === 0
                                  ? t("devices-test-mode-tps-default")
                                  : t("devices-test-mode-tps-preset", { tps: preset() })}
                                disabled={busy()}
                                onPress={() => testTps.set(preset())}
                              />
                            )}
                          </Each>
                        </View>
                      </View>
                      <If when={allSelected()}>
                        <CardDescription testID="batch-test-mode-all-note">
                          {t("devices-test-mode-all-policy-note")}
                        </CardDescription>
                      </If>
                      <View class={rowWrap}>
                        <Button
                          class={touch}
                          size="sm"
                          variant="primary"
                          testID="batch-test-mode-enable"
                          label={t("devices-test-mode-enable")}
                          busy={pending() === "testMode-on"}
                          disabled={!testModeCanEnable()}
                          onPress={() => void runTestMode(true)}
                        />
                        <Button
                          class={touch}
                          size="sm"
                          variant="secondary"
                          testID="batch-test-mode-disable"
                          label={t("devices-test-mode-disable")}
                          busy={pending() === "testMode-off"}
                          disabled={!testModeCanDisable()}
                          onPress={() => void runTestMode(false)}
                        />
                      </View>
                    </View>
                  </If>

                  <If when={remote().tdma}>
                    <View class={`${rowWrap}${remote().womTimeout || remote().testMode ? " border-t border-border pt-2" : ""}`}>
                      <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
                        {t("devices-tdma")}
                      </Text>
                      <View class="flex-row gap-1">
                        <Button
                          class={`min-w-24 ${touch}`}
                          size="sm"
                          testID="batch-tdma-on"
                          label={t("devices-cal-send-on")}
                          accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-on")}`}
                          busy={pending() === "tdma-on"}
                          disabled={busy() || !eligibleEntries("tdma").length}
                          onPress={() => void runBatchCommand({
                            id: "tdma-on",
                            command: "tdma",
                            action: { setTdma: { enabled: true } },
                            actionLabel: `${t("devices-tdma")} · ${t("devices-cal-send-on")}`,
                          })}
                        />
                        <Button
                          class={`min-w-24 ${touch}`}
                          size="sm"
                          testID="batch-tdma-off"
                          label={t("devices-cal-send-off")}
                          accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-off")}`}
                          busy={pending() === "tdma-off"}
                          disabled={busy() || !eligibleEntries("tdma").length}
                          onPress={() => void runBatchCommand({
                            id: "tdma-off",
                            command: "tdma",
                            action: { setTdma: { enabled: false } },
                            actionLabel: `${t("devices-tdma")} · ${t("devices-cal-send-off")}`,
                            confirm: () => confirmDialog(t("devices-tdma"), t("devices-tdma-off-warning"), true),
                          })}
                        />
                      </View>
                    </View>
                  </If>

                  <If when={hasSettingsSection()}>
                    <View class={`gap-2${remote().womTimeout || remote().testMode || remote().tdma ? " border-t border-border pt-2" : ""}`}>
                      <View class="gap-0.5">
                        <Text class="font-medium text-foreground">{t("devices-batch-section-settings")}</Text>
                        <CardDescription>{t("devices-cal-write-only-note")}</CardDescription>
                      </View>

                      <If when={remote().magToggle}>
                        <View class="gap-1">
                          <View class={rowWrap}>
                            <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
                              {t("devices-cal-mag-toggle")}
                            </Text>
                            <View class="flex-row gap-1">
                              <Button
                                class={`min-w-24 ${touch}`}
                                size="sm"
                                testID="batch-mag-toggle-on"
                                label={t("devices-cal-send-on")}
                                accessibilityLabel={`${t("devices-cal-mag-toggle")} · ${t("devices-cal-send-on")}`}
                                busy={pending() === "magToggle-on"}
                                disabled={busy() || !magToggleEligible().length}
                                onPress={() => void runBatchCommand({
                                  id: "magToggle-on",
                                  command: "magToggle",
                                  action: { setMagnetometer: { enabled: true } },
                                  actionLabel: `${t("devices-cal-mag-toggle")} · ${t("devices-cal-send-on")}`,
                                })}
                              />
                              <Button
                                class={`min-w-24 ${touch}`}
                                size="sm"
                                testID="batch-mag-toggle-off"
                                label={t("devices-cal-send-off")}
                                accessibilityLabel={`${t("devices-cal-mag-toggle")} · ${t("devices-cal-send-off")}`}
                                busy={pending() === "magToggle-off"}
                                disabled={busy() || !magToggleEligible().length}
                                onPress={() => void runBatchCommand({
                                  id: "magToggle-off",
                                  command: "magToggle",
                                  action: { setMagnetometer: { enabled: false } },
                                  actionLabel: `${t("devices-cal-mag-toggle")} · ${t("devices-cal-send-off")}`,
                                })}
                              />
                            </View>
                          </View>
                          <If when={selectedEntries().length > 0 && magToggleEligible().length < selectedEntries().length}>
                            <CardDescription testID="batch-mag-toggle-eligible">
                              {t("devices-batch-mag-eligible", { count: magToggleEligible().length })}
                            </CardDescription>
                          </If>
                        </View>
                      </If>

                      <If when={remote().magAuto}>
                        <View class="gap-1">
                          <View class={rowWrap}>
                            <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
                              {t("devices-cal-mag-auto")}
                            </Text>
                            <View class="flex-row gap-1">
                              <Button
                                class={`min-w-24 ${touch}`}
                                size="sm"
                                testID="batch-mag-auto-on"
                                label={t("devices-cal-send-on")}
                                accessibilityLabel={`${t("devices-cal-mag-auto")} · ${t("devices-cal-send-on")}`}
                                busy={pending() === "magAuto-on"}
                                disabled={busy() || !magAutoEligible().length}
                                onPress={() => void runBatchCommand({
                                  id: "magAuto-on",
                                  command: "magAuto",
                                  action: { setMagnetometerAuto: { enabled: true } },
                                  actionLabel: `${t("devices-cal-mag-auto")} · ${t("devices-cal-send-on")}`,
                                })}
                              />
                              <Button
                                class={`min-w-24 ${touch}`}
                                size="sm"
                                testID="batch-mag-auto-off"
                                label={t("devices-cal-send-off")}
                                accessibilityLabel={`${t("devices-cal-mag-auto")} · ${t("devices-cal-send-off")}`}
                                busy={pending() === "magAuto-off"}
                                disabled={busy() || !magAutoEligible().length}
                                onPress={() => void runBatchCommand({
                                  id: "magAuto-off",
                                  command: "magAuto",
                                  action: { setMagnetometerAuto: { enabled: false } },
                                  actionLabel: `${t("devices-cal-mag-auto")} · ${t("devices-cal-send-off")}`,
                                })}
                              />
                            </View>
                          </View>
                          <If when={selectedEntries().length > 0 && magAutoEligible().length < selectedEntries().length}>
                            <CardDescription testID="batch-mag-auto-eligible">
                              {t("devices-batch-mag-eligible", { count: magAutoEligible().length })}
                            </CardDescription>
                          </If>
                        </View>
                      </If>

                      <If when={remote().tcalSettings}>
                        <Each of={TCAL_SETTINGS} key={(item) => item.setting}>
                          {(item) => (
                            <View class={rowWrap}>
                              <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
                                {t(item().labelKey)}
                              </Text>
                              <View class="flex-row gap-1">
                                <Button
                                  class={`min-w-24 ${touch}`}
                                  size="sm"
                                  testID={`batch-tcal-${item().setting}-on`}
                                  label={t("devices-cal-send-on")}
                                  accessibilityLabel={`${t(item().labelKey)} · ${t("devices-cal-send-on")}`}
                                  busy={pending() === `tcal-${item().setting}-on`}
                                  disabled={busy() || !eligibleEntries("tcalSettings").length}
                                  onPress={() => void runBatchCommand({
                                    id: `tcal-${item().setting}-on`,
                                    command: "tcalSettings",
                                    action: { setTcal: { setting: item().setting, enabled: true } },
                                    actionLabel: `${t(item().labelKey)} · ${t("devices-cal-send-on")}`,
                                  })}
                                />
                                <Button
                                  class={`min-w-24 ${touch}`}
                                  size="sm"
                                  testID={`batch-tcal-${item().setting}-off`}
                                  label={t("devices-cal-send-off")}
                                  accessibilityLabel={`${t(item().labelKey)} · ${t("devices-cal-send-off")}`}
                                  busy={pending() === `tcal-${item().setting}-off`}
                                  disabled={busy() || !eligibleEntries("tcalSettings").length}
                                  onPress={() => void runBatchCommand({
                                    id: `tcal-${item().setting}-off`,
                                    command: "tcalSettings",
                                    action: { setTcal: { setting: item().setting, enabled: false } },
                                    actionLabel: `${t(item().labelKey)} · ${t("devices-cal-send-off")}`,
                                  })}
                                />
                              </View>
                            </View>
                          )}
                        </Each>
                      </If>
                    </View>
                  </If>

                  <If when={remote().enterDfuUf2 || remote().enterDfuBle}>
                    <View class={`${rowWrap}${remote().womTimeout || remote().testMode || remote().tdma || hasSettingsSection() ? " border-t border-border pt-2" : ""}`}>
                      <If when={remote().enterDfuUf2}>
                        <Button
                          class={touch}
                          size="sm"
                          variant="destructive"
                          icon="usb"
                          testID="batch-dfu-uf2"
                          label={`${t("settings-serial-dfu")} UF2`}
                          busy={pending() === "dfu-uf2"}
                          disabled={busy() || !eligibleEntries("enterDfuUf2").length}
                          onPress={() => void runBatchCommand({
                            id: "dfu-uf2",
                            command: "enterDfuUf2",
                            action: { enterDfu: { mode: "uf2" } },
                            actionLabel: `${t("settings-serial-dfu")} UF2`,
                            confirm: (entries) => confirmDialog(
                              `${t("settings-serial-dfu")} UF2`,
                              entries.length === 1
                                ? t("devices-tracker-dfu-warning", { name: entries[0].name })
                                : t("devices-batch-dfu-warning", { count: entries.length }),
                              true,
                            ),
                          })}
                        />
                      </If>
                      <If when={remote().enterDfuBle}>
                        <Button
                          class={touch}
                          size="sm"
                          variant="destructive"
                          icon="radio"
                          testID="batch-dfu-ble"
                          label={`${t("settings-serial-dfu")} BLE`}
                          busy={pending() === "dfu-ble"}
                          disabled={busy() || !eligibleEntries("enterDfuBle").length}
                          onPress={() => void runBatchCommand({
                            id: "dfu-ble",
                            command: "enterDfuBle",
                            action: { enterDfu: { mode: "ble" } },
                            actionLabel: `${t("settings-serial-dfu")} BLE`,
                            confirm: (entries) => confirmDialog(
                              `${t("settings-serial-dfu")} BLE`,
                              entries.length === 1
                                ? t("devices-tracker-dfu-warning", { name: entries[0].name })
                                : t("devices-batch-dfu-warning", { count: entries.length }),
                              true,
                            ),
                          })}
                        />
                      </If>
                    </View>
                  </If>
                </View>
              </Collapsible>
            </View>
          </If>
        </View>
      </Scroll>

      <If when={feedback()}>
        {(notice) => (
          <View class="flex-row items-center gap-2">
            <Icon
              name={notice().kind === "error" ? "alert-circle" : "check"}
              tone={notice().kind === "error" ? "destructive" : "success"}
            />
            <Text
              testID="batch-feedback"
              role={notice().kind === "error" ? "alert" : undefined}
              class={`min-w-0 flex-1 ${notice().kind === "error" ? "text-destructive" : "text-muted-foreground"}`}
              style={typeSmStyle()}
            >
              {notice().text}
            </Text>
            <If when={notice().kind === "error"}>
              <IconButton
                class={touchIcon}
                size="sm"
                icon="close"
                accessibilityLabel={t("devices-dismiss")}
                tooltip={<Tooltip label={t("devices-dismiss")} />}
                onPress={() => feedback.set(null)}
              />
            </If>
          </View>
        )}
      </If>

      <View class="flex-row flex-wrap justify-end gap-2">
        <Button
          testID="batch-close"
          class={touch}
          label={t("titlebar-close")}
          disabled={busy()}
          onPress={() => props.onClose()}
        />
      </View>
    </Dialog>
  );
}
