import { Clipboard, computed, Image, LayoutAnimation, reduceMotion, Scroll, signal, Text, View } from "nsh";
import type { EngineStore, StayAlignedPreset, TrackerSummary } from "../../store";
import { Badge, Button, Card, CardDescription, CardHeader, CardTitle, Collapsible, RichLocalizedText, Switch, type Status } from "../../ui";
import { PoseRecorderDialog } from "./PoseRecorderDialog";
import { poseOrder, poses, type StayAlignedPoseState, type StayAlignedUiState, type StayAlignedUpdate } from "./poses";

export interface StayAlignedPageProps {
  store: EngineStore;
  stayAlignedState?: () => StayAlignedUiState | null;
  onUpdateStayAligned?: (update: StayAlignedUpdate) => Promise<void>;
  onCancelPoseRecording?: (pose: StayAlignedPreset) => Promise<void>;
}

const sources = {
  recorded: { key: "settings-stay_aligned-badge-recorded", status: "ok" },
  default: { key: "settings-stay_aligned-badge-default", status: "info" },
  unrecorded: { key: "settings-stay_aligned-badge-not_recorded", status: "warning" },
} as const satisfies Record<StayAlignedPoseState["source"], { key: string; status: Status }>;

function PosePresetCard(props: {
  store: EngineStore;
  pose: StayAlignedPreset;
  state: StayAlignedPoseState | null | undefined;
  saving: boolean;
  recording: boolean;
  editing: boolean;
  onRecord: () => void;
  onUpdate: (update: StayAlignedUpdate) => void;
}) {
  const preset = () => poses[props.pose];
  const badge = () => sources[props.state?.source ?? "unrecorded"];
  const label = () => props.store.t(preset().key);
  const recordLabel = () => props.store.t(props.state?.source === "recorded" ? "settings-stay_aligned-record_again" : "settings-stay_aligned-record");
  return (
    <Card testID={`stay-aligned-pose-${props.pose}`} class="gap-3">
      <View class="flex-row items-start gap-3">
        <Image src={preset().image} class="size-16 shrink-0 object-contain" accessible={false} />
        <View class="min-w-0 flex-1 gap-2">
          <View class="flex-row flex-wrap items-center gap-2">
            <CardTitle>{label()}</CardTitle>
            <Badge label={props.state === undefined ? props.store.t("settings-stay_aligned-unavailable") : props.store.t(badge().key)} status={props.state === undefined ? "info" : badge().status} />
          </View>
          <RichLocalizedText spans={props.store.tRich(`${preset().key}-description`)} class="text-sm text-muted-foreground" />
        </View>
      </View>
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          testID={`stay-aligned-record-${props.pose}`}
          size="sm"
          icon="record"
          label={`${recordLabel()}…`}
          accessibilityLabel={`${recordLabel()}: ${label()}`}
          disabled={props.saving || props.recording}
          onPress={props.onRecord}
        />
        <Switch
          size="sm"
          label={props.store.t("settings-stay_aligned-use_pose")}
          accessibilityLabel={`${props.store.t("settings-stay_aligned-use_pose")}: ${label()}`}
          checked={props.state?.enabled ?? false}
          disabled={!props.editing || props.saving || props.recording || !props.state || props.state.source === "unrecorded"}
          onChange={(event) => props.onUpdate({ kind: "poseEnabled", pose: props.pose, enabled: event.checked })}
        />
        <If when={props.state?.source === "recorded" && props.editing}>
          <Button
            size="sm"
            variant="ghost"
            icon="reset"
            label={props.store.t("settings-stay_aligned-reset_pose")}
            accessibilityLabel={`${props.store.t("settings-stay_aligned-reset_pose")}: ${label()}`}
            disabled={props.saving || props.recording}
            onPress={() => props.onUpdate({ kind: "resetPose", pose: props.pose })}
          />
        </If>
      </View>
    </Card>
  );
}

