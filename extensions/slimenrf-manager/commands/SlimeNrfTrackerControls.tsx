import { cleanup, computed, linkedSignal, Scroll, signal, Text, View, type Signal } from "nsh";
import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  findManagedReceiver,
  findManagedTracker,
  formatActionError,
  isSlimeNrfFamily,
  sameTarget,
  typeSmStyle,
  typeXsStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  CalibrationResetScope,
  DangoFbtPluginApi,
  FrozenTrackerTarget,
  PluginTrackerMagnetometerState,
  RemoteTrackerCommands,
  TcalSetting,
  TrackerAction,
  TrackerCapabilities,
} from "../host";
import { supportsWirelessTrackerCommand } from "./ReceiverBatchCommandsDialog";

export interface SlimeNrfMagState {
  readonly busy: Signal<boolean>;
  readonly error: Signal<string | null>;
  refs: number;
}

export interface SlimeNrfTrackerControlsProps {
  host: DangoFbtPluginApi;
  persistentId: string;
  pluginId?: string;
  magnetometer?: PluginTrackerMagnetometerState | (() => PluginTrackerMagnetometerState | undefined);
  magState?: SlimeNrfMagState;
  onMagStateRelease?: () => void;
  isExtensionDisposed?: () => boolean;
}

const touch = "pointer-coarse:min-h-12";
const controlRow = "flex-row flex-wrap items-center gap-2";
const TEST_MODE_PRESETS = [0, 50, 100, 200, 500] as const;
const RESET_SCOPES: readonly CalibrationResetScope[] = ["zro", "acc", "mag", "tcal", "bat"];
const SCOPE_LABELS: Record<CalibrationResetScope, string> = {
  zro: "devices-cal-zro",
  acc: "devices-cal-accel",
  mag: "devices-cal-mag",
  tcal: "devices-cal-tcal",
  bat: "devices-cal-battery",
};
const SETTING_LABELS: Record<TcalSetting | "mag", string> = {
  mag: "devices-cal-mag-auto",
  compensation: "devices-cal-compensation",
  autoSampling: "devices-cal-auto-sampling",
  onBoot: "devices-cal-on-boot",
};

export function SlimeNrfTrackerControls(props: SlimeNrfTrackerControlsProps) {
  const managedTracker = computed(() => {
    const device = findManagedTracker(props.host.devices.snapshot(), props.persistentId);
    if (!device || device.capabilities.link === "external" || !isSlimeNrfFamily(device.capabilities.family)) {
      return undefined;
    }
    return device;
  });

  const receiver = computed(() => {
    const link = managedTracker()?.capabilities.link;
    if (link && link !== "external" && "wirelessViaReceiver" in link) {
      return findManagedReceiver(props.host.devices.snapshot(), link.wirelessViaReceiver.receiverSerial);
    }
    return undefined;
  });

  const controlTarget = computed<FrozenTrackerTarget | null>(() => {
    const device = managedTracker();
    if (!device?.online || !device.target) return null;
    const link = device.capabilities.link;
    if ("wireless" in device.target || (link !== "external" && "wirelessViaReceiver" in link)) {
      const receiverSerial = link !== "external" && "wirelessViaReceiver" in link
        ? link.wirelessViaReceiver.receiverSerial
        : ("wireless" in device.target ? device.target.wireless.receiverSerial : null);
      if (!receiverSerial) return null;
      return props.host.devices.resolveWirelessTrackerTarget?.(receiverSerial, device.persistentId) ?? null;
    }
    if ("directSerial" in device.target && !props.host.platform.desktopSerialAndFlash) return null;
    return device.target;
  }, {
    equals: (a, b) => a === b || (Boolean(a) && Boolean(b) && sameTarget(a!, b!)),
  });

  function canSend(command?: keyof RemoteTrackerCommands): boolean {
    const target = controlTarget();
    if (!target || !("wireless" in target)) return Boolean(target);
    const rx = receiver();
    const device = managedTracker();
    return Boolean(command && rx && device && supportsWirelessTrackerCommand(rx, device, command));
  }

  return (
    <If when={managedTracker()}>
      {(device) => (
        <Each of={[controlTarget()]}>
          {() => (
            <SlimeNrfTrackerControlsBody
              host={props.host}
              pluginId={props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID}
              persistentId={device().persistentId}
              target={controlTarget()}
              capabilities={device().capabilities}
              canSend={canSend}
              magnetometer={props.magnetometer}
              magState={props.magState}
              onMagStateRelease={props.onMagStateRelease}
              isExtensionDisposed={props.isExtensionDisposed}
            />
          )}
        </Each>
      )}
    </If>
  );
}

