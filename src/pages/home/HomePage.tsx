import { computed, Scroll, signal, Text, untracked, View } from "nsh";
import { dongleRoute, type AppRouter, type DongleSummary, type EngineStore, type TrackerKeyId, type TrackerSummary } from "../../store";
import { Badge, Button, Card, CardTitle, Collapsible, Icon, Tabs } from "../../ui";
import { TrackerCard, type TrackerDetailsLookup } from "./TrackerCard";
import { TrackerTable } from "./TrackerTable";

const transports = ["hid", "wifi", "driver", "vrc", "vmc"] as const;
type Transport = typeof transports[number];
type Layout = "cards" | "table";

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
  defaultLayout?: Layout;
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

interface RowsProps extends Pick<HomePageProps, "store" | "router" | "trackerDetails"> {
  layout: Layout;
  trackerKeys: readonly TrackerKeyId[];
}

function TrackerRows(props: RowsProps) {
  return (
    <If when={props.trackerKeys.length > 0}>
      <If when={props.layout === "cards"} else={(
        <TrackerTable store={props.store} router={props.router} trackerKeys={props.trackerKeys} trackerDetails={props.trackerDetails} />
      )}>
        <View class="flex-row flex-wrap gap-3">
          <Each of={props.trackerKeys}>
            {(key) => (
              <View class="min-w-0 flex-1 basis-56">
                <TrackerCard store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails} />
              </View>
            )}
          </Each>
        </View>
      </If>
    </If>
  );
}

function DongleHeader(props: Pick<HomePageProps, "store" | "router"> & { dongle: DongleSummary }) {
  return (
    <View class="flex-row flex-wrap items-center gap-2">
      <Button
        role="link" variant="ghost" icon="radio" size="sm"
        class="min-w-0 justify-start"
        accessibilityLabel={`${props.store.t("tracker-connection-dongle_settings")}: ${props.dongle.id}`}
        onPress={() => props.router.navigate(dongleRoute(props.dongle.id))}
      >
        <Text class="truncate">{props.dongle.id}</Text>
        <Icon name="chevron-right" tone="muted-foreground" />
      </Button>
      <Badge
        status={props.dongle.connected ? "ok" : "disconnected"}
        label={props.store.t(props.dongle.connected ? "dongle-status-connected" : "dongle-status-disconnected")}
      />
      <Text class="text-muted-foreground tabular-nums">
        {props.store.t("dongle-settings-paired_trackers")}: {props.dongle.pairedCount}
      </Text>
    </View>
  );
}

const noTrackers: readonly TrackerKeyId[] = [];

export function HomePage(props: HomePageProps) {
  const layout = signal<Layout>(props.defaultLayout ?? "cards");
  const collapsed = signal<Partial<Record<Transport, boolean>>>({});
  const layoutOptions = computed(() => [
    { value: "cards", label: props.store.t("settings-home-list-layout-grid") },
    { value: "table", label: props.store.t("settings-home-list-layout-table") },
  ] as const);
  const transportLabels = computed<Record<Transport, string>>(() => ({
    hid: "HID Dongles",
    wifi: props.store.t("home-connection_group-wifi"),
    driver: props.store.t("home-connection_group-driver"),
    vrc: props.store.t("home-connection_group-vrc"),
    vmc: props.store.t("home-connection_group-vmc"),
  }));
  const groups = computed(() => {
    const dongles = props.store.dongles();
    const byDongle = new Map(dongles.map((dongle): [string, TrackerKeyId[]] => [dongle.id, []]));
    const byTransport: Record<Transport, TrackerKeyId[]> = { hid: [], wifi: [], driver: [], vrc: [], vmc: [] };
    for (const key of props.store.trackerKeys()) {
      // Hardware identity is fixed for a registry generation. Telemetry doesn't change the groups.
      const tracker = untracked(() => props.store.tracker(key));
      if (!tracker) continue;
      const transport = transportOf(tracker);
      const receiver = transport === "hid" ? props.trackerDetails?.(key)?.dongleId : undefined;
      const keys = receiver === undefined ? undefined : byDongle.get(receiver);
      (keys ?? byTransport[transport]).push(key);
    }
    return { byDongle, byTransport };
  });
  const visibleTransports = computed(() => transports.filter((transport) => groups().byTransport[transport].length > 0
    || (transport === "hid" && groups().byDongle.size > 0)));
  const assigned = computed(() => {
    let total = 0;
    for (const key of props.store.trackerKeys()) if (props.store.tracker(key)?.assignedBone != null) total++;
    return total;
  });

  return (
    <Scroll testID="home-page" class="min-h-0 flex-1" contentClass="gap-3 p-4">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Text role="header" class="font-semibold text-foreground">{props.store.t("toolbar-assigned_trackers", { count: assigned() })}</Text>
        <Tabs<Layout> options={layoutOptions()} value={layout()} onChange={({ value }) => layout.set(value)} size="sm" />
      </View>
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
      <Each of={visibleTransports()}>
        {(transport) => (
          <Collapsible
            class="border-b border-border"
            label={transportLabels()[transport()]}
            open={!collapsed()[transport()]}
            onOpenChange={({ open }) => collapsed.update((current) => ({ ...current, [transport()]: !open }))}
          >
            <If when={transport() === "hid"}>
              <Each of={props.store.dongles()} key={(dongle) => dongle.id}>
                {(dongle) => (
                  <View class="gap-2">
                    <DongleHeader store={props.store} router={props.router} dongle={dongle()} />
                    <TrackerRows
                      store={props.store} router={props.router} trackerDetails={props.trackerDetails} layout={layout()}
                      trackerKeys={groups().byDongle.get(dongle().id) ?? noTrackers}
                    />
                  </View>
                )}
              </Each>
            </If>
            <TrackerRows
              store={props.store} router={props.router} trackerDetails={props.trackerDetails} layout={layout()}
              trackerKeys={groups().byTransport[transport()]}
            />
          </Collapsible>
        )}
      </Each>
      <If when={visibleTransports().length === 0 && !(props.pendingWifiDevices?.length)}>
        <View class="items-center gap-3 px-4 py-8">
          <Icon name="tracker" size={48} tone="muted-foreground" />
          <Text role="header" class="text-lg font-semibold text-foreground">{props.store.t("home-no_trackers-title")}</Text>
          <Text class="text-center text-muted-foreground">{props.store.t("home-no_trackers-description")}</Text>
          <Button
            variant="primary" role="link" icon="wifi"
            label={props.store.t("home-no_trackers-connect")}
            onPress={() => props.router.navigate("/onboarding/add-trackers")}
          />
        </View>
      </If>
    </Scroll>
  );
}
