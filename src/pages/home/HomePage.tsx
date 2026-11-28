import { computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View } from "nsh";
import type { AppRouter, Bone, EngineStore, TrackerKeyId, TrackerSummary } from "../../store";
import { Button, Card, CardTitle, Icon, IconButton, Tooltip, type IconName } from "../../ui";
import type { TrackerDetailsLookup } from "./TrackerCard";
import { TrackerTable, type HomeTableColumns, type TrackerGroup, type TrackerLayout } from "./TrackerTable";
import { createTrackerVelocityTracker } from "./trackerVelocity";

const transports = ["hid", "wifi", "driver", "vrc", "vmc"] as const;
type Transport = typeof transports[number];
const transportInfo = {
  hid: { label: "home-connection_group-hid", icon: "usb" },
  wifi: { label: "home-connection_group-wifi", icon: "wifi" },
  driver: { label: "home-connection_group-driver", icon: "tracker" },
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

export interface HomePageProps {
  store: EngineStore;
  router: AppRouter;
  /** Default card/table layout from Settings (`settings.values?.()?.homeLayout`). */
  defaultLayout?: TrackerLayout;
  /** Persists card/table layout toggles back to UI preferences. */
  onLayoutChange?: (layout: TrackerLayout) => void;
  /** Whether to include trackers that have not been assigned to a bone. */
  trackerDisplay?: "assigned" | "all";
  /** Visible columns in the Home trackers table. */
  columns?: Partial<HomeTableColumns>;
  /** Whether to display battery voltage alongside battery percentage. */
  showBatteryVoltage?: boolean;
  /** Whether to display numeric RSSI/ping alongside packet loss. */
  showNumericSignal?: boolean;
  /** Whether body mounting calibration also includes feet (hides separate Feet button when true). */
  resetMountingFeet?: boolean;
  /** Custom dongle names keyed by dongle ID. */
  dongleNames?: Readonly<Record<string, string | null | undefined>>;
  /** Reactive inventory of Wi-Fi devices waiting for an explicit decision. */
  pendingWifiDevices?: readonly PendingWifiDevice[];
  onWifiDeviceDecision?: (event: WifiDeviceDecision) => Promise<unknown> | void;
  /** Custom names and receiver associations from the device inventory. */
  trackerDetails?: TrackerDetailsLookup;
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

const resetActions = [
  { id: "full", kind: "Full", label: "reset-full", icon: "reset" },
  { id: "yaw", kind: "Yaw", label: "reset-yaw", icon: "reset" },
] as const;
const FEET_BONES: readonly Bone[] = ["LeftFoot", "RightFoot"];
type HomeReset = typeof resetActions[number]["kind"] | "MountingPose" | "MountingFeet";

function ResetStrip(props: Pick<HomePageProps, "store" | "router" | "resetMountingFeet">) {
  const pending = signal<HomeReset | null>(null);
  const error = signal<string | null>(null);
  const drift = () => props.store.t("toolbar-drift_reset");
  const hasFeetTrackers = computed(() => {
    for (const key of props.store.trackerKeys()) {
      const bone = props.store.tracker(key)?.assignedBone;
      if (bone === "LeftFoot" || bone === "RightFoot") return true;
    }
    return false;
  });
  const showFeetButton = () => !props.resetMountingFeet && hasFeetTrackers();

  async function reset(kind: HomeReset) {
    if (pending() !== null) return;
    pending.set(kind);
    error.set(null);
    try {
      if (kind === "MountingFeet") {
        await props.store.requestReset({ kind: "MountingPose", parts: FEET_BONES });
      } else {
        await props.store.requestReset({ kind });
      }
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      pending.set(null);
    }
  }

  return (
    <View testID="home-reset-strip" class="gap-2">
      <View class="flex-row items-end gap-2">
        <View class="min-w-0 gap-1" style={{ flexGrow: 2, flexBasis: 0 }}>
          <View class="min-h-7 justify-center">
            <Text role="header" class="text-sm font-semibold text-foreground">{drift()}</Text>
          </View>
          <View class="flex-row gap-2">
            <Each of={resetActions} key={(action) => action.id}>
              {(action) => (
                <Button
                  testID={`reset-${action().id}`}
                  variant="secondary" size="sm" class="min-h-14 min-w-0 flex-1 rounded-lg"
                  accessibilityLabel={props.store.t(action().label)}
                  icon={action().icon} busy={pending() === action().kind} disabled={pending() != null}
                  onPress={() => { void reset(action().kind); }}
                >
                  <Text class="text-center text-sm font-semibold">{props.store.t(action().label)}</Text>
                </Button>
              )}
            </Each>
          </View>
        </View>
        <View class="min-w-0 gap-1" style={{ flexGrow: showFeetButton() ? 1.5 : 1, flexBasis: 0 }}>
          <View class="min-h-7 flex-row items-center gap-1">
            <Text role="header" class="min-w-0 flex-1 text-sm font-semibold text-foreground">{props.store.t("navbar-mounting")}</Text>
            <IconButton
              size="sm" class="shrink-0" icon="settings" accessibilityLabel={props.store.t("toolbar-mounting_calibration-pick_method")}
              tooltip={<Tooltip label={props.store.t("toolbar-mounting_calibration-pick_method")} />}
              onPress={() => props.router.navigate("/onboarding/mounting/choose")}
            />
          </View>
          <View class="flex-row gap-2">
            <Button
              testID="reset-mounting"
              variant="secondary" size="sm" class="min-h-14 min-w-0 flex-1 rounded-lg"
              accessibilityLabel={props.store.t("reset-mounting")}
              icon="tracker" busy={pending() === "MountingPose"} disabled={pending() != null}
              onPress={() => { void reset("MountingPose"); }}
            >
              <Text class="text-center text-sm font-semibold">{props.store.t("toolbar-mounting_calibration-default")}</Text>
            </Button>
            <If when={showFeetButton()}>
              <Button
                testID="reset-mounting-feet"
                variant="secondary" size="sm" class="min-h-14 min-w-0 flex-1 rounded-lg"
                accessibilityLabel={props.store.t("toolbar-mounting_calibration-feet")}
                icon="bone" busy={pending() === "MountingFeet"} disabled={pending() != null}
                onPress={() => { void reset("MountingFeet"); }}
              >
                <Text class="text-center text-sm font-semibold">{props.store.t("toolbar-mounting_calibration-feet")}</Text>
              </Button>
            </If>
          </View>
        </View>
      </View>
      <If when={error()}>{(message) => <Text class="text-sm text-destructive">{message()}</Text>}</If>
    </View>
  );
}

export function HomePage(props: HomePageProps) {
  const layoutOverride = signal<TrackerLayout | null>(null);
  const velocityTracker = createTrackerVelocityTracker(props.store);
  const layout = () => layoutOverride() ?? props.defaultLayout ?? "table";
  const nextLayoutLabel = () => props.store.t(layout() === "table" ? "settings-home-list-layout-grid" : "settings-home-list-layout-table");
  const assignedOnly = () => props.trackerDisplay === "assigned";
  const placements = computed<readonly { key: TrackerKeyId; dongleId?: string; transport: Transport }[]>((previous) => {
    const filter = assignedOnly();
    let next: NonNullable<typeof previous>[number][] | undefined;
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
  const groups = computed(() => {
    const dongles = new Map<string, TrackerGroup & { trackerKeys: TrackerKeyId[] }>();
    const customLabel = (id: string) => {
      const custom = props.dongleNames?.[id]?.trim();
      return custom || props.store.t("home-connection_group-dongle", { id });
    };
    for (const dongle of props.store.dongles()) {
      dongles.set(dongle.id, { id: `dongle:${dongle.id}`, dongleId: dongle.id,
        label: customLabel(dongle.id),
        icon: "usb", connected: dongle.connected, trackerKeys: [] });
    }
    const byTransport: Record<Transport, TrackerKeyId[]> = { hid: [], wifi: [], driver: [], vrc: [], vmc: [] };
    for (const { key, dongleId, transport } of placements()) {
      if (dongleId !== undefined) {
        let group = dongles.get(dongleId);
        if (!group) {
          group = { id: `dongle:${dongleId}`, dongleId,
            label: customLabel(dongleId), icon: "usb", trackerKeys: [] };
          dongles.set(dongleId, group);
        }
        group.trackerKeys.push(key);
      } else {
        byTransport[transport].push(key);
      }
    }
    const result: TrackerGroup[] = [];
    for (const group of dongles.values()) {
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

  return (
    <View testID="home-page" class="min-h-0 flex-1">
      <View class="shrink-0 gap-2 px-3 pt-3 pb-1">
        <ResetStrip store={props.store} router={props.router} resetMountingFeet={props.resetMountingFeet} />
        <View class="flex-row items-center gap-2">
          <Text role="header" class="text-sm font-medium text-muted-foreground">{props.store.t("toolbar-assigned_trackers", { count: assigned() })}</Text>
          <View class="h-px flex-1 bg-border" />
          <IconButton
            testID="home-layout-toggle"
            size="sm" icon={layout() === "table" ? "layout-grid" : "table"}
            accessibilityLabel={nextLayoutLabel()} tooltip={<Tooltip label={nextLayoutLabel()} />}
            onPress={() => {
              if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
              const next: TrackerLayout = layout() === "table" ? "cards" : "table";
              layoutOverride.set(next);
              props.onLayoutChange?.(next);
            }}
          />
        </View>
      </View>
      <Scroll class="min-h-0 flex-1" contentClass="gap-3 px-3 pb-3">
        <If when={groups().length > 0}>
          <TrackerTable
            store={props.store} router={props.router} groups={groups()} layout={layout()}
            trackerDetails={props.trackerDetails} columns={props.columns}
            showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
            velocityFor={velocityTracker.velocity}
          />
        </If>
        <If when={(props.pendingWifiDevices?.length ?? 0) > 0}>
          <Card testID="pending-wifi" class="gap-2">
            <View class="flex-row items-center gap-2">
              <Icon name="wifi" tone="warning-text" />
              <CardTitle>{props.store.t("home-new_trackers-count", { count: props.pendingWifiDevices?.length ?? 0 })}</CardTitle>
            </View>
            <Each of={props.pendingWifiDevices ?? []} key={(device) => device.id}>
              {(device) => <PendingWifiRow store={props.store} device={device()} onWifiDeviceDecision={props.onWifiDeviceDecision} />}
            </Each>
          </Card>
        </If>
        <If when={groups().length === 0 && !props.pendingWifiDevices?.length}>
          <View class="items-center gap-3 px-4 py-8">
            <Icon name="tracker" size={48} tone="muted-foreground" />
            <Text role="header" class="text-lg font-semibold text-foreground">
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
    </View>
  );
}