function trackerLabel(store: EngineStore, tracker: TrackerSummary) {
  return store.t(`body_part-${tracker.assignedBone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE"}`);
}

interface TrackerCorrection {
  tracker: TrackerSummary;
  yaw: number;
}

function DiagnosticsPanel(props: { store: EngineStore; state: StayAlignedUiState | null }) {
  const detailsOpen = signal(false);
  const details = signal("");
  const copying = signal(false);
  const feedback = signal<"written" | "requested" | "failed" | null>(null);
  const trackers = computed(() => {
    const rows: TrackerCorrection[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (tracker?.stayAlignedYawDeg != null) rows.push({ tracker, yaw: tracker.stayAlignedYawDeg });
    }
    return rows;
  });
  const largest = computed(() => trackers().reduce<TrackerCorrection | null>(
    (highest, row) => !highest || Math.abs(row.yaw) > Math.abs(highest.yaw) ? row : highest, null,
  ));
  function formatReport() {
    const state = props.state;
    const settings = poseOrder.map((id) => {
      const pose = state?.poses[id];
      const angles = pose?.angles;
      const measures = angles ? ` (upper_leg=${angles.upperLeg.toFixed(1)}, lower_leg=${angles.lowerLeg.toFixed(1)}, foot=${angles.foot.toFixed(1)})` : "";
      return `${id}: ${state ? `${pose?.enabled ? "enabled" : "disabled"}, ${pose?.source ?? "unrecorded"}${measures}` : "unavailable"}`;
    });
    const corrections = trackers().map((row) => `${trackerLabel(props.store, row.tracker)}: correction=${row.yaw.toFixed(1)}°`);
    return [
      "Stay Aligned debug info:", "", "GENERAL",
      `Enabled: ${state?.enabled ?? "unavailable"}`, "", "RELAXED POSES", ...settings,
      "", "TRACKERS", ...(corrections.length ? corrections : ["No tracker corrections reported."]),
    ].join("\n");
  }
  async function copy() {
    if (copying()) return;
    const text = formatReport();
    copying.set(true);
    try {
      feedback.set(await Clipboard.writeText(text));
    } catch {
      feedback.set("failed");
    } finally {
      copying.set(false);
    }
    if (detailsOpen() || feedback() === "failed") details.set(text);
    if (feedback() === "failed") detailsOpen.set(true);
  }

  return (
    <Card testID="stay-aligned-diagnostics" class="gap-3">
      <CardHeader>
        <CardTitle>{props.store.t("settings-stay_aligned-debug-label")}</CardTitle>
        <CardDescription>{props.store.t("settings-stay_aligned-debug-description")}</CardDescription>
      </CardHeader>
      <If when={largest()} else={<Text class="text-sm text-muted-foreground">{props.store.t("settings-stay_aligned-debug-no_corrections")}</Text>}>
        {(row) => (
          <View class="flex-row flex-wrap items-baseline gap-2">
            <Text class="text-sm text-muted-foreground">{props.store.t("settings-stay_aligned-status-largest_correction")}</Text>
            <Text class="tabular-nums text-foreground">{row().yaw.toFixed(1)}°</Text>
            <Text class="text-sm text-muted-foreground">{trackerLabel(props.store, row().tracker)}</Text>
          </View>
        )}
      </If>
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          testID="stay-aligned-copy-diagnostics"
          size="sm"
          busy={copying()}
          label={props.store.t("settings-stay_aligned-debug-copy-short")}
          accessibilityLabel={props.store.t("settings-stay_aligned-debug-copy-label")}
          onPress={copy}
        />
        <If when={feedback()}>
          {(value) => <Text class="text-sm text-muted-foreground">{props.store.t(
            value() === "written" ? "settings-stay_aligned-debug-copied"
              : value() === "requested" ? "settings-stay_aligned-debug-copy_requested"
                : "settings-stay_aligned-debug-copy_failed",
          )}</Text>}
        </If>
      </View>
      <Collapsible
        open={detailsOpen()}
        onOpenChange={(event) => {
          if (event.open) details.set(formatReport());
          detailsOpen.set(event.open);
        }}
        label={props.store.t("settings-stay_aligned-debug-report")}
      >
        <Text class="select-text font-mono text-sm text-card-foreground">{details()}</Text>
      </Collapsible>
    </Card>
  );
}

