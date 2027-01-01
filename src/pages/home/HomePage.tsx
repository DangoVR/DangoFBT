import { cleanup, computed, effect, LayoutAnimation, linkedSignal, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh";
import type { ResetSoundType } from "../../desktop/audio";
import type { AppRouter, EngineStore, TrackerKeyId, TrackerSummary } from "../../store";
import { hasMountingGroup, mountingParts, type MountingGroup } from "../../lib/trackerDisplay";
import { GloveCalibration, MOUNTING_METHOD_CARDS, StepAlgorithmSelector, type MountingMethodChoice, type StepAlgorithmChoice } from "../../components";
import { CalibrationError, createCalibrationAction } from "../calibration";
import { Badge, Button, Card, CardTitle, Dialog, Icon, IconButton, Select, Tooltip, type IconName } from "../../ui";
import type { TrackerDetailsLookup } from "./TrackerCard";
import { ReceiverSummarySection, TrackerTable, type HomeTableColumns, type HomeTableColumnWidths, type HomeTableDataColumnId, type SortKey, type SortState, type TrackerGroup, type TrackerLayout } from "./TrackerTable";
import { createTrackerVelocityTracker } from "../../lib/trackerVelocity";
import { createResetCountdown, formatResetError, FULL_COUNTDOWN_MS, MOUNTING_COUNTDOWN_MS, YAW_COUNTDOWN_MS } from "../../lib/resetCountdown";

const transports = ["hid", "wifi", "external", "driver", "vrc", "vmc"] as const;
type Transport = typeof transports[number];
type TrackerPlacement = { key: TrackerKeyId; dongleId?: string; transport: Transport };
const transportInfo = {
  hid: { label: "home-connection_group-hid", icon: "usb" },
  wifi: { label: "home-connection_group-wifi", icon: "wifi" },
  external: { label: "settings-sidebar-trackers", icon: "tracker" },
  driver: { label: "home-connection_group-driver", icon: "headset" },
  vrc: { label: "home-connection_group-vrc", icon: "activity" },
  vmc: { label: "home-connection_group-vmc", icon: "activity" },
} as const satisfies Record<Transport, { label: string; icon: IconName }>;

export interface PendingWifiDevice {
  readonly id: string;
  readonly name: string;
  readonly address?: string;
}

export interface WifiDeviceDecision {
  readonly id: string;
  readonly decision: "accept" | "ignore";
}

export type MaybeAccessor<T> = T | (() => T);

function readProp<T>(value: MaybeAccessor<T>): T {
  return typeof value === "function" ? (value as () => T)() : value;
}

export interface HomeResetAudio {
  playResetInit(kind: ResetSoundType): void;
  playResetTick(kind: ResetSoundType, second: number): void;
}

export interface HomePageProps {
  store: EngineStore;
  router: AppRouter;
  /** Default card/table layout from Settings (`settings.values?.()?.homeLayout`). */
  defaultLayout?: MaybeAccessor<TrackerLayout | undefined>;
  /** Persists card/table layout toggles back to UI preferences. */
  onLayoutChange?: (layout: TrackerLayout) => void;
  /** Whether to include trackers that have not been assigned to a bone. */
  trackerDisplay?: MaybeAccessor<"assigned" | "all" | undefined>;
  /** Visible columns in the Home trackers table. */
  columns?: MaybeAccessor<Partial<HomeTableColumns> | undefined>;
  /** Custom column widths in px for the Home trackers table. */
  columnWidths?: MaybeAccessor<HomeTableColumnWidths | undefined>;
  /** Persists user-resized column widths back to UI preferences. */
  onColumnWidthsChange?: (widths: HomeTableColumnWidths) => void;
  /** Custom order of data columns in the Home trackers table. */
  columnOrder?: MaybeAccessor<readonly HomeTableDataColumnId[] | undefined>;
  /** Persists user-reordered columns back to UI preferences. */
  onColumnOrderChange?: (order: readonly HomeTableDataColumnId[]) => void;
  /** Controlled tracker list sort (`"bodyPart"`, column sort, or `null` for default). */
  sort?: MaybeAccessor<SortState | undefined>;
  /** Persists sort selection back to UI preferences. */
  onSortChange?: (sort: SortState) => void;
  /** Whether to display battery voltage alongside battery percentage. */
  showBatteryVoltage?: MaybeAccessor<boolean | undefined>;
  /** Whether to display numeric RSSI/ping alongside packet loss. */
  showNumericSignal?: MaybeAccessor<boolean | undefined>;
  showMountingAngle?: MaybeAccessor<boolean | undefined>;
  showTrackerStatusDetails?: MaybeAccessor<boolean | undefined>;
  /** Whether to render secondary tracker table text in high-contrast foreground color (developer mode). */
  highContrast?: MaybeAccessor<boolean | undefined>;
  /** Whether to show fractional degrees in the rotation column (developer mode). */
  preciseRotation?: MaybeAccessor<boolean | undefined>;
  /** Whether to display raw unadjusted tracker rotation in the rotation column (developer mode). */
  rawSlimeRotation?: MaybeAccessor<boolean | undefined>;
  /** Checklist warning highlight lookup for individual trackers. */
  trackerWarningFor?: (key: TrackerKeyId) => import("../../store").TrackerChecklistWarning | undefined;
  /** Whether body mounting calibration also includes feet (hides separate Feet button when true). */
  resetMountingFeet?: MaybeAccessor<boolean | undefined>;
  /** Currently selected mounting calibration method. */
  mountingMethod?: MaybeAccessor<"unknown" | "step" | "pose" | "manual" | undefined>;
  /** Persists the user's chosen mounting method from the Home modal. */
  onSelectMountingMethod?: (method: MountingMethodChoice, algorithm?: StepAlgorithmChoice) => Promise<unknown> | void;
  /** External trigger flag (e.g. from the tracking checklist) to launch mounting calibration directly on Home. */
  mountingTriggerPending?: MaybeAccessor<boolean | undefined>;
  /** Clears the external mounting trigger flag once handled by Home. */
  onConsumeMountingTrigger?: () => void;
  /** Renders the Home Settings modal body when clicking the top-right display settings icon. */
  homeSettingsSlot?: () => JSX.Element;
  /** Whether the desktop right sidebar is visible (defaults to true). */
  sidebarVisible?: MaybeAccessor<boolean | undefined>;
  /** Toggles visibility of the desktop right sidebar. */
  onToggleSidebar?: () => void;
  /** Custom dongle names keyed by dongle ID. */
  dongleNames?: MaybeAccessor<Readonly<Record<string, string | null | undefined>> | undefined>;
  /** Reactive inventory of Wi-Fi devices waiting for an explicit decision. */
  pendingWifiDevices?: MaybeAccessor<readonly PendingWifiDevice[] | undefined>;
  onWifiDeviceDecision?: (event: WifiDeviceDecision) => Promise<unknown> | void;
  /** Custom names and receiver associations from the device inventory. */
  trackerDetails?: TrackerDetailsLookup;
  /** Whether the window surface is visible so motion highlights & background samplers pause when minimized. */
  motionActive?: () => boolean;
  /** Desktop audio cue player for reset countdowns and completions. */
  audio?: HomeResetAudio;
  /** Optional countdown duration overrides in milliseconds (defaults: 3s Full/Mounting, 2s Yaw). */
  resetDelaysMs?: () => Partial<Record<"full" | "yaw" | "mounting", number>>;
}

function transportOf(tracker: TrackerSummary): Transport {
  const id = tracker.identity;
  if (id.kind === "Ephemeral") {
    switch (id.origin) {
      case "VrChatOsc": return "vrc";
      case "Vmc": return "vmc";
      // HID v3 IDs currently arrive as session-only hardware named `hid:<id>`.
      case "SessionOnlyHardware": return id.name.startsWith("hid:") ? "hid" : "wifi";
    }
  }
  switch (id.hardwareId.kind) {
    case "HidRadio":
    case "HidRadioV3": return "hid";
    case "Udp": return "wifi";
    case "External": return "external";
    case "Driver": return "driver";
  }
}

function PendingWifiRow(props: Pick<HomePageProps, "store" | "onWifiDeviceDecision"> & { device: PendingWifiDevice }) {
  const pending = signal<WifiDeviceDecision["decision"] | null>(null);
  const error = signal<string | null>(null);
  async function decide(decision: WifiDeviceDecision["decision"]) {
    if (pending() !== null || !props.onWifiDeviceDecision) return;
    pending.set(decision);
    error.set(null);
    try {
      await props.onWifiDeviceDecision({ id: props.device.id, decision });
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      pending.set(null);
    }
  }

  return (
    <View class="gap-1 border-t border-border pt-2">
      <View class="flex-row flex-wrap items-center gap-2">
        <View class="min-w-0 flex-1 gap-1">
          <Text class="font-medium text-foreground">{props.device.name}</Text>
          <If when={props.device.address}>
            {(address) => <Text class="tabular-nums text-muted-foreground">{address()}</Text>}
          </If>
        </View>
        <Button
          testID={`allow-wifi-${props.device.id}`}
          variant="primary"
          label={props.store.t("home-new_trackers-add")}
          busy={pending() === "accept"}
          disabled={pending() != null || props.onWifiDeviceDecision == null}
          onPress={() => { void decide("accept"); }}
        />
        <Button
          testID={`ignore-wifi-${props.device.id}`}
          variant="ghost"
          label={props.store.t("home-new_trackers-ignore")}
          busy={pending() === "ignore"}
          disabled={pending() != null || props.onWifiDeviceDecision == null}
          onPress={() => { void decide("ignore"); }}
        />
      </View>
      <If when={error()}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
    </View>
  );
}

export function PendingWifiCard(props: Pick<HomePageProps, "store" | "onWifiDeviceDecision"> & { devices: readonly PendingWifiDevice[] }) {
  return (
    <Card testID="pending-wifi" class="gap-2">
      <View class="flex-row items-center gap-2">
        <Icon name="wifi" tone="warning-text" />
        <CardTitle class="min-w-0 flex-1">{props.store.t("home-new_trackers-count", { count: props.devices.length })}</CardTitle>
      </View>
      <Each of={props.devices} key={(device) => device.id}>
        {(device) => <PendingWifiRow store={props.store} device={device()} onWifiDeviceDecision={props.onWifiDeviceDecision} />}
      </Each>
    </Card>
  );
}

const resetActions = [
  { id: "full", kind: "Full", label: "reset-full", icon: "reset" },
  { id: "yaw", kind: "Yaw", label: "reset-yaw", icon: "reset" },
] as const;
type HomeReset = typeof resetActions[number]["kind"] | "MountingPose" | MountingGroup | "MountingStep";

function resetSoundOf(kind: HomeReset): ResetSoundType | null {
  switch (kind) {
    case "Full": return "full";
    case "Yaw": return "yaw";
    case "MountingPose":
    case "feet":
    case "toes":
    case "fingers": return "mounting";
    case "MountingStep": return null;
  }
}

function resetCueKeyOf(kind: HomeReset): string | null {
  switch (kind) {
    case "Full": return "home-reset-cue-full";
    case "Yaw": return "home-reset-cue-yaw";
    case "MountingPose": return "home-reset-cue-mounting-pose";
    case "feet": return "home-reset-cue-feet";
    case "fingers": return "home-reset-cue-fingers";
    case "toes": return "home-reset-cue-toes";
    case "MountingStep": return null;
  }
}

function ResetStrip(props: Pick<HomePageProps, "store" | "router" | "resetMountingFeet" | "mountingMethod" | "onSelectMountingMethod" | "mountingTriggerPending" | "onConsumeMountingTrigger" | "audio" | "resetDelaysMs">) {
  const pending = signal<HomeReset | null>(null);
  const finished = signal<HomeReset | null>(null);
  const error = signal<string | null>(null);
  const picker = signal<"save" | "run" | null>(null);
  const choosingStep = signal(false);
  const selection = createCalibrationAction();
  let finishTimer: ReturnType<typeof setTimeout> | null = null;
  let disposed = false;

  const activeMethod = () => readProp(props.mountingMethod) ?? "unknown";
  const drift = () => props.store.t("toolbar-drift_reset");
  const hasAssignedTrackers = computed(() => {
    for (const key of props.store.trackerKeys()) {
      if (props.store.tracker(key)?.assignedBone != null) return true;
    }
    return false;
  });
  const showFeetButton = computed(() => activeMethod() === "pose" && !readProp(props.resetMountingFeet) && hasMountingGroup(props.store, "feet"));
  const fingers = computed(() => hasMountingGroup(props.store, "fingers"));
  const toes = computed(() => hasMountingGroup(props.store, "toes"));
  const countdown = createResetCountdown<HomeReset>((kind) => {
    if (kind === "feet") return showFeetButton();
    if (kind === "fingers") return fingers();
    if (kind === "toes") return toes();
    return true;
  });
  const counting = countdown.counting;
  const activeCue = computed(() => {
    const current = counting();
    if (!current) return null;
    const key = resetCueKeyOf(current.kind);
    return key ? { key, secondsLeft: current.secondsLeft } : null;
  });

  function animateCue() {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeOut", "opacity"));
    }
  }

  function markFinished(kind: HomeReset) {
    if (finishTimer !== null) clearTimeout(finishTimer);
    finished.set(kind);
    finishTimer = setTimeout(() => {
      finishTimer = null;
      if (!disposed) finished.set(null);
    }, 2_000);
  }

  cleanup(() => {
    disposed = true;
    if (finishTimer !== null) {
      clearTimeout(finishTimer);
      finishTimer = null;
    }
  });

  async function executeReset(kind: HomeReset) {
    if (pending() !== null) return;
    pending.set(kind);
    error.set(null);
    try {
      if (kind === "feet" || kind === "fingers" || kind === "toes") {
        await props.store.requestReset({ kind: "MountingPose", parts: mountingParts[kind] });
      } else {
        await props.store.requestReset({ kind });
      }
      if (kind !== "MountingStep") markFinished(kind);
    } catch (cause) {
      error.set(formatResetError(props.store.t, kind, cause));
    } finally {
      pending.set(null);
    }
  }

  function delayMsFor(kind: HomeReset): number {
    const overrides = props.resetDelaysMs?.();
    switch (kind) {
      case "Full": return Math.max(0, overrides?.full ?? FULL_COUNTDOWN_MS);
      case "Yaw": return Math.max(0, overrides?.yaw ?? YAW_COUNTDOWN_MS);
      case "MountingPose":
      case "feet":
      case "toes":
      case "fingers": return Math.max(0, overrides?.mounting ?? MOUNTING_COUNTDOWN_MS);
      case "MountingStep": return 0;
    }
  }

  function reset(kind: HomeReset) {
    if (pending() !== null) return;
    if (counting()?.kind === kind) {
      animateCue();
      countdown.cancel();
      return;
    }
    if (counting() !== null) animateCue();
    countdown.cancel();
    if (!hasAssignedTrackers()) {
      error.set(props.store.t("reset-error-no_trackers"));
      return;
    }
    error.set(null);
    const delayMs = delayMsFor(kind);
    if (delayMs > 0) animateCue();
    countdown.start(
      kind,
      delayMs,
      () => {
        if (delayMs > 0) animateCue();
        void executeReset(kind);
      },
      { audio: props.audio, soundType: resetSoundOf(kind) },
    );
  }

  function runMounting(method: MountingMethodChoice) {
    if (method === "step") {
      reset("MountingStep");
    } else if (method === "pose") {
      reset("MountingPose");
    } else {
      props.router.navigate("/onboarding/mounting/manual");
    }
  }

  function onPrimaryMountingPress() {
    const method = activeMethod();
    if (method === "unknown") {
      picker.set("run");
      return;
    }
    runMounting(method);
  }

  effect(() => {
    if (!readProp(props.mountingTriggerPending)) return;
    queueMicrotask(() => {
      if (disposed || !readProp(props.mountingTriggerPending)) return;
      props.onConsumeMountingTrigger?.();
      onPrimaryMountingPress();
    });
  });

  function showMethods() {
    selection.error.set(null);
    choosingStep.set(false);
  }

  async function chooseMethod(method: MountingMethodChoice, algorithm?: StepAlgorithmChoice) {
    if (method === "step" && !algorithm) {
      selection.error.set(null);
      choosingStep.set(true);
      return;
    }
    const saved = await selection.run(
      () => props.onSelectMountingMethod?.(method, algorithm),
      props.store.t("calibration-mounting-select_error"),
    );
    if (!saved) return;
    const shouldTrigger = picker() === "run";
    picker.set(null);
    showMethods();
    if (shouldTrigger) runMounting(method);
  }

  const primaryMountingKind = (): HomeReset => activeMethod() === "step" ? "MountingStep" : "MountingPose";
  const primaryMountingIcon = (): IconName => {
    switch (activeMethod()) {
      case "step": return "activity";
      case "pose": return "tracker";
      case "manual": return "sliders";
      default: return "circle-help";
    }
  };
  const primaryMountingLabel = () =>
    activeMethod() === "unknown"
      ? props.store.t("toolbar-mounting_calibration-pick_method")
      : props.store.t("toolbar-mounting_calibration-default");

  const buttonClass = (kind: HomeReset) => {
    const tone = finished() === kind
      ? "border-2 border-success"
      : counting()?.kind === kind
        ? "border-2 border-ring"
        : "border border-border/70";
    return `${compactLayout() ? "min-h-11" : "min-h-14"} min-w-0 flex-1 rounded-lg ${tone}`;
  };

  const buttonDisabled = (kind: HomeReset) => {
    if (!hasAssignedTrackers()) return true;
    if (pending() != null) return true;
    const activeCount = counting();
    return activeCount !== null && activeCount.kind !== kind;
  };

  const primaryMountingDisabled = () => {
    if (activeMethod() === "unknown") return pending() != null || counting() != null;
    if (activeMethod() === "manual") return false;
    return buttonDisabled(primaryMountingKind());
  };

  const compactLayout = () => props.router.breakpoints().compactShell;

  function groupButton(group: MountingGroup, icon: IconName) {
    const label = () => props.store.t(`toolbar-mounting_calibration-${group}`);
    const active = () => counting()?.kind === group;
    return (
      <Button
        testID={`reset-mounting-${group}`}
        variant="card" size="sm" class={`${buttonClass(group)} min-h-12 min-w-24`}
        accessibilityLabel={label()} icon={active() ? undefined : icon}
        busy={pending() === group} disabled={buttonDisabled(group)}
        onPress={() => reset(group)}
      >
        <Text class={active()
          ? "text-center text-(length:--type-base) font-bold tabular-nums text-foreground"
          : "min-w-0 shrink text-center text-(length:--type-sm) font-semibold"}>
          {active() ? `${counting()!.secondsLeft}s` : label()}
        </Text>
      </Button>
    );
  }

  return (
    <View testID="home-reset-strip" class="gap-1.5 sm:gap-2">
      <View class={compactLayout() ? "flex-col gap-1.5" : "flex-row items-end gap-2"}>
        <View class="min-w-0 gap-1" style={compactLayout() ? undefined : { flexGrow: 2, flexBasis: 0 }}>
          <View class={`${compactLayout() ? "min-h-5" : "min-h-7"} justify-center`}>
            <Text role="header" class="text-(length:--type-xs) sm:text-(length:--type-sm) font-semibold text-foreground">{drift()}</Text>
          </View>
          <View class="flex-row gap-2">
            <Each of={resetActions} key={(action) => action.id}>
              {(action) => (
                <Button
                  testID={`reset-${action().id}`}
                  variant="card" size="sm" class={buttonClass(action().kind)}
                  accessibilityLabel={props.store.t(action().label)}
                  icon={counting()?.kind === action().kind ? undefined : action().icon}
                  busy={pending() === action().kind}
                  disabled={buttonDisabled(action().kind)}
                  tooltip={!hasAssignedTrackers() ? <Tooltip label={props.store.t("reset-error-no_trackers")} /> : undefined}
                  onPress={() => reset(action().kind)}
                >
                  <Text
                    class={counting()?.kind === action().kind
                      ? "text-center text-(length:--type-base) font-bold tabular-nums text-foreground"
                      : "min-w-0 shrink text-center text-(length:--type-sm) font-semibold"}
                  >
                    {counting()?.kind === action().kind
                      ? `${counting()!.secondsLeft}s`
                      : props.store.t(action().label)}
                  </Text>
                </Button>
              )}
            </Each>
          </View>
        </View>
        <View class="min-w-0 gap-1" style={compactLayout() ? undefined : { flexGrow: showFeetButton() ? 1.5 : 1, flexBasis: 0 }}>
          <View class={`${compactLayout() ? "min-h-6" : "min-h-7"} flex-row items-center gap-1`}>
            <Text role="header" class="min-w-0 flex-1 text-(length:--type-xs) sm:text-(length:--type-sm) font-semibold text-foreground">{props.store.t("navbar-mounting")}</Text>
            <IconButton
              testID="mounting-method-gear"
              size="sm" class="shrink-0" icon="settings" accessibilityLabel={props.store.t("toolbar-mounting_calibration-pick_method")}
              tooltip={<Tooltip label={props.store.t("toolbar-mounting_calibration-pick_method")} />}
              onPress={() => picker.set("save")}
            />
          </View>
          <View class="flex-row gap-2">
            <Button
              testID="reset-mounting"
              variant="card" size="sm" class={buttonClass(primaryMountingKind())}
              accessibilityLabel={props.store.t("reset-mounting")}
              icon={counting()?.kind === primaryMountingKind() ? undefined : primaryMountingIcon()}
              busy={pending() === "MountingPose" || pending() === "MountingStep"}
              disabled={primaryMountingDisabled()}
              tooltip={activeMethod() !== "unknown" && activeMethod() !== "manual" && !hasAssignedTrackers()
                ? <Tooltip label={props.store.t("reset-error-no_trackers")} />
                : undefined}
              onPress={onPrimaryMountingPress}
            >
              <If when={counting()?.kind === primaryMountingKind()} else={(
                <View class="min-w-0 shrink flex-row flex-wrap items-center justify-center gap-1">
                  <Text class="min-w-0 shrink text-center text-(length:--type-sm) font-semibold">
                    {primaryMountingLabel()}
                  </Text>
                  <If when={activeMethod() !== "unknown"}>
                    <Text
                      testID="reset-mounting-mode-badge"
                      class="shrink-0 rounded bg-secondary/80 px-1.5 py-0.5 text-(length:--type-xs) font-medium text-muted-foreground"
                    >
                      {props.store.t(`toolbar-mounting-mode-${activeMethod()}`)}
                    </Text>
                  </If>
                </View>
              )}>
                <Text class="text-center text-(length:--type-base) font-bold tabular-nums text-foreground">
                  {`${counting()!.secondsLeft}s`}
                </Text>
              </If>
            </Button>
            <If when={showFeetButton()}>{groupButton("feet", "bone")}</If>
          </View>
        </View>
      </View>
      <If when={activeCue()}>
        {(cue) => (
          <View
            testID="home-reset-pose-cue"
            accessibilityLiveRegion="polite"
            class="flex-row items-center gap-2 rounded-lg border border-ring/40 bg-secondary/60 px-3 py-1.5"
          >
            <Icon name="info" size={14} tone="primary" class="shrink-0" />
            <Text style={{ numberOfLines: 1 }} class="min-w-0 flex-1 truncate text-(length:--type-xs) font-medium text-foreground">
              {props.store.t(cue().key)}
            </Text>
            <Text class="shrink-0 text-(length:--type-xs) font-bold tabular-nums text-primary">
              {`${cue().secondsLeft}s`}
            </Text>
          </View>
        )}
      </If>
      <If when={fingers() || toes()}>
        <View class="flex-row flex-wrap gap-2">
          <If when={fingers()}>{groupButton("fingers", "body-fingers-left")}</If>
          <If when={toes()}>{groupButton("toes", "body-toe-left")}</If>
          <If when={fingers()}>
            <GloveCalibration store={props.store} audio={props.audio} delayMs={props.resetDelaysMs?.().mounting}
              disabled={pending() !== null || counting() !== null} />
          </If>
        </View>
      </If>
      <If when={error()}>{(message) => <Text class="text-(length:--type-sm) text-destructive">{message()}</Text>}</If>

      <Dialog
        class={choosingStep() ? "w-[92%] max-w-lg max-h-[90%]" : "w-[92%] max-w-4xl"}
        animation="fade"
        open={picker() !== null}
        closeOnEscape={!selection.busy()}
        closeOnBackdropPress={!selection.busy()}
        onOpenChange={({ open }) => {
          if (!open) {
            picker.set(null);
            showMethods();
          }
        }}
        accessibilityLabel={props.store.t(choosingStep() ? "settings-general-step_mounting_algorithm" : "onboarding-choose_mounting")}
      >
        <If when={!choosingStep()} else={
          <StepAlgorithmSelector t={props.store.t} busy={selection.busy()} error={selection.error()}
            onChoose={(algorithm) => { void chooseMethod("step", algorithm); }} onBack={showMethods} />
        }>
          <View class="gap-3 p-1 sm:gap-4 sm:p-2">
            <View class="gap-1">
              <Text role="header" class="text-(length:--type-lg) sm:text-(length:--type-xl) font-bold text-foreground">
                {props.store.t("onboarding-choose_mounting")}
              </Text>
              <Text class="text-(length:--type-xs) sm:text-(length:--type-sm) text-muted-foreground">
                {props.store.t("onboarding-choose_mounting-description")}
              </Text>
            </View>
            <Scroll class={compactLayout() ? "max-h-96" : undefined} contentClass={compactLayout() ? "gap-3 pb-1" : undefined}>
              <View class={compactLayout() ? "flex-col gap-3" : "flex-row gap-4"}>
                <Each of={MOUNTING_METHOD_CARDS} key={(card) => card.id}>
                  {(card) => {
                    const selected = () => activeMethod() === card().id || (activeMethod() === "unknown" && !!card().recommended);
                    return (
                      <View
                        class={`${compactLayout() ? "w-full shrink-0 gap-3 p-3.5" : "min-w-0 flex-1 justify-between gap-4 p-4"} rounded-xl border-2 bg-card ${selected() ? "border-ring" : "border-border"}`}
                      >
                        <View class="gap-2">
                          <If when={card().recommended}>
                            <Badge class="self-start" status="info" label={props.store.t("mounting_method-recommended")} />
                          </If>
                          <Icon name={card().icon} size={compactLayout() ? 22 : 28} tone="foreground" />
                          <Text role="header" class="text-(length:--type-base) sm:text-(length:--type-lg) font-bold text-foreground">
                            {props.store.t(`mounting_method-${card().id}`)}
                          </Text>
                          <Text class="text-(length:--type-xs) sm:text-(length:--type-sm) text-muted-foreground">
                            {props.store.t(`mounting_method-${card().id}-description`)}
                          </Text>
                          <If when={card().id === "step"}>
                            <View class="flex-row items-center gap-2">
                              <Icon name="headset" size={18} tone="foreground" />
                              <Text class="min-w-0 flex-1 text-(length:--type-sm) font-medium text-foreground">
                                {props.store.t("calibration-mounting-blocker-positional_head")}
                              </Text>
                            </View>
                          </If>
                        </View>
                        <Button
                          testID={`mounting-modal-select-${card().id}`}
                          size="sm"
                          variant="secondary"
                          class="self-start px-4"
                          label={props.store.t("mounting_method-select")}
                          accessibilityLabel={props.store.t(`mounting_method-${card().id}`)}
                          disabled={selection.busy()}
                          onPress={() => { void chooseMethod(card().id); }}
                        />
                      </View>
                    );
                  }}
                </Each>
              </View>
            </Scroll>
            <CalibrationError message={selection.error()} />
          </View>
        </If>
      </Dialog>
    </View>
  );
}