interface SlimeNrfTrackerControlsBodyProps {
  host: DangoFbtPluginApi;
  pluginId: string;
  persistentId: string;
  target: FrozenTrackerTarget | null;
  capabilities: TrackerCapabilities;
  canSend: (command?: keyof RemoteTrackerCommands) => boolean;
  magnetometer?: PluginTrackerMagnetometerState | (() => PluginTrackerMagnetometerState | undefined);
  magState?: SlimeNrfMagState;
  onMagStateRelease?: () => void;
  isExtensionDisposed?: () => boolean;
}

function SlimeNrfTrackerControlsBody(props: SlimeNrfTrackerControlsBodyProps) {
  const {
    AlertDialog,
    Badge,
    Button,
    Card,
    CardDescription,
    CardTitle,
    Checkbox,
    Collapsible,
    IconButton,
    NumberInput,
    Popover,
    Switch,
    Tooltip,
  } = props.host.ui;

  const t: PluginTranslate = (key, args) => props.host.i18n.t(key, args);
  const caps = () => props.capabilities;
  const cal = () => caps().calibrations;
  const name = () => props.host.devices.trackerDisplayName(props.persistentId);

  const canCalibrate = computed(() =>
    Boolean(props.host.devices.openCalibrationFor)
    && Object.values(cal()).includes("available"),
  );
  const canUpdate = computed(() => {
    const fw = caps().firmwareUpdate;
    const platform = props.host.platform;
    return Boolean(props.host.devices.openFirmwareFor)
      && (fw.esbApp
        || fw.esbBootloader
        || (platform.desktopSerialAndFlash && fw.espSerial === "available")
        || (!platform.isMobile && fw.uf2 === "available"));
  });
  const canIdentify = () => caps().identify && props.canSend("identify");
  const canSleep = () => caps().power.womSleep && props.canSend("womSleep");
  const canShutdown = () => caps().power.shutdown && props.canSend("shutdown");
  const quick = computed(() =>
    canCalibrate() || canUpdate() || canIdentify(),
  );

  const magAuto = () => cal().magOnline === "available" && props.canSend("magAuto");
  const tcalSettings = () => cal().tcalSettings === "available" && props.canSend("tcalSettings");
  const canTestMode = () => caps().debug.testMode && props.canSend("testMode");
  const canTdma = () => caps().debug.tdma && props.canSend("tdma");
  const hasTimeout = computed(() => caps().power.womTimeout && props.canSend("womTimeout"));
  const hasWriteOnly = computed(() => magAuto() || tcalSettings());
  const hasSettings = computed(() => hasTimeout() || hasWriteOnly() || canTestMode() || canTdma());

  const trackerId = computed(() => props.persistentId);
  const settingsOpen = linkedSignal(() => {
    trackerId();
    return false;
  });
  const isWirelessTarget = () => Boolean(props.target && "wireless" in props.target);
  const testTps = linkedSignal<number | null>(() => {
    trackerId();
    return 0;
  });
  const validTestTps = () => {
    if (!isWirelessTarget()) return true;
    const value = testTps();
    return value !== null && Number.isInteger(value) && value >= 0 && value <= 1000;
  };
  const tdmaLastSent = linkedSignal<boolean | null>(() => {
    trackerId();
    return null;
  });

  const more = signal(false);
  const choosingScopes = signal(false);
  const selected = signal<readonly CalibrationResetScope[]>([]);
  const scopes = computed(() =>
    props.canSend("resetScopes") ? RESET_SCOPES.filter((scope) => caps().resets[scope]) : [],
  );
  const minutes = signal<number | null>(null);
  const validMinutes = () => {
    const value = minutes();
    return value !== null && Number.isInteger(value) && value >= 1 && value <= 35791;
  };
  const magState: SlimeNrfMagState = props.magState ?? {
    busy: signal(false),
    error: signal<string | null>(null),
    refs: 0,
  };
  if (props.magState) {
    magState.refs += 1;
    cleanup(() => {
      magState.refs = Math.max(0, magState.refs - 1);
      props.onMagStateRelease?.();
    });
  }

  const mag = () => (typeof props.magnetometer === "function" ? props.magnetometer() : props.magnetometer);
  const showFirmwareMag = () => mag()?.control === "firmware";
  const canToggleMag = computed(() =>
    Boolean(
      showFirmwareMag()
      && mag()?.supported !== false
      && cal().magToggle === "available"
      && props.canSend("magToggle")
      && props.target
      && !props.host.devices.busy(),
    ),
  );

  const pending = signal(false);
  const disabled = () => pending() || magState.busy() || props.host.devices.busy();
  const error = signal<string | null>(null);
  const receipt = signal<string | null>(null);
  let disposed = false;
  cleanup(() => { disposed = true; });

  const extensionGone = () =>
    Boolean(props.isExtensionDisposed?.() || props.host.isExtensionActive?.(props.pluginId) === false);

  async function setMagnetometer(enabled: boolean): Promise<void> {
    if (extensionGone() || pending() || magState.busy() || !canToggleMag()) return;
    const devices = props.host.devices;
    const target = props.target;
    if (!target) return;
    magState.busy.set(true);
    magState.error.set(null);
    try {
      await devices.executeTrackerAction(target, { setMagnetometer: { enabled } }, {
        pluginId: props.pluginId,
      });
    } catch {
      if (!extensionGone()) magState.error.set(t("tracker-detail-mag_error"));
    } finally {
      if (!extensionGone()) {
        magState.busy.set(false);
        props.onMagStateRelease?.();
      }
    }
  }

  async function send(
    action: TrackerAction,
    confirmation?: { label: string; warning: string; available: () => boolean },
  ): Promise<boolean> {
    if (disposed || extensionGone() || disabled()) return false;
    const devices = props.host.devices;
    const target = props.target;
    if (!target) return false;
    const id = props.persistentId;
    pending.set(true);
    error.set(null);
    receipt.set(null);
    try {
      if (confirmation) {
        const answer = await AlertDialog.show({
          title: t("devices-cal-confirm-target", { name: name(), action: confirmation.label }),
          description: confirmation.warning,
          actions: [
            { id: "cancel", label: t("devices-cal-cancel"), role: "cancel" },
            {
              id: "confirm",
              label: confirmation.label,
              role:
                action === "enterWomSleep"
                || action === "reboot"
                || (typeof action === "object" && "enterDfu" in action)
                  ? "default"
                  : "destructive",
            },
          ],
          closeOnEscape: true,
        });
        if (answer.action !== "confirm" || disposed || extensionGone()) return false;
        if (
          devices !== props.host.devices
          || id !== props.persistentId
          || !props.target
          || !sameTarget(target, props.target)
          || !confirmation.available()
        ) {
          error.set(t("devices-error-changed"));
          return false;
        }
        if (devices.busy()) {
          error.set(t("devices-error-busy"));
          return false;
        }
      }
      if (disposed || extensionGone()) return false;
      const result = await devices.executeTrackerAction(target, action, {
        pluginId: props.pluginId,
      });
      if (disposed) return false;
      if (typeof result === "object" && "womTimeout" in result) {
        minutes.set(result.womTimeout.minutes);
      } else {
        if (action === "resetWomTimeout") minutes.set(null);
        receipt.set(
          result === "complete" || typeof result === "object"
            ? "devices-cal-complete"
            : result === "accepted"
              ? "devices-cal-accepted"
              : "devices-cal-sent",
        );
      }
      return true;
    } catch (cause) {
      if (!disposed) error.set(formatActionError(cause, t));
      return false;
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  const maintenance = [
    {
      id: "sleep",
      icon: "moon",
      tone: "warning-text",
      label: "devices-sleep",
      warning: "devices-sleep-warning",
      available: () => canSleep(),
    },
    {
      id: "shutdown",
      icon: "power",
      tone: "destructive",
      label: "devices-shutdown",
      warning: "devices-shutdown-warning",
      available: () => canShutdown(),
    },
    {
      id: "reboot",
      icon: "rotate-ccw",
      tone: "warning-text",
      label: "devices-reboot",
      warning: "devices-tracker-reboot-warning",
      available: () => caps().power.reboot && props.canSend("reboot"),
    },
    {
      id: "scanImu",
      icon: "search",
      tone: "foreground",
      label: "devices-scan-imu",
      available: () => caps().scanImu && props.canSend("scanImu"),
    },
    {
      id: "meow",
      icon: "bell",
      tone: "foreground",
      label: "devices-meow",
      available: () => caps().debug.meow && props.canSend("meow"),
    },
    {
      id: "fusionReset",
      icon: "crosshair",
      tone: "warning-text",
      label: "devices-fusion-reset",
      warning: "devices-fusion-reset-warning",
      available: () => caps().resets.fusion && props.canSend("fusionReset"),
    },
    {
      id: "dfu-uf2",
      icon: "usb",
      tone: "warning-text",
      label: "settings-serial-dfu",
      warning: "devices-tracker-dfu-warning",
      available: () => caps().enterDfu.uf2 && props.canSend("enterDfuUf2"),
    },
    {
      id: "dfu-ble",
      icon: "radio",
      tone: "warning-text",
      label: "settings-serial-dfu",
      warning: "devices-tracker-dfu-warning",
      available: () => caps().enterDfu.ble && props.canSend("enterDfuBle"),
    },
    {
      id: "clearMagnetometerCalibration",
      icon: "rotate-ccw",
      tone: "destructive",
      label: "devices-cal-mag-clear",
      warning: "devices-cal-clear-warning",
      available: () => cal().magCal === "available" && props.canSend("magCal"),
    },
    {
      id: "resetCalibration",
      icon: "reset",
      tone: "destructive",
      label: "devices-cal-reset",
      available: () => scopes().length > 0,
    },
    {
      id: "unpair",
      icon: "wifi-off",
      tone: "destructive",
      label: "devices-unpair",
      warning: "devices-unpair-warning",
      available: () => caps().unpair && props.canSend("unpair"),
    },
    {
      id: "factoryReset",
      icon: "alert-triangle",
      tone: "destructive",
      label: "settings-serial-factory_reset",
      warning: "devices-tracker-factory-warning",
      available: () => caps().resets.factoryReset && props.canSend(),
    },
  ] as const;

  type MaintenanceItem = typeof maintenance[number];
  const supported = computed(() =>
    props.target ? maintenance.filter((item) => item.available()) : [],
  );
  const labelFor = (item: MaintenanceItem) =>
    t(item.label) + (item.id === "dfu-uf2" ? " UF2" : item.id === "dfu-ble" ? " BLE" : "");

  function maintain(item: MaintenanceItem) {
    more.set(false);
    if (disabled() || !item.available()) return;
    if (item.id === "resetCalibration") {
      choosingScopes.set(true);
      return;
    }
    if (item.id === "scanImu" || item.id === "meow") {
      void send(item.id);
      return;
    }
    const command: TrackerAction = item.id === "dfu-uf2" || item.id === "dfu-ble"
      ? { enterDfu: { mode: item.id === "dfu-uf2" ? "uf2" : "ble" } }
      : item.id === "sleep"
        ? "enterWomSleep"
        : item.id;
    void send(command, {
      label: item.id === "clearMagnetometerCalibration" ? t("devices-cal-clear-confirm") : labelFor(item),
      warning: item.id === "shutdown" ? t(item.warning) : t(item.warning, { name: name() }),
      available: item.available,
    });
  }

  function closeScopes() {
    selected.set([]);
    choosingScopes.set(false);
  }

  const choices = computed(() => scopes().filter((scope) => selected().includes(scope)));

  async function reset() {
    const requested = choices();
    if (!requested.length) return;
    if (
      await send(
        { resetCalibration: { scopes: requested } },
        {
          label: t("devices-cal-reset-confirm"),
          warning: t("devices-cal-reset-warning", {
            scopes: requested.map((scope) => t(SCOPE_LABELS[scope])).join(", "),
          }),
          available: () => requested.every((scope) => scopes().includes(scope)),
        },
      )
    ) {
      closeScopes();
    }
  }

  function Setting(settingProps: { id: TcalSetting | "mag" }) {
    const lastSent = signal<boolean | null>(null);
    const testID = () => settingProps.id === "mag" ? "tracker-mag-auto" : `tracker-tcal-${settingProps.id}`;
    async function change(enabled: boolean) {
      const id = settingProps.id;
      if (await send(id === "mag" ? { setMagnetometerAuto: { enabled } } : { setTcal: { setting: id, enabled } })) {
        lastSent.set(enabled);
      }
    }
    return (
      <View class={controlRow}>
        <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
          {t(SETTING_LABELS[settingProps.id])}
        </Text>
        <View class="flex-row gap-1">
          <Each of={[true, false]}>
            {(enabled) => (
              <Button
                class={`min-w-24 ${touch}`}
                size="sm"
                testID={`${testID()}-${enabled() ? "on" : "off"}`}
                label={t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")}
                accessibilityLabel={`${t(SETTING_LABELS[settingProps.id])} · ${t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")}`}
                variant={lastSent() === enabled() ? "primary" : "secondary"}
                selected={lastSent() === enabled()}
                disabled={disabled()}
                onPress={() => void change(enabled())}
              />
            )}
          </Each>
        </View>
      </View>
    );
  }

  return (
    <If when={quick() || supported().length > 0 || hasSettings() || hasTimeout() || showFirmwareMag()}>
      <Card testID="tracker-device-controls" class="gap-3">
        <View class={controlRow}>
          <CardTitle class="min-w-32 flex-1">{t("devices-tracker-controls")}</CardTitle>
          <If when={disabled()}><Badge class="self-center" label={t("tracker-status-busy")} /></If>
          <If when={supported().length > 0}>
            <Popover
              open={more()}
              align="end"
              onOpenChange={(event) => more.set(event.open)}
              popupClass="w-64 p-1"
              trigger={(
                <IconButton
                  testID="tracker-maintenance-menu"
                  icon="more"
                  accessibilityLabel={t("navbar-more")}
                  tooltip={<Tooltip label={t("navbar-more")} />}
                  hasPopup
                  expanded={more()}
                  disabled={disabled()}
                  class="self-center pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                />
              )}
            >
              <Scroll class="max-h-80">
                <View>
                  <Each of={supported()} key={(item) => item.id}>
                    {(item, index) => (
                      <View
                        class={
                          index() > 0
                          && item().tone === "destructive"
                          && supported()[index() - 1]?.tone !== "destructive"
                            ? "border-t border-border mt-1 pt-1"
                            : undefined
                        }
                      >
                        <Button
                          class={`${touch} w-full justify-start${item().tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
                          testID={`tracker-${item().id}`}
                          label={labelFor(item())}
                          disabled={disabled()}
                          variant="ghost"
                          icon={item().icon}
                          iconTone={item().tone}
                          onPress={() => maintain(item())}
                        />
                      </View>
                    )}
                  </Each>
                </View>
              </Scroll>
            </Popover>
          </If>
        </View>

        <If when={quick()}>
          <View class={controlRow}>
            <If when={canIdentify()}>
              <Button
                class={touch}
                icon="zap"
                testID="tracker-identify"
                label={t("devices-identify")}
                disabled={disabled()}
                onPress={() => void send("identify")}
              />
            </If>
            <If when={canCalibrate()}>
              <Button
                class={touch}
                icon="sliders"
                testID="tracker-calibrate"
                label={t("settings-serial-calibrate")}
                disabled={disabled()}
                onPress={() => props.host.devices.openCalibrationFor?.(props.persistentId)}
              />
            </If>
            <If when={canUpdate()}>
              <Button
                class={touch}
                icon="download"
                testID="tracker-firmware"
                label={t("firmware-update-title")}
                disabled={disabled()}
                onPress={() => props.host.devices.openFirmwareFor?.(props.persistentId)}
              />
            </If>
          </View>
        </If>

        <If when={showFirmwareMag()}>
          <View class={`flex-row items-center justify-between gap-3${quick() ? " border-t border-border pt-3" : ""}`}>
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                {t("tracker-infos-magnetometer")}
              </Text>
              <If when={mag()?.supported === false}>
                <CardDescription style={typeXsStyle()}>
                  {t("tracker-infos-magnetometer-status-v1", { status: "NOT_SUPPORTED" })}
                </CardDescription>
              </If>
              <If when={magState.error()}>
                {(message) => (
                  <Text role="alert" class="text-destructive" style={typeSmStyle()}>
                    {message()}
                  </Text>
                )}
              </If>
            </View>
            <View class="shrink-0 flex-row items-center gap-2">
              <If when={magState.busy()}>
                <Badge class="self-center" testID="tracker-magnetometer-busy" label={t("tracker-status-busy")} />
              </If>
              <Switch
                class={`self-center ${touch}`}
                testID="tracker-magnetometer"
                accessibilityLabel={t("tracker-infos-magnetometer")}
                checked={mag()?.supported !== false && mag()?.enabled === true}
                disabled={!canToggleMag() || magState.busy() || pending()}
                onChange={(event) => void setMagnetometer(event.checked)}
              />
            </View>
          </View>
        </If>

        <If when={choosingScopes() && scopes().length > 0}>
          <View class="gap-2 border-t border-border pt-3">
            <Text class="font-medium text-card-foreground">{t("devices-cal-reset")}</Text>
            <View class={controlRow}>
              <Each of={scopes()}>
                {(scope) => (
                  <Checkbox
                    class={touch}
                    testID={`tracker-reset-${scope()}`}
                    label={t(SCOPE_LABELS[scope()])}
                    checked={selected().includes(scope())}
                    disabled={disabled()}
                    onChange={(event) => selected.set(
                      event.checked
                        ? [...selected(), scope()]
                        : selected().filter((item) => item !== scope()),
                    )}
                  />
                )}
              </Each>
            </View>
            <View class={controlRow}>
              <Button
                class={touch}
                testID="tracker-reset-cancel"
                label={t("devices-cal-cancel")}
                disabled={disabled()}
                onPress={closeScopes}
              />
              <Button
                class={touch}
                testID="tracker-reset-confirm"
                label={t("devices-cal-reset-confirm")}
                variant="destructive"
                disabled={disabled() || !choices().length}
                onPress={() => void reset()}
              />
            </View>
          </View>
        </If>

        <If when={hasSettings()}>
          <View class="border-t border-border pt-2" testID="tracker-write-only-settings">
            <Collapsible
              open={settingsOpen()}
              onOpenChange={(event) => settingsOpen.set(event.open)}
              label={t("devices-tracker-write-only-settings")}
            >
              <View class="gap-3">
                <If when={hasTimeout()}>
                  <View class={controlRow}>
                    <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                      {t("devices-wom-minutes")}
                    </Text>
                    <NumberInput
                      testID="tracker-wom-minutes"
                      class="w-40 pointer-coarse:min-h-12"
                      accessibilityLabel={t("devices-wom-minutes")}
                      value={minutes()}
                      min={1}
                      max={35791}
                      step={1}
                      disabled={disabled()}
                      onChange={(event) => minutes.set(event.value)}
                    />
                    <Button
                      class={touch}
                      testID="tracker-wom-query"
                      label={t("devices-wom-query")}
                      disabled={disabled()}
                      onPress={() => void send("queryWomTimeout")}
                    />
                    <Button
                      class={touch}
                      testID="tracker-wom-set"
                      label={t("devices-wom-set")}
                      disabled={disabled() || !validMinutes()}
                      onPress={() => void send({ setWomTimeout: { minutes: minutes()! } })}
                    />
                    <Button
                      class={touch}
                      testID="tracker-wom-reset"
                      variant="ghost"
                      label={t("devices-wom-reset")}
                      disabled={disabled()}
                      onPress={() => void send("resetWomTimeout", {
                        label: t("devices-wom-reset"),
                        warning: t("devices-wom-reset-warning"),
                        available: hasTimeout,
                      })}
                    />
                  </View>
                </If>
                <If when={hasWriteOnly()}>
                  <View class={hasTimeout() ? "gap-2 border-t border-border pt-2" : "gap-2"}>
                    <CardDescription>{t("devices-cal-write-only-note")}</CardDescription>
                    <If when={magAuto()}><Setting id="mag" /></If>
                    <If when={tcalSettings()}>
                      <Setting id="compensation" />
                      <Setting id="autoSampling" />
                      <Setting id="onBoot" />
                    </If>
                  </View>
                </If>
                <If when={canTestMode()}>
                  <View class={`gap-2${hasTimeout() || hasWriteOnly() ? " border-t border-border pt-2" : ""}`}>
                  <View class="gap-0.5">
                    <Text class="font-medium text-card-foreground" style={typeSmStyle()}>
                      {t("devices-test-mode")}
                    </Text>
                    <If when={isWirelessTarget()}>
                      <CardDescription>{t("devices-test-mode-hint")}</CardDescription>
                    </If>
                  </View>
                  <If when={isWirelessTarget()}>
                    <View class="gap-1.5">
                      <Text class="text-muted-foreground" style={typeXsStyle()}>
                        {t("devices-test-mode-tps")}
                      </Text>
                      <View class={controlRow}>
                        <NumberInput
                          testID="tracker-test-mode-tps"
                          class="w-36 pointer-coarse:min-h-12"
                          accessibilityLabel={t("devices-test-mode-tps")}
                          value={testTps()}
                          min={0}
                          max={1000}
                          step={10}
                          disabled={disabled()}
                          onChange={(event) => testTps.set(event.value)}
                        />
                        <Each of={TEST_MODE_PRESETS}>
                          {(preset) => (
                            <Button
                              class={touch}
                              size="sm"
                              testID={`tracker-test-mode-tps-${preset()}`}
                              variant={testTps() === preset() ? "primary" : "secondary"}
                              selected={testTps() === preset()}
                              label={preset() === 0
                                ? t("devices-test-mode-tps-default")
                                : t("devices-test-mode-tps-preset", { tps: preset() })}
                              disabled={disabled()}
                              onPress={() => testTps.set(preset())}
                            />
                          )}
                        </Each>
                      </View>
                    </View>
                  </If>
                  <View class={controlRow}>
                    <Button
                      class={touch}
                      size="sm"
                      variant="primary"
                      testID="tracker-test-mode-enable"
                      label={t("devices-test-mode-enable")}
                      disabled={disabled() || !validTestTps()}
                      onPress={() => {
                        const raw = testTps() ?? 0;
                        const tps = isWirelessTarget() && raw > 0 ? raw : null;
                        void send({ setTestMode: { enabled: true, tps } });
                      }}
                    />
                    <Button
                      class={touch}
                      size="sm"
                      variant="secondary"
                      testID="tracker-test-mode-disable"
                      label={t("devices-test-mode-disable")}
                      disabled={disabled()}
                      onPress={() => void send({ setTestMode: { enabled: false, tps: null } })}
                    />
                  </View>
                </View>
              </If>
              <If when={canTdma()}>
                <View class={`${controlRow}${hasTimeout() || hasWriteOnly() || canTestMode() ? " border-t border-border pt-2" : ""}`}>
                  <Text class="min-w-40 flex-1 font-medium text-card-foreground" style={typeSmStyle()}>
                    {t("devices-tdma")}
                  </Text>
                  <View class="flex-row gap-1">
                    <Button
                      class={`min-w-24 ${touch}`}
                      size="sm"
                      testID="tracker-tdma-on"
                      label={t("devices-cal-send-on")}
                      accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-on")}`}
                      variant={tdmaLastSent() === true ? "primary" : "secondary"}
                      selected={tdmaLastSent() === true}
                      disabled={disabled()}
                      onPress={() => {
                        void send({ setTdma: { enabled: true } }).then((ok) => {
                          if (ok) tdmaLastSent.set(true);
                        });
                      }}
                    />
                    <Button
                      class={`min-w-24 ${touch}`}
                      size="sm"
                      testID="tracker-tdma-off"
                      label={t("devices-cal-send-off")}
                      accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-off")}`}
                      variant={tdmaLastSent() === false ? "primary" : "secondary"}
                      selected={tdmaLastSent() === false}
                      disabled={disabled()}
                      onPress={() => {
                        void send(
                          { setTdma: { enabled: false } },
                          {
                            label: t("devices-cal-send-off"),
                            warning: t("devices-tdma-off-warning"),
                            available: canTdma,
                          },
                        ).then((ok) => {
                          if (ok) tdmaLastSent.set(false);
                        });
                      }}
                    />
                  </View>
                </View>
              </If>
              </View>
            </Collapsible>
          </View>
        </If>

        <If when={error()}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
        <If when={receipt()}>{(key) => <CardDescription>{t(key())}</CardDescription>}</If>
      </Card>
    </If>
  );
}
