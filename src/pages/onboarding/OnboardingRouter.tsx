import { cleanup, computed, createMotion, effect, Image, keymap, LayoutAnimation, platform, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh";
import logo from "../../../assets/logo.svg";
import dangoMascotHero from "../../../assets/images/dango-mascot-hero.webp";
import dangoFamily from "../../../assets/images/dango-family.webp";
import regularTracker from "../../../assets/images/trackers/v1_2_slime.webp";
import butterflyTracker from "../../../assets/images/trackers/butterfly_slime.webp";
import foreheadTracker from "../../../assets/images/quiz/quiz_mocap-pos_forehead.webp";
import faceTracker from "../../../assets/images/quiz/quiz_mocap-pos_face.webp";
import { LocaleSelect } from "../../components/LocaleSelect";
import { confirmWizardSkip } from "../../lib/confirmWizardSkip";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import type {
  AppRouter, DeviceManagementController, EngineStore, OnboardingRoute, PairedTrackerNotice, ReceiverManagementSnapshot, Translate,
} from "../../store";
import { AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Icon, RadioGroup, type IconName } from "../../ui";
import { canStartPairing, formatActionError, protocolFamilyLabelKey, receiverDisplayName, sameTarget } from "../devices";
import { OnboardingStepper } from "./OnboardingStepper";
import { WifiProvisioningStep, type WifiProvisioner } from "./WifiProvisioningStep";

type SlimeSet = "slime-v1" | "butterfly" | "wifi-slime" | "dongle-slime";
type Usage = "vr-gaming" | "mocap";
type Runtime = "steamvr" | "standalone";
type HeadTracker = "none" | "forehead" | "face";
type Playspace = "sitting" | "standing";

export type OnboardingOutcome = { readonly kind: "skipped" } | {
  readonly kind: "completed";
  readonly slimeSet?: SlimeSet;
  readonly usage?: Usage;
  readonly runtime?: Runtime;
  readonly headTracker?: HeadTracker;
  readonly playspace?: Playspace;
};

export type OnboardingHandoffRoute = "/onboarding/trackers-assign" | "/onboarding/firmware-tool"
  | "/onboarding/mounting/choose" | "/onboarding/mounting/auto" | "/onboarding/mounting/step" | "/onboarding/mounting/manual"
  | "/onboarding/body-proportions/auto" | "/onboarding/body-proportions/manual" | "/onboarding/body-proportions/scaled"
  | "/onboarding/body-proportions/game-offsets";

export interface OnboardingHandoff {
  readonly route: OnboardingHandoffRoute;
  readonly alonePage: boolean;
  /** Continue once the delegated page's operation is complete. */
  readonly next: () => void;
  readonly back: () => void;
}

export interface OnboardingRouterProps {
  store: EngineStore;
  router: AppRouter;
  alonePage?: boolean;
  provisionWifi?: WifiProvisioner;
  deviceMgmt?: DeviceManagementController;
  renderHandoff: (handoff: OnboardingHandoff) => JSX.Element;
  renderVrmUpload?: () => JSX.Element;
  onLocaleChange: (locale: string) => void | Promise<void>;
  onComplete: (outcome: OnboardingOutcome) => void | Promise<void>;
}

const setup = {
  "/onboarding/home": [10, "onboarding-home"],
  "/onboarding/quiz/slime-set": [20, "onboarding-quiz-slimeset-title"],
  "/onboarding/add-trackers": [30, "onboarding-assign_trackers-no_trackers-connect"],
  "/onboarding/connect-trackers": [40, "onboarding-connect_tracker-title"],
  "/onboarding/dongle": [50, "onboarding-wifi_creds-dongle-title"],
  "/onboarding/firmware-tool": [40, "settings-sidebar-firmware-tool"],
  "/onboarding/trackers-assign": [50, "onboarding-assign_trackers-title"],
  "/onboarding/mounting/choose": [55, "onboarding-choose_mounting"],
  "/onboarding/mounting/auto": [60, "onboarding-automatic_mounting-title"],
  "/onboarding/mounting/step": [60, "onboarding-step_mounting-title"],
  "/onboarding/mounting/manual": [60, "onboarding-manual_mounting"],
  "/onboarding/body-proportions/scaled": [70, "onboarding-user_height-title"],
  "/onboarding/body-proportions/manual": [70, "onboarding-user_height-manual-proportions"],
  "/onboarding/body-proportions/auto": [70, "onboarding-automatic_proportions-title"],
  "/onboarding/body-proportions/game-offsets": [70, "game-offsets-title"],
  "/onboarding/quiz/usage": [80, "onboarding-quiz-usage-title"],
  "/onboarding/quiz/runtime": [90, "onboarding-quiz-runtime-title"],
  "/onboarding/quiz/mocap-pos": [90, "onboarding-quiz-mocap_preferences-title"],
  "/onboarding/done": [100, "onboarding-automatic_mounting-return-home"],
} as const satisfies Record<OnboardingRoute, readonly [number, string]>;

const defaultBack: Record<Exclude<OnboardingRoute, "/onboarding/home">, OnboardingRoute> = {
  "/onboarding/quiz/slime-set": "/onboarding/home",
  "/onboarding/add-trackers": "/onboarding/quiz/slime-set",
  "/onboarding/connect-trackers": "/onboarding/quiz/slime-set",
  "/onboarding/dongle": "/onboarding/quiz/slime-set",
  "/onboarding/firmware-tool": "/onboarding/add-trackers",
  "/onboarding/trackers-assign": "/onboarding/connect-trackers",
  "/onboarding/mounting/choose": "/onboarding/trackers-assign",
  "/onboarding/mounting/auto": "/onboarding/mounting/choose",
  "/onboarding/mounting/step": "/onboarding/mounting/choose",
  "/onboarding/mounting/manual": "/onboarding/mounting/choose",
  "/onboarding/body-proportions/scaled": "/onboarding/mounting/choose",
  "/onboarding/body-proportions/manual": "/onboarding/body-proportions/scaled",
  "/onboarding/body-proportions/auto": "/onboarding/body-proportions/scaled",
  "/onboarding/body-proportions/game-offsets": "/onboarding/body-proportions/manual",
  "/onboarding/quiz/usage": "/onboarding/body-proportions/scaled",
  "/onboarding/quiz/runtime": "/onboarding/quiz/usage",
  "/onboarding/quiz/mocap-pos": "/onboarding/quiz/usage",
  "/onboarding/done": "/onboarding/quiz/usage",
};

const setOptions = [
  { value: "slime-v1", label: "regular", image: regularTracker, icon: "tracker" },
  { value: "butterfly", label: "butterfly", image: butterflyTracker, icon: "tracker" },
  { value: "wifi-slime", label: "wifi", image: null, icon: "wifi" },
  { value: "dongle-slime", label: "dongle", image: null, icon: "radio" },
] as const satisfies readonly { value: SlimeSet; label: string; image: typeof regularTracker | null; icon: IconName }[];

const MASCOT_ASPECT = 883 / 614;
const FAMILY_ASPECT = 1269 / 332;

export interface WelcomeIllustrationLayout {
  readonly mode: "framed" | "stacked";
  readonly insetX: number;
  readonly mascotWidth: number;
  readonly mascotHeight: number;
  readonly familyWidth: number;
  readonly familyHeight: number;
  readonly heroBottomPad: number;
}

/** Computes balanced, non-overlapping dimensions for the Welcome page mascot and dango group. */
export function computeWelcomeIllustrationLayout(
  stageWidth: number,
  stageHeight: number,
): WelcomeIllustrationLayout {
  const w = Number.isFinite(stageWidth) && stageWidth > 0 ? stageWidth : 1280;
  const h = Number.isFinite(stageHeight) && stageHeight > 0 ? stageHeight : 700;
  if (w >= 800 && h >= 380) {
    const insetX = Math.round(Math.min(64, Math.max(24, w * 0.045)));
    const maxMascotWidthFromHeight = Math.floor(h * 0.42 * MASCOT_ASPECT);
    const mascotWidth = Math.round(Math.max(180, Math.min(340, w * 0.25, maxMascotWidthFromHeight)));
    const mascotHeight = Math.round(mascotWidth / MASCOT_ASPECT);
    const familyWidth = Math.round(Math.max(220, Math.min(440, w * 0.34)));
    const familyHeight = Math.round(familyWidth / FAMILY_ASPECT);
    return {
      mode: "framed",
      insetX,
      mascotWidth,
      mascotHeight,
      familyWidth,
      familyHeight,
      heroBottomPad: Math.max(36, familyHeight + 24),
    };
  }
  const available = Math.max(240, w - 32);
  const inner = Math.max(224, available - 16);
  const mascotWidth = Math.round(Math.max(96, Math.min(180, inner * 0.36)));
  const mascotHeight = Math.round(mascotWidth / MASCOT_ASPECT);
  const familyWidth = Math.round(Math.max(128, Math.min(340, inner - mascotWidth)));
  const familyHeight = Math.round(familyWidth / FAMILY_ASPECT);
  return {
    mode: "stacked",
    insetX: 0,
    mascotWidth,
    mascotHeight,
    familyWidth,
    familyHeight,
    heroBottomPad: 0,
  };
}

function WizardContent(props: { children?: JSX.Element; centered?: boolean }) {
  return (
    <Scroll class="flex-1 min-h-0" contentClass={props.centered ? "min-h-full justify-center" : undefined}>
      <View class={`w-full max-w-3xl self-center gap-4 p-4 sm:gap-5 sm:p-6 ${props.centered ? "items-center" : ""}`}>{props.children}</View>
    </Scroll>
  );
}

interface PairingRow {
  receiver: ReceiverManagementSnapshot;
  count: number;
  arrivals: readonly PairedTrackerNotice[];
}

function PairReceiver(props: {
  receiver: ReceiverManagementSnapshot;
  controller: DeviceManagementController;
  count: number;
  ready: boolean;
  t: Translate;
}) {
  const serial = props.receiver.serial;
  const controller = props.controller;
  const available = () => props.receiver.online && canStartPairing(props.receiver.capabilities);
  const active = computed(() => {
    const value = props.receiver.pairing;
    return typeof value === "object" && value.active.receiverSerial === serial ? value.active : null;
  });
  const pending = signal<"start" | "stop" | PairedTrackerNotice | null>(null);
  const error = signal<string | null>(null);
  type Session = { phase: "idle" | "completed" | "failed" | number };
  const session = computed<Session>((previous) => {
    const state = props.receiver.pairing;
    const phase = typeof state === "object" ? state.active.startedAtMs : state;
    return previous?.phase === phase ? previous : { phase };
  });
  const acknowledged = signal<{ session: Session; running: boolean } | null>(null);
  const running = () => {
    const ack = acknowledged();
    return ack?.session === session() ? ack.running : active() !== null;
  };
  let owned = false;
  let closed = false;
  let latest = session();
  effect(() => {
    const next = session();
    if (next === latest) return;
    if (typeof next.phase !== "number" || typeof latest.phase === "number") owned = false;
    latest = next;
  });

  async function pair(start: boolean) {
    if (pending() || !available() || start === running() || (start && active())) return;
    const before = session();
    pending.set(start ? "start" : "stop");
    error.set(null);
    try {
      await controller.executeAction({ receiver: {
        receiverSerial: serial, action: start ? { startPairing: { targetCount: null } } : "stopPairing",
      } });
      owned = start && (closed || session() === before || !!active());
      if (!closed && session() === before) acknowledged.set({ session: before, running: start });
    } catch (cause) {
      if (!closed) error.set(formatActionError(cause, props.t));
    } finally {
      pending.set(null);
      if (closed && start && owned) stopOnLeave();
    }
  }

  function stopOnLeave() {
    if (!owned || pending() === "stop") return;
    const rx = controller.receiverBySerial(serial);
    if (!rx?.online || !canStartPairing(rx.capabilities)) return;
    owned = false;
    void controller.executeAction({ receiver: { receiverSerial: serial, action: "stopPairing" } }).catch(() => undefined);
  }
  cleanup(() => { closed = true; stopOnLeave(); });

  function canIdentify(row: PairedTrackerNotice) {
    if (!available() || !props.receiver.capabilities.remoteTrackerCommands.identify || !running()) return false;
    const tracker = controller.trackerByPersistentId(row.persistentId);
    return !tracker || (tracker.online && tracker.capabilities.identify && tracker.target !== null
      && sameTarget(tracker.target, { wireless: { ...row, receiverSerial: serial } }));
  }
  async function identify(row: PairedTrackerNotice) {
    if (pending() || !canIdentify(row)) return;
    pending.set(row);
    error.set(null);
    try {
      await controller.executeAction({ tracker: { target: { wireless: { ...row, receiverSerial: serial } }, action: "identify" } });
    } catch (cause) {
      if (!closed) error.set(formatActionError(cause, props.t));
    } finally {
      pending.set(null);
    }
  }

  return (
    <Card class="w-full gap-3">
      <View class="flex-row flex-wrap items-center gap-2">
        <Icon name="usb" tone="primary" />
        <CardTitle class="min-w-32 flex-1">{receiverDisplayName(props.receiver)}</CardTitle>
        <Badge label={props.t(protocolFamilyLabelKey(props.receiver.capabilities.family))} />
      </View>
      <View class="flex-row items-center gap-2">
        <If when={props.count > 0}><Icon name="check" tone="success" /></If>
        <Text testID={`onboarding-dongle-count-${serial}`} accessibilityLiveRegion="polite" class="min-w-0 flex-1 font-medium tabular-nums text-foreground">
          {props.count ? props.t("onboarding-dongle-ready", { count: props.count }) : `${props.t("dongle-settings-paired_trackers")}: 0`}
        </Text>
      </View>
      <If when={available()} else={<CardDescription>{props.t("onboarding-dongle-manual")}</CardDescription>}>
        <If when={running()} else={(
          <Button testID={`onboarding-pair-start-${serial}`} class="self-start pointer-coarse:min-h-12"
            label={props.t("devices-pair-start")} icon="radio" variant={props.ready ? "secondary" : "primary"}
            busy={pending() === "start"} disabled={!!pending() || !!active()} onPress={() => void pair(true)} />
        )}>
          <CardDescription>{props.t("devices-pair-guide")}</CardDescription>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-foreground">{props.t("devices-pair-active", { count: active()?.newlyPaired.length ?? 0 })}</Text>
            <Button testID={`onboarding-pair-stop-${serial}`} class="pointer-coarse:min-h-12" label={props.t("devices-pair-stop")}
              busy={pending() === "stop"} disabled={!!pending()} onPress={() => void pair(false)} />
          </View>
          <Each of={active()?.newlyPaired ?? []} key={(row) => row.persistentId}>
            {(row) => (
              <View class="flex-row flex-wrap items-center gap-2 border-t border-border pt-2">
                <View class="min-w-36 flex-1 gap-1">
                  <Text class="font-medium text-foreground">{props.t("devices-pair-slot", { slot: row().slot })}</Text>
                  <CardDescription>{row().persistentId}</CardDescription>
                </View>
                <If when={canIdentify(row())}>
                  <Button testID={`onboarding-identify-${row().persistentId}`} class="pointer-coarse:min-h-12"
                    label={props.t("devices-identify")} accessibilityLabel={props.t("devices-pair-identify-slot", { slot: row().slot })}
                    busy={pending() === row()} disabled={!!pending()} onPress={() => void identify(row())} />
                </If>
              </View>
            )}
          </Each>
        </If>
      </If>
      <If when={error() || (!running() && !pending() && props.receiver.pairing === "failed")}>
        <Text accessibilityLiveRegion="assertive" class="text-destructive">{error() ?? props.t("devices-pair-failed")}</Text>
      </If>
    </Card>
  );
}

function DongleStep(props: {
  controller?: DeviceManagementController;
  rows: readonly PairingRow[];
  ready: boolean;
  t: Translate;
  alonePage?: boolean;
  busy: boolean;
  next: () => void;
}) {
  const refreshing = signal(false);
  const error = signal<string | null>(null);
  async function refresh() {
    if (!props.controller || refreshing()) return;
    refreshing.set(true);
    error.set(null);
    try {
      await props.controller.inspect();
    } catch (cause) {
      error.set(formatActionError(cause, props.t));
    } finally {
      refreshing.set(false);
    }
  }
  return (
    <WizardContent centered>
      <Text role="header" class="text-center text-(length:--type-xl) font-semibold text-foreground">{props.t("onboarding-wifi_creds-dongle-title")}</Text>
      <If when={!props.rows.length}>
        <Icon name="usb" size={44} tone="primary" />
        <Text class="text-center text-foreground">{props.t("onboarding-dongle-plug")}</Text>
        <If when={props.controller} else={<CardDescription>{props.t("onboarding-dongle-manual")}</CardDescription>}>
          <Button testID="onboarding-dongle-refresh" class="pointer-coarse:min-h-12" icon="refresh-cw"
            label={props.t("devices-refresh")} busy={refreshing()} onPress={() => void refresh()} />
          <If when={error()}>{(message) => <Text accessibilityLiveRegion="assertive" class="text-destructive">{message()}</Text>}</If>
        </If>
      </If>
      <Each of={props.rows} key={(row) => row.receiver.serial}>
        {(row) => <PairReceiver receiver={row().receiver} controller={props.controller!} count={row().count} ready={props.ready} t={props.t} />}
      </Each>
      <If when={props.alonePage || !props.ready}>
        <Button testID="onboarding-dongle-continue" class="pointer-coarse:min-h-12" variant={props.ready ? "primary" : "secondary"}
          label={props.t(props.ready ? "onboarding-continue" : "onboarding-dongle-skip")} busy={props.busy} onPress={props.next} />
      </If>
    </WizardContent>
  );
}

const WIZARD_TRANSITION_MS = 220;

function StepEntrance(props: { children?: JSX.Element; enabled: boolean }) {
  const reduced = reduceMotion();
  const entrance = createMotion(props.enabled ? {
    enter: reduced ? "fadeIn" : "fadeInRight",
    duration: reduced ? 100 : WIZARD_TRANSITION_MS,
    easing: "easeOut",
    ignoreReduceMotion: reduced,
  } : undefined);
  return <View class="flex-1 min-h-0" style={entrance.style}>{props.children}</View>;
}

/** Dispatches the router's current onboarding route and owns the transient questionnaire answers. */
export function OnboardingRouter(props: OnboardingRouterProps) {
  const t: Translate = (key, args) => props.store.t(key, args);
  const slimeSet = signal<SlimeSet>();
  const usage = signal<Usage>();
  const runtime = signal<Runtime>();
  const hasHeadTracker = signal(true);
  const headPlacement = signal<Exclude<HeadTracker, "none">>();
  const playspace = signal<Playspace>();
  const busy = signal(false);
  const localeMenuOpen = signal(false);
  const failure = signal<string | null>(null);
  const welcomeStage = signal(windowSize());
  const welcomeLayout = computed(() =>
    computeWelcomeIllustrationLayout(welcomeStage().width, welcomeStage().height),
  );
  const route = computed((): OnboardingRoute | null => {
    const current = props.router.route();
    if (current === "/onboarding") return "/onboarding/home";
    return Object.prototype.hasOwnProperty.call(setup, current) ? current as OnboardingRoute : null;
  });
  const mocapReady = () => !!playspace() && (!hasHeadTracker() || !!headPlacement());
  const animateProgress = () => {
    if (!props.alonePage && !reduceMotion()) {
      LayoutAnimation.configureNext({ duration: WIZARD_TRANSITION_MS, update: { type: "easeOut" } });
    }
  };
  const navigate = (next: OnboardingRoute | "/") => {
    failure.set(null);
    if (next !== "/") animateProgress();
    props.router.navigate(next);
  };
  const back = () => {
    const current = route();
    failure.set(null);
    if (props.router.canGoBack()) {
      animateProgress();
      if (props.router.goBack()) return;
    }
    if (props.alonePage && current === "/onboarding/connect-trackers") navigate("/onboarding/add-trackers");
    else if (props.alonePage || !current || current === "/onboarding/home") navigate("/");
    else navigate(defaultBack[current]);
  };
  const start = () => {
    slimeSet.set(undefined);
    usage.set(undefined);
    runtime.set(undefined);
    hasHeadTracker.set(true);
    headPlacement.set(undefined);
    playspace.set(undefined);
    navigate("/onboarding/quiz/slime-set");
  };
  const changeLocale = async (locale: string) => {
    if (locale === props.store.locale()) return;
    failure.set(null);
    try {
      await props.onLocaleChange(locale);
    } catch (cause) {
      failure.set(cause instanceof Error ? cause.message : t("onboarding-save_error"));
    }
  };
  const complete = async (outcome: OnboardingOutcome) => {
    const current = route();
    try {
      await props.onComplete(outcome);
      if (route() === current) props.router.navigate("/", { replace: true });
    } catch {
      failure.set(t("onboarding-save_error"));
    }
  };
  const finish = async () => {
    if (busy()) return;
    busy.set(true);
    failure.set(null);
    try {
      const selectedUsage = usage();
      await complete({ kind: "completed", slimeSet: slimeSet(), usage: selectedUsage,
        runtime: selectedUsage === "vr-gaming" ? runtime() : undefined,
        playspace: selectedUsage === "mocap" ? playspace() : undefined,
        headTracker: selectedUsage === "mocap" ? (hasHeadTracker() ? headPlacement() : "none") : undefined,
      });
    } finally {
      busy.set(false);
    }
  };
  const skip = async () => {
    if (busy()) return;
    busy.set(true);
    failure.set(null);
    try {
      if (await confirmWizardSkip(props.store)) await complete({ kind: "skipped" });
    } catch {
      failure.set(t("onboarding-confirm_error"));
    } finally {
      busy.set(false);
    }
  };
  effect(() => {
    if (props.alonePage || busy() || (route() === "/onboarding/home" && localeMenuOpen())) return;
    cleanup(keymap.bind("escape", () => { void skip(); }, { overFocused: true }));
  });
  const moreSets = async () => {
    if (busy()) return;
    if (props.alonePage) { navigate("/"); return; }
    busy.set(true);
    try {
      const choice = await AlertDialog.show({
        title: t("onboarding-quiz-more_sets_modal-title"),
        description: t("onboarding-quiz-more_sets_modal-desc"),
        actions: [
          { id: "more", label: t("onboarding-quiz-more_sets_modal-cancel"), role: "cancel" },
          { id: "continue", label: t("onboarding-quiz-more_sets_modal-confirm") },
        ],
        closeOnEscape: true,
      });
      if (choice.action === "continue") navigate("/onboarding/trackers-assign");
      if (choice.action === "more") navigate("/onboarding/quiz/slime-set");
    } catch {
      failure.set(t("onboarding-confirm_error"));
    } finally {
      busy.set(false);
    }
  };

  const pairingRows = computed<PairingRow[]>((previous) => {
    if (route() !== "/onboarding/dongle") return [];
    const snapshot = props.deviceMgmt?.snapshot();
    if (!snapshot) return [];
    const rows: PairingRow[] = [];
    for (const receiver of snapshot.receivers) {
      if (!receiver.online) continue;
      const serial = receiver.serial;
      const ids = new Set<string>();
      for (const tracker of snapshot.trackers) {
        const link = tracker.capabilities.link;
        if (link !== "external" && "wirelessViaReceiver" in link && link.wirelessViaReceiver.receiverSerial === serial) {
          ids.add(tracker.persistentId);
        }
      }
      const summary = props.store.dongles().find((row) => row.connected && row.id === serial);
      const registered = Math.max(ids.size, summary?.pairedCount ?? 0, receiver.channel.onlineTrackers);
      const session = receiver.pairing;
      // Stop can clear the session before its arrivals reach the tracker registry.
      const arrivals = typeof session === "object" && session.active.receiverSerial === serial
        ? session.active.newlyPaired
        : session === "idle" || session === "completed"
          ? previous?.find((row) => row.receiver.serial === serial)?.arrivals ?? [] : [];
      const linked = ids.size;
      for (const notice of arrivals) ids.add(notice.persistentId);
      rows.push({ receiver, count: Math.max(registered, ids.size), arrivals: ids.size > linked ? arrivals : [] });
    }
    return rows;
  });
  const dongleReady = computed(() => pairingRows().some((row) => row.count > 0));

  const connectedAssignments = computed(() => {
    let count = 0;
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (!tracker || tracker.status.kind === "Disconnected") continue;
      if (tracker.assignedBone) return true;
      count++;
    }
    return count === 0;
  });

  const handoff = (current: OnboardingHandoffRoute, next: OnboardingRoute) => props.renderHandoff({
    route: current, alonePage: !!props.alonePage, next: () => navigate(props.alonePage ? "/" : next), back,
  });

  const renderStep = (current: OnboardingRoute): JSX.Element => {
    switch (current) {
      case "/onboarding/home":
        return (
          <View
            testID="onboarding-home-stage"
            class="relative min-h-0 flex-1 overflow-hidden"
            onLayout={({ bounds }) => {
              if (bounds.size.width > 0 && bounds.size.height > 0) {
                welcomeStage.set({ width: bounds.size.width, height: bounds.size.height });
              }
            }}
          >
            <If when={welcomeLayout().mode === "framed"}>
              <Image
                testID="onboarding-home-mascot"
                src={dangoMascotHero}
                class="pointer-events-none absolute bottom-4 object-contain"
                style={{
                  left: welcomeLayout().insetX,
                  width: welcomeLayout().mascotWidth,
                  height: welcomeLayout().mascotHeight,
                }}
                accessible={false}
              />
              <Image
                testID="onboarding-home-family"
                src={dangoFamily}
                class="pointer-events-none absolute bottom-4 object-contain"
                style={{
                  right: welcomeLayout().insetX,
                  width: welcomeLayout().familyWidth,
                  height: welcomeLayout().familyHeight,
                }}
                accessible={false}
              />
            </If>
            <Scroll class="relative z-10 min-h-0 flex-1" contentClass="min-h-full justify-center">
              <View
                testID="onboarding-home-hero"
                class="w-full max-w-md self-center items-center gap-4 px-4 pt-6 sm:gap-5 sm:px-6"
                style={{ paddingBottom: welcomeLayout().mode === "framed" ? welcomeLayout().heroBottomPad : 24 }}
              >
                <Image src={logo} class="size-24 object-contain" accessible={false} />
                <Text role="header" class="text-center text-(length:--type-2xl) font-semibold text-foreground">{t("onboarding-home")}</Text>
                <View class="max-w-full items-center gap-1">
                  <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-general-interface-lang")}</Text>
                  <LocaleSelect
                    testID="onboarding-language"
                    store={props.store}
                    disabled={busy()}
                    onOpenChange={({ open }) => localeMenuOpen.set(open)}
                    onSelect={changeLocale}
                  />
                </View>
                <Button testID="onboarding-start" variant="primary" icon="arrow-right" label={t("onboarding-home-start")} onPress={start} />
                <If when={welcomeLayout().mode === "stacked"}>
                  <View class="flex-row items-end justify-center gap-4 pt-4">
                    <Image
                      testID="onboarding-home-mascot"
                      src={dangoMascotHero}
                      class="shrink-0 object-contain"
                      style={{
                        width: welcomeLayout().mascotWidth,
                        height: welcomeLayout().mascotHeight,
                      }}
                      accessible={false}
                    />
                    <Image
                      testID="onboarding-home-family"
                      src={dangoFamily}
                      class="shrink-0 object-contain"
                      style={{
                        width: welcomeLayout().familyWidth,
                        height: welcomeLayout().familyHeight,
                      }}
                      accessible={false}
                    />
                  </View>
                </If>
              </View>
            </Scroll>
          </View>
        );
      case "/onboarding/quiz/slime-set":
        return (
          <WizardContent>
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{t("onboarding-quiz-slimeset-title")}</Text>
            <Text class="text-muted-foreground">{t("onboarding-quiz-slimeset-description")}</Text>
            <Each of={[
              { label: "official-sets", options: setOptions.slice(0, 2) },
              { label: "thirdparty-sets", options: setOptions.slice(2) },
            ]} key={(group) => group.label}>
              {(group) => (
                <View class="gap-2">
                  <Text role="header" class="font-semibold text-foreground">{t(`onboarding-quiz-slimeset-${group().label}`)}</Text>
                  <View class="flex-row flex-wrap gap-3">
                    <Each of={group().options} key={(option) => option.value}>
                      {(option) => (
                        <Button
                          testID={`onboarding-slime-set-${option().value}`}
                          class="min-w-40 flex-1 flex-col gap-3 px-4 py-4"
                          size="lg"
                          variant={slimeSet() === option().value ? "primary" : "secondary"}
                          accessibilityLabel={t(`onboarding-quiz-slimeset-answer-${option().label}`)}
                          selected={slimeSet() === option().value}
                          onPress={() => {
                            const value = option().value;
                            slimeSet.set(value);
                            navigate(value === "butterfly" || value === "dongle-slime" ? "/onboarding/dongle" : "/onboarding/connect-trackers");
                          }}
                        >
                          <If when={option().image} else={(
                            <View class="h-24 items-center justify-center">
                              <Icon name={option().icon} size={40} />
                            </View>
                          )}>
                            {(src) => <Image src={src()} class="h-32 w-full object-contain" accessible={false} />}
                          </If>
                          <Text class="text-center font-medium">{t(`onboarding-quiz-slimeset-answer-${option().label}`)}</Text>
                        </Button>
                      )}
                    </Each>
                  </View>
                </View>
              )}
            </Each>
          </WizardContent>
        );
      case "/onboarding/dongle":
        return <DongleStep controller={props.deviceMgmt} rows={pairingRows()} ready={dongleReady()} t={t}
          alonePage={props.alonePage} busy={busy()} next={moreSets} />;
      case "/onboarding/add-trackers":
        return (
          <Scroll class="min-h-0 flex-1" contentClass="min-h-full justify-center p-4 sm:p-6">
            <View class={`w-full max-w-4xl self-center gap-5 ${props.router.breakpoints().settingsTwoColumn ? "flex-row items-stretch" : ""}`}>
              <Card class={`justify-between gap-5 p-6 ${props.router.breakpoints().settingsTwoColumn ? "flex-1" : ""}`}>
                <View class="gap-3">
                  <View class="flex-row items-center gap-3">
                    <View class="size-11 shrink-0 items-center justify-center rounded-full bg-primary">
                      <Icon name="wifi" size={22} tone="primary-foreground" />
                    </View>
                    <CardTitle class="min-w-0 flex-1 text-(length:--type-xl) font-bold">{t("onboarding-wifi_creds-v2")}</CardTitle>
                  </View>
                  <CardDescription class="text-(length:--type-sm)">{t("onboarding-wifi_creds-description-v2")}</CardDescription>
                </View>
                <Button
                  label={t("onboarding-wifi_creds-continue")}
                  variant="primary"
                  class="self-start px-5 pointer-coarse:min-h-12"
                  onPress={() => navigate("/onboarding/connect-trackers")}
                />
              </Card>
              <Card class={`justify-between gap-5 p-6 ${props.router.breakpoints().settingsTwoColumn ? "flex-1" : ""}`}>
                <View class="gap-3">
                  <View class="flex-row items-center gap-3">
                    <View class="size-11 shrink-0 items-center justify-center rounded-full bg-primary">
                      <Icon name="usb" size={22} tone="primary-foreground" />
                    </View>
                    <CardTitle class="min-w-0 flex-1 text-(length:--type-xl) font-bold">{t("onboarding-wifi_creds-dongle-title")}</CardTitle>
                  </View>
                  <CardDescription class="text-(length:--type-sm)">{t("onboarding-wifi_creds-dongle-description")}</CardDescription>
                </View>
                <Button
                  testID="onboarding-add-dongle"
                  label={t("onboarding-wifi_creds-dongle-continue")}
                  variant="primary"
                  class="self-start px-5 pointer-coarse:min-h-12"
                  onPress={() => navigate("/onboarding/dongle")}
                />
              </Card>
            </View>
          </Scroll>
        );
      case "/onboarding/connect-trackers":
        return <WifiProvisioningStep store={props.store} router={props.router} provisionWifi={props.provisionWifi} />;
      case "/onboarding/quiz/usage":
        return (
          <WizardContent>
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{t("onboarding-quiz-usage-title")}</Text>
            <Text class="text-muted-foreground">{t("onboarding-quiz-usage-description")}</Text>
            <View class="flex-row flex-wrap gap-3">
              <Button label={t("onboarding-quiz-usage-answer-VRC")} icon="tracker" size="lg" variant={usage() === "vr-gaming" ? "primary" : "secondary"} onPress={() => {
                usage.set("vr-gaming");
                if (platform.os === "android" || !getPlatformCapabilities().steamvr) {
                  runtime.set("standalone");
                  navigate("/onboarding/done");
                } else {
                  navigate("/onboarding/quiz/runtime");
                }
              }} />
              <Button label={t("onboarding-quiz-usage-answer-mocap_vtubing")} icon="activity" size="lg" variant={usage() === "mocap" ? "primary" : "secondary"} onPress={() => {
                usage.set("mocap");
                navigate("/onboarding/quiz/mocap-pos");
              }} />
            </View>
          </WizardContent>
        );
      case "/onboarding/quiz/runtime":
        return (
          <WizardContent>
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{t("onboarding-quiz-runtime-title")}</Text>
            <View class="flex-row flex-wrap gap-3">
              <Each of={(["steamvr", "standalone"] as const)}>
                {(choice) => (
                  <Button label={t(`onboarding-quiz-runtime-answer-${choice()}`)} variant={runtime() === choice() ? "primary" : "secondary"} size="lg" disabled={busy()} onPress={() => {
                    usage.set("vr-gaming");
                    runtime.set(choice());
                    void finish();
                  }} />
                )}
              </Each>
            </View>
          </WizardContent>
        );
      case "/onboarding/quiz/mocap-pos":
        return (
          <WizardContent>
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{t("onboarding-quiz-mocap_preferences-title")}</Text>
            <Text class="text-muted-foreground">{t("onboarding-quiz-mocap_preferences-desc")}</Text>
            <Text role="header" class="font-semibold text-foreground">{t("onboarding-quiz-mocap_preferences-head_tracker-title")}</Text>
            <RadioGroup
              value={hasHeadTracker() ? "yes" : "no"}
              options={[
                { value: "yes", label: t("onboarding-quiz-mocap_preferences-head_tracker-yes") },
                { value: "no", label: t("onboarding-quiz-mocap_preferences-head_tracker-no") },
              ]}
              onChange={(event) => hasHeadTracker.set(event.value === "yes")}
            />
            <If when={props.renderVrmUpload}>
              <Text role="header" class="font-semibold text-foreground">{t("onboarding-quiz-mocap_preferences-vrm_model-title")}</Text>
              <Text class="text-muted-foreground">{t("onboarding-quiz-mocap_preferences-vrm_model-desc")}</Text>
              {props.renderVrmUpload?.()}
            </If>
            <Text role="header" class="font-semibold text-foreground">{t("onboarding-quiz-mocap_preferences-playspace-title")}</Text>
            <Text class="text-muted-foreground">{t("onboarding-quiz-mocap_preferences-playspace-desc")}</Text>
            <RadioGroup
              value={playspace() ?? null}
              options={[
                { value: "sitting", label: t("onboarding-quiz-mocap_preferences-playspace-sitting") },
                { value: "standing", label: t("onboarding-quiz-mocap_preferences-playspace-standing") },
              ]}
              onChange={(event) => playspace.set(event.value === "standing" ? "standing" : "sitting")}
            />
            <If when={hasHeadTracker()}>
              <Text role="header" class="font-semibold text-foreground">{t("onboarding-quiz-mocap_preferences-head_tracker_location-title")}</Text>
              <View class="flex-row flex-wrap gap-3">
                <Each of={[
                  { value: "forehead", image: foreheadTracker }, { value: "face", image: faceTracker },
                ] as const} key={(choice) => choice.value}>
                  {(choice) => (
                    <Button
                      testID={`onboarding-head-placement-${choice().value}`}
                      variant={headPlacement() === choice().value ? "primary" : "secondary"}
                      class="min-w-40 flex-1 flex-col gap-3 px-4 py-4"
                      size="lg"
                      accessibilityLabel={t(`onboarding-quiz-mocap_preferences-head_tracker_location-${choice().value}`)}
                      selected={headPlacement() === choice().value}
                      onPress={() => headPlacement.set(choice().value)}>
                      <Image src={choice().image} class="h-44 w-full object-contain" accessible={false} />
                      <Text class="text-center font-medium">{t(`onboarding-quiz-mocap_preferences-head_tracker_location-${choice().value}`)}</Text>
                    </Button>
                  )}
                </Each>
              </View>
            </If>
          </WizardContent>
        );
      case "/onboarding/done":
        return (
          <WizardContent centered>
            <Icon name="check" size={44} tone="success" />
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{t("onboarding-automatic_mounting-return-home")}</Text>
          </WizardContent>
        );
      case "/onboarding/trackers-assign": return handoff(current, "/onboarding/mounting/choose");
      case "/onboarding/mounting/choose":
      case "/onboarding/mounting/auto":
      case "/onboarding/mounting/step":
      case "/onboarding/mounting/manual": return handoff(current, "/onboarding/body-proportions/scaled");
      case "/onboarding/body-proportions/auto":
      case "/onboarding/body-proportions/manual":
      case "/onboarding/body-proportions/scaled":
      case "/onboarding/body-proportions/game-offsets": return handoff(current, "/onboarding/quiz/usage");
      case "/onboarding/firmware-tool": return handoff(current, "/onboarding/add-trackers");
    }
  };

  const next = (current: OnboardingRoute) => {
    switch (current) {
      case "/onboarding/dongle": return dongleReady() ? moreSets : undefined;
      case "/onboarding/connect-trackers": return moreSets;
      case "/onboarding/quiz/mocap-pos": return () => {
        if (!mocapReady()) return;
        usage.set("mocap");
        void finish();
      };
      case "/onboarding/trackers-assign": return props.alonePage ? () => navigate("/") : () => navigate("/onboarding/mounting/choose");
      case "/onboarding/done": return props.alonePage ? () => navigate("/") : finish;
      default: return undefined;
    }
  };

  return (
    <If when={route()}>
      {(current) => (
        <OnboardingStepper
          t={t}
          progress={setup[current()][0]}
          title={t(setup[current()][1])}
          alonePage={props.alonePage}
          back={current() !== "/onboarding/home" || props.alonePage ? back : undefined}
          next={next(current())}
          nextLabel={current() === "/onboarding/connect-trackers" ? t("onboarding-connect_tracker-next")
            : current() === "/onboarding/done" || (props.alonePage && current() === "/onboarding/trackers-assign") ? t("onboarding-automatic_mounting-return-home") : undefined}
          nextDisabled={(current() === "/onboarding/quiz/mocap-pos" && !mocapReady())
            || (current() === "/onboarding/trackers-assign" && !props.alonePage && !connectedAssignments())}
          skip={skip}
          busy={busy()}
        >
          <If when={failure()}>{(error) => <Text accessibilityLiveRegion="assertive" class="px-4 py-2 text-destructive">{error()}</Text>}</If>
          <Each of={[current()]}>
            {(step) => <StepEntrance enabled={!props.alonePage}>{renderStep(step())}</StepEntrance>}
          </Each>
        </OnboardingStepper>
      )}
    </If>
  );
}
