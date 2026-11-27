import { computed, Text, View } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { trackerRoute, type AppRouter, type Bone, type EngineStore, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import { Button, Icon } from "../../ui";

export interface TrackerDetails {
  readonly name?: string;
  readonly dongleId?: string;
}

export type TrackerDetailsLookup = (key: TrackerKeyId) => TrackerDetails | undefined;

export interface TrackerCardProps {
  store: EngineStore;
  router: AppRouter;
  trackerKey: TrackerKeyId;
  trackerDetails?: TrackerDetailsLookup;
}

export function trackerName(tracker: TrackerSummary, details?: TrackerDetails) {
  if (details?.name) return details.name;
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "Udp": return `${identity.hardwareId.deviceMacOrHost} · ${identity.hardwareId.sensorIndex}`;
    case "HidRadio": return identity.hardwareId.wirelessAddr.map((octet) => octet.toString(16).padStart(2, "0")).join(":").toUpperCase();
    case "HidRadioV3": return identity.hardwareId.hardwareId.map((octet) => octet.toString(16).padStart(2, "0")).join(":").toUpperCase();
    case "Driver": return identity.hardwareId.hardwareId;
  }
}

export function trackerBoneLabel(t: Translate, bone: Bone | null | undefined) {
  const name = bone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE";
  return t(`body_part-${name}`);
}

/** The card subscribes to its generation-scoped tracker row, not the full overview. */
export function TrackerCard(props: TrackerCardProps) {
  const tracker = () => props.store.tracker(props.trackerKey);
  const name = computed(() => {
    const row = tracker();
    return row && trackerName(row, props.trackerDetails?.(props.trackerKey));
  });

  return (
    <If when={tracker()}>
      {(row) => (
        <Button
          testID={`tracker-card-${props.trackerKey}`}
          role="link"
          variant="secondary"
          class="min-h-24 flex-1 flex-col items-stretch gap-2"
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class="flex-row items-center gap-2">
            <Icon name="tracker" />
            <View class="min-w-0 flex-1 gap-1">
              <Text class="truncate font-semibold">{name()}</Text>
              <Text class="truncate text-muted-foreground">{trackerBoneLabel(props.store.t, row().assignedBone)}</Text>
            </View>
            <Icon name="chevron-right" tone="muted-foreground" />
          </View>
          <View class="flex-row flex-wrap items-center gap-2">
            <TrackerStatusBadge tracker={row()} t={props.store.t} />
            <If when={row().tempC != null}>
              <Text class="tabular-nums text-muted-foreground">{row().tempC?.toFixed(1)} °C</Text>
            </If>
          </View>
        </Button>
      )}
    </If>
  );
}