/** Stay Aligned settings, guided preset recording, and tracker diagnostics. */
export function StayAlignedPage(props: StayAlignedPageProps) {
  const selectedPose = signal<StayAlignedPreset | null>(null);
  const posesHidden = signal(false);
  const saving = signal(false);
  const error = signal<string | null>(null);
  const state = () => props.stayAlignedState?.() ?? null;
  const recording = () => state()?.recording ?? null;
  const settingsEditable = () => props.onUpdateStayAligned !== undefined && state() !== null;

  async function update(change: StayAlignedUpdate) {
    const apply = props.onUpdateStayAligned;
    if (!apply || saving() || state() === null) return;
    saving.set(true);
    error.set(null);
    try {
      await apply(change);
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : props.store.t("settings-stay_aligned-save_error"));
    } finally {
      saving.set(false);
    }
  }

  return (
    <View class="flex-1 bg-background">
      <Scroll class="flex-1" testID="stay-aligned-page">
        <View class="gap-4 p-4">
          <View class="gap-2">
            <Text role="header" class="text-xl font-semibold text-foreground">{props.store.t("settings-sidebar-stay_aligned")}</Text>
            <RichLocalizedText spans={props.store.tRich("settings-stay_aligned-description")} class="text-sm text-muted-foreground" />
          </View>
          <Card class="gap-2">
            <Switch
              testID="stay-aligned-enabled"
              label={props.store.t("settings-stay_aligned-enabled-label")}
              checked={state()?.enabled ?? false}
              disabled={!settingsEditable() || saving()}
              onChange={(event) => update({ kind: "enabled", enabled: event.checked })}
            />
            <CardDescription>{props.store.t("settings-stay_aligned-enabled-label-description")}</CardDescription>
            <If when={state() === null}>
              <CardDescription>{props.store.t(props.stayAlignedState ? "settings-stay_aligned-loading" : "settings-stay_aligned-settings_unavailable")}</CardDescription>
            </If>
            <If when={error()}>{(message) => <Text class="text-sm text-destructive">{message()}</Text>}</If>
          </Card>
          <View class="gap-3">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text role="header" class="text-lg font-semibold text-foreground">{props.store.t("settings-stay_aligned-poses_group")}</Text>
              <Switch
                testID="stay-aligned-hide-poses"
                label={props.store.t("settings-stay_aligned-hide_poses")}
                checked={posesHidden()}
                onChange={(event) => {
                  if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
                  posesHidden.set(event.checked);
                }}
              />
            </View>
            <If when={!posesHidden()}>
              <RichLocalizedText spans={props.store.tRich("settings-stay_aligned-poses_group-description")} class="text-sm text-muted-foreground" />
              <Each of={poseOrder}>
                {(pose) => (
                  <PosePresetCard
                    store={props.store}
                    pose={pose()}
                    state={state() ? state()?.poses[pose()] ?? null : undefined}
                    saving={saving()}
                    editing={settingsEditable()}
                    recording={recording()?.phase === "running"}
                    onRecord={() => selectedPose.set(pose())}
                    onUpdate={update}
                  />
                )}
              </Each>
            </If>
          </View>
          <DiagnosticsPanel store={props.store} state={state()} />
        </View>
      </Scroll>
      <If when={selectedPose()}>
        {(pose) => (
          <PoseRecorderDialog
            store={props.store}
            pose={pose()}
            recording={state() !== null ? recording : undefined}
            onCancelPoseRecording={props.onCancelPoseRecording}
            onClose={() => selectedPose.set(null)}
          />
        )}
      </If>
    </View>
  );
}