export function HomePage(props: HomePageProps) {
  const layout = linkedSignal<TrackerLayout>(() => readProp(props.defaultLayout) ?? "table");
  const localSort = signal<SortState>(null);
  const activeSort = () => (props.sort !== undefined ? (readProp(props.sort) ?? null) : localSort());
  const setSort = (next: SortState) => {
    if (props.onSortChange) {
      props.onSortChange(next);
    } else {
      localSort.set(next);
    }
  };
  const sortItems = computed(() => [
    { value: "default", title: props.store.t("home-sort-default") },
    { value: "bodyPart", title: props.store.t("home-sort-body_part") },
    { value: "name", title: props.store.t("tracker-table-column-name") },
    { value: "type", title: props.store.t("tracker-table-column-type") },
    { value: "battery", title: props.store.t("tracker-table-column-battery") },
    { value: "ping", title: props.store.t("tracker-table-column-ping") },
    { value: "tps", title: props.store.t("tracker-table-column-tps") },
    { value: "temperature", title: props.store.t("tracker-table-column-temperature") },
  ]);
  const velocityTracker = createTrackerVelocityTracker(props.store, props.motionActive);
  const nextLayoutLabel = () => props.store.t(layout() === "table" ? "settings-home-list-layout-grid" : "settings-home-list-layout-table");
  const assignedOnly = () => readProp(props.trackerDisplay) === "assigned";
  const placements = computed((previous: readonly TrackerPlacement[] | undefined): readonly TrackerPlacement[] => {
    const filter = assignedOnly();
    let next: TrackerPlacement[] | undefined;
    let index = 0;
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (!tracker || (filter && tracker.assignedBone == null)) continue;
      const dongleId = tracker.dongleId ?? props.trackerDetails?.(key)?.dongleId;
      const old = previous?.[index];
      if (old?.key === key && old.dongleId === dongleId) {
        next?.push(old);
      } else {
        next ??= previous?.slice(0, index) ?? [];
        next.push({ key, dongleId, transport: transportOf(tracker) });
      }
      index++;
    }
    // A new sample should update its row without rebuilding the group list.
    return next ?? (previous?.length === index ? previous : previous?.slice(0, index) ?? []);
  });
  const dongleGroups = computed<readonly TrackerGroup[]>(() => {
    const customNames = readProp(props.dongleNames);
    const dongles = new Map<string, TrackerGroup & { trackerKeys: TrackerKeyId[] }>();
    const customLabel = (id: string) => {
      const custom = customNames?.[id]?.trim();
      return custom || props.store.t("home-connection_group-dongle", { id });
    };
    for (const dongle of props.store.dongles()) {
      dongles.set(dongle.id, {
        id: `dongle:${dongle.id}`,
        dongleId: dongle.id,
        label: customLabel(dongle.id),
        icon: "usb",
        connected: dongle.connected,
        trackerKeys: [],
      });
    }
    for (const { key, dongleId } of placements()) {
      if (dongleId === undefined) continue;
      let group = dongles.get(dongleId);
      if (!group) {
        group = {
          id: `dongle:${dongleId}`,
          dongleId,
          label: customLabel(dongleId),
          icon: "usb",
          trackerKeys: [],
        };
        dongles.set(dongleId, group);
      }
      group.trackerKeys.push(key);
    }
    return Array.from(dongles.values());
  });
  const bodyPartReceivers = computed<readonly TrackerGroup[]>(() => {
    if (activeSort()?.key !== "bodyPart") return [];
    return dongleGroups().filter((group) => !assignedOnly() || group.trackerKeys.length > 0 || group.connected === true);
  });
  const groups = computed(() => {
    const currentSort = activeSort();
    if (currentSort?.key === "bodyPart") {
      const trackerKeys = placements().map((p) => p.key);
      if (trackerKeys.length === 0) return [];
      return [{
        id: "body-order",
        label: props.store.t("home-sort-body_part"),
        icon: "body" as const,
        trackerKeys,
      }];
    }
    const byTransport: Record<Transport, TrackerKeyId[]> = {
      hid: [],
      wifi: [],
      external: [],
      driver: [],
      vrc: [],
      vmc: [],
    };
    for (const { key, dongleId, transport } of placements()) {
      if (dongleId === undefined) byTransport[transport].push(key);
    }
    const result: TrackerGroup[] = [];
    for (const group of dongleGroups()) {
      if (!assignedOnly() || group.trackerKeys.length > 0) result.push(group);
    }
    for (const transport of transports) {
      const trackerKeys = byTransport[transport];
      if (trackerKeys.length === 0) continue;
      const info = transportInfo[transport];
      result.push({ id: transport, label: props.store.t(info.label), icon: info.icon, trackerKeys });
    }
    return result;
  });
  const assigned = computed(() => {
    let total = 0;
    for (const key of props.store.trackerKeys()) if (props.store.tracker(key)?.assignedBone != null) total++;
    return total;
  });
  const filteredEmpty = () => assignedOnly() && props.store.trackerKeys().length > 0;

  const settingsOpen = signal(false);
  const compactShell = () => props.router.breakpoints().compactShell;

  return (
    <View testID="home-page" class="min-h-0 flex-1">
      <View class={compactShell() ? "shrink-0 gap-2 px-3 pt-2.5 pb-1.5" : "shrink-0 gap-2 px-4 pt-4 pb-2"}>
        <ResetStrip
          store={props.store}
          router={props.router}
          resetMountingFeet={props.resetMountingFeet}
          mountingMethod={props.mountingMethod}
          onSelectMountingMethod={props.onSelectMountingMethod}
          mountingTriggerPending={props.mountingTriggerPending}
          onConsumeMountingTrigger={props.onConsumeMountingTrigger}
          audio={props.audio}
          resetDelaysMs={props.resetDelaysMs}
        />
        <If when={props.store.continuousCalibrationBypassed?.()}>
          <Button
            testID="home-continuous-calibration-bypassed-banner"
            variant="ghost"
            size="sm"
            class="w-full justify-between rounded-lg border border-warning/40 bg-warning/10 px-3 py-1.5 hover:bg-warning/15"
            onPress={() => props.router.navigate("/settings/continuous-calibration")}
          >
            <View class="min-w-0 flex-1 flex-row items-center gap-2">
              <Icon name="alert-triangle" size={14} tone="warning" />
              <Text style={{ numberOfLines: 1 }} class="min-w-0 flex-1 truncate text-(length:--type-xs) font-medium text-foreground">
                {props.store.t("home-continuous_calibration_bypassed_banner")}
              </Text>
            </View>
            <Icon name="chevron-right" size={14} tone="muted-foreground" />
          </Button>
        </If>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text role="header" style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-xs) sm:text-(length:--type-sm) font-medium text-muted-foreground">
            {props.store.t("toolbar-assigned_trackers", { count: assigned() })}
          </Text>
          <View class="hidden h-px min-w-4 flex-1 bg-border sm:flex" />
          <View class="shrink-0 flex-row items-center gap-1">
            <Select
              testID="home-sort-select"
              size="sm"
              class={compactShell() ? "w-40" : "w-44"}
              items={sortItems()}
              value={activeSort()?.key ?? "default"}
              accessibilityLabel={props.store.t("home-sort-label")}
              onChange={({ value }) => {
                if (!value || value === "default") {
                  setSort(null);
                  return;
                }
                const prev = activeSort();
                setSort({
                  key: value as SortKey,
                  dir: prev?.key === value ? prev.dir : "asc",
                });
              }}
            />
            <If when={activeSort()}>
              {(current) => (
                <IconButton
                  testID="home-sort-direction"
                  size="sm"
                  icon={current().dir === "asc" ? "arrow-up" : "arrow-down"}
                  accessibilityLabel={props.store.t(current().dir === "asc" ? "home-sort-asc" : "home-sort-desc")}
                  tooltip={<Tooltip label={props.store.t(current().dir === "asc" ? "home-sort-asc" : "home-sort-desc")} />}
                  onPress={() => setSort({ key: current().key, dir: current().dir === "asc" ? "desc" : "asc" })}
                />
              )}
            </If>
            <IconButton
              testID="home-layout-toggle"
              size="sm" icon={layout() === "table" ? "layout-grid" : "table"}
              accessibilityLabel={nextLayoutLabel()}
              tooltip={<Tooltip label={nextLayoutLabel()} />}
              onPress={() => {
                if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
                const next: TrackerLayout = layout() === "table" ? "cards" : "table";
                layout.set(next);
                props.onLayoutChange?.(next);
              }}
            />
            <If when={props.homeSettingsSlot}>
              <IconButton
                testID="home-display-settings"
                size="sm" icon="sliders"
                hasPopup
                expanded={settingsOpen()}
                accessibilityLabel={props.store.t("home-display-settings")}
                tooltip={<Tooltip label={props.store.t("home-display-settings")} />}
                onPress={() => settingsOpen.set(true)}
              />
            </If>
            <If when={!compactShell() && props.onToggleSidebar}>
              <IconButton
                testID="home-sidebar-toggle"
                size="sm"
                icon={readProp(props.sidebarVisible) !== false ? "panel-right-close" : "panel-right-open"}
                selected={readProp(props.sidebarVisible) !== false}
                accessibilityLabel={props.store.t(readProp(props.sidebarVisible) !== false ? "sidebar-hide" : "sidebar-show")}
                tooltip={<Tooltip label={props.store.t(readProp(props.sidebarVisible) !== false ? "sidebar-hide" : "sidebar-show")} />}
                onPress={() => {
                  if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
                  props.onToggleSidebar?.();
                }}
              />
            </If>
          </View>
        </View>
      </View>
      <Scroll class="min-h-0 flex-1" contentClass={compactShell() ? "gap-2.5 px-3 pb-3" : "gap-3 px-4 pb-4"}>
        <If when={groups().length > 0}>
          <TrackerTable
            store={props.store} router={props.router} groups={groups()} layout={layout()}
            trackerDetails={props.trackerDetails} columns={readProp(props.columns)}
            columnWidths={readProp(props.columnWidths)}
            onColumnWidthsChange={props.onColumnWidthsChange}
            columnOrder={readProp(props.columnOrder)}
            onColumnOrderChange={props.onColumnOrderChange}
            sort={activeSort()}
            onSortChange={setSort}
            showBatteryVoltage={readProp(props.showBatteryVoltage)} showNumericSignal={readProp(props.showNumericSignal)}
            showMountingAngle={readProp(props.showMountingAngle)}
            showTrackerStatusDetails={readProp(props.showTrackerStatusDetails)}
            highContrast={readProp(props.highContrast)}
            preciseRotation={readProp(props.preciseRotation)}
            rawSlimeRotation={readProp(props.rawSlimeRotation)}
            velocityFor={velocityTracker.velocity} warningFor={props.trackerWarningFor}
            active={props.motionActive}
          />
        </If>
        <If when={bodyPartReceivers().length > 0}>
          <ReceiverSummarySection
            store={props.store}
            router={props.router}
            receivers={bodyPartReceivers()}
            trackerDetails={props.trackerDetails}
            active={props.motionActive}
          />
        </If>
        <If when={readProp(props.pendingWifiDevices)?.length}>
          <PendingWifiCard store={props.store} devices={readProp(props.pendingWifiDevices)!} onWifiDeviceDecision={props.onWifiDeviceDecision} />
        </If>
        <If when={groups().length === 0 && bodyPartReceivers().length === 0 && !readProp(props.pendingWifiDevices)?.length}>
          <View class="items-center gap-3 px-4 py-8">
            <Icon name="tracker" size={48} tone="muted-foreground" />
            <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">
              {props.store.t(filteredEmpty() ? "home-no_assigned_trackers-title" : "home-no_trackers-title")}
            </Text>
            <Text class="text-center text-muted-foreground">
              {props.store.t(filteredEmpty() ? "home-no_assigned_trackers-description" : "home-no_trackers-description")}
            </Text>
            <Button
              variant="primary" role="link" icon={filteredEmpty() ? "tracker" : "wifi"}
              label={props.store.t(filteredEmpty() ? "navbar-trackers_assign" : "home-no_trackers-connect")}
              onPress={() => props.router.navigate(filteredEmpty() ? "/onboarding/trackers-assign" : "/onboarding/add-trackers")}
            />
          </View>
        </If>
      </Scroll>
      <If when={props.homeSettingsSlot}>
        {(renderSettings) => (
          <Dialog
            class="max-w-2xl"
            open={settingsOpen()}
            onOpenChange={({ open }) => settingsOpen.set(open)}
            accessibilityLabel={props.store.t("home-settings")}
          >
            <View class="gap-3">
              <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{props.store.t("home-settings")}</Text>
              <Scroll class="max-h-96">
                <View class="pe-2">{renderSettings()()}</View>
              </Scroll>
              <View class="flex-row justify-end">
                <Button testID="home-settings-close" variant="secondary" label={props.store.t("home-settings-close")} onPress={() => settingsOpen.set(false)} />
              </View>
            </View>
          </Dialog>
        )}
      </If>
    </View>
  );
}
