import { Clipboard, computed, Image, Scroll, signal, Text, View } from "nsh";
import type { EngineStore, StayAlignedPreset, TrackerSummary } from "../../store";
import { Button, Card, Collapsible, IconButton, RichLocalizedText, Switch, Tooltip } from "../../ui";
import { PoseRecorderDialog } from "./PoseRecorderDialog";
import { poseOrder, poses, type StayAlignedPoseState, type StayAlignedPosition, type StayAlignedUiState, type StayAlignedUpdate } from "./poses";

export interface StayAlignedPageProps {
  store: EngineStore;
  stayAlignedState?: () => StayAlignedUiState | null;
  onUpdateStayAligned?: (update: StayAlignedUpdate) => Promise<void>;
  onCancelPoseRecording?: (pose: StayAlignedPreset) => Promise<void>;
}

type PillTone = "success" | "warning" | "neutral";

function StatusPill(props: { label: string; tone: PillTone }) {
  const dotClass = () =>
    props.tone === "success" ? "bg-success"
      : props.tone === "warning" ? "bg-warning"
        : "bg-muted-foreground";
  const bgClass = () =>
    props.tone === "success" ? "bg-success/15 text-foreground"
      : props.tone === "warning" ? "bg-warning/15 text-foreground"
        : "bg-secondary text-foreground";
  return (
    <View class={`h-6 shrink-0 flex-row items-center justify-center gap-1.5 rounded-full px-2.5 py-0 ${bgClass()}`}>
      <View class={`size-2 shrink-0 rounded-full ${dotClass()}`} />
      <Text style={{ numberOfLines: 1, textAlignVertical: "center" }} class="truncate text-(length:--type-xs) font-medium leading-4 text-foreground">
        {props.label}
      </Text>
    </View>
  );
}

function positionLabelKey(pose: StayAlignedPosition): string {
  switch (pose) {
    case "Standing": return "settings-stay_aligned-position-standing";
    case "SittingChair": return "settings-stay_aligned-position-sitting";
    case "FlatGround": return "settings-stay_aligned-position-flat";
    case "Kneeling": return "settings-stay_aligned-position-kneeling";
  }
}

function missingPartLabelKey(code: string): string {
  switch (code) {
    case "UPPER_BODY": return "settings-stay_aligned-recorder-part-upper_body";
    case "LEFT_UPPER_LEG": return "body_part-LEFT_UPPER_LEG";
    case "RIGHT_UPPER_LEG": return "body_part-RIGHT_UPPER_LEG";
    case "LEFT_LOWER_LEG": return "body_part-LEFT_LOWER_LEG";
    case "RIGHT_LOWER_LEG": return "body_part-RIGHT_LOWER_LEG";
    default: return code;
  }
}

function trackerLabel(store: EngineStore, tracker: TrackerSummary) {
  return store.t(`body_part-${tracker.assignedBone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE"}`);
}

interface TrackerCorrection {
  tracker: TrackerSummary;
  yaw: number;
}

function PosePresetRow(props: {
  store: EngineStore;
  pose: StayAlignedPreset;
  state: StayAlignedPoseState | null | undefined;
  saving: boolean;
  recording: boolean;
  editing: boolean;
  divider: boolean;
  onRecord: () => void;
  onUpdate: (update: StayAlignedUpdate) => void;
}) {
  const preset = () => poses[props.pose];
  const label = () => props.store.t(preset().key);
  const recorded = () => props.state?.source === "recorded";
  const pillLabel = () =>
    props.state === undefined
      ? props.store.t("settings-stay_aligned-unavailable")
      : props.store.t(recorded() ? "settings-stay_aligned-badge-recorded" : "settings-stay_aligned-badge-not_recorded");
  const pillTone = (): PillTone => (props.state === undefined ? "neutral" : recorded() ? "success" : "warning");
  const recordLabel = () => props.store.t(recorded() ? "settings-stay_aligned-record_again" : "settings-stay_aligned-record");

  return (
    <View
      testID={`stay-aligned-pose-${props.pose}`}
      class={`flex-row flex-wrap items-center justify-between gap-3 py-3 ${props.divider ? "border-t border-border" : ""}`}
    >
      <View class="min-w-0 flex-1 flex-row items-center gap-3">
        <View class="size-7 shrink-0 items-center justify-center">
          <IconButton
            size="sm"
            icon="rotate-ccw"
            disabled={!recorded() || !props.editing || props.saving || props.recording}
            class={recorded() ? "opacity-90" : "opacity-25"}
            accessibilityLabel={`${props.store.t("settings-stay_aligned-reset_pose")}: ${label()}`}
            tooltip={<Tooltip label={props.store.t("settings-stay_aligned-reset_pose")} />}
            onPress={() => props.onUpdate({ kind: "resetPose", pose: props.pose })}
          />
        </View>
        <Image src={preset().image} class="size-14 shrink-0 object-contain" accessible={false} />
        <View class="min-w-0 flex-1 gap-1">
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{label()}</Text>
            <StatusPill label={pillLabel()} tone={pillTone()} />
          </View>
          <RichLocalizedText spans={props.store.tRich(`${preset().key}-description`)} class="text-(length:--type-xs) text-muted-foreground" />
        </View>
      </View>
      <View class="shrink-0 flex-row items-center gap-3">
        <Button
          testID={`stay-aligned-record-${props.pose}`}
          size="sm"
          variant="secondary"
          label={recordLabel()}
          accessibilityLabel={`${recordLabel()}: ${label()}`}
          disabled={props.saving || props.recording}
          onPress={props.onRecord}
        />
        <Switch
          size="sm"
          accessibilityLabel={`${props.store.t("settings-stay_aligned-use_pose")}: ${label()}`}
          checked={props.state?.enabled ?? false}
          disabled={!props.editing || props.saving || props.recording || !props.state || !recorded()}
          onChange={(event) => props.onUpdate({ kind: "poseEnabled", pose: props.pose, enabled: event.checked })}
        />
      </View>
    </View>
  );
}

/** Stay Aligned settings, live status telemetry, guided preset recording, and diagnostics. */
export function StayAlignedPage(props: StayAlignedPageProps) {
  const selectedPose = signal<StayAlignedPreset | null>(null);
  const saving = signal(false);
  const error = signal<string | null>(null);
  const detailsOpen = signal(false);
  const details = signal("");
  const copying = signal(false);
  const feedback = signal<"written" | "requested" | "failed" | null>(null);

  const state = () => props.stayAlignedState?.() ?? null;
  const recording = () => state()?.recording ?? null;
  const settingsEditable = () => props.onUpdateStayAligned !== undefined && state() !== null;

  const trackers = computed(() => {
    const rows: TrackerCorrection[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (tracker?.stayAlignedYawDeg != null) rows.push({ tracker, yaw: tracker.stayAlignedYawDeg });
    }
    return rows;
  });

  const largest = computed(() =>
    trackers().reduce<TrackerCorrection | null>(
      (highest, row) => !highest || Math.abs(row.yaw) > Math.abs(highest.yaw) ? row : highest,
      null,
    ),
  );

  const detectedPoseState = computed((): "ready" | "not_recorded" | "disabled" | "unknown" => {
    const detected = state()?.detectedPose;
    if (!detected) return "unknown";
    if (detected === "Kneeling") return "ready";
    const pose = state()?.poses[detected];
    if (!pose || pose.source === "unrecorded") return "not_recorded";
    return pose.enabled ? "ready" : "disabled";
  });

  const correctionStatus = computed((): { tone: PillTone; badge: string; text: string } => {
    const current = state();
    if (!current || !current.enabled) {
      return {
        tone: "neutral",
        badge: props.store.t("settings-stay_aligned-status-badge-disabled"),
        text: props.store.t("settings-stay_aligned-status-text-disabled"),
      };
    }
    const missing = current.missingParts ?? [];
    if (missing.length > 0) {
      return {
        tone: "warning",
        badge: props.store.t("settings-stay_aligned-status-badge-not_correcting"),
        text: props.store.t("settings-stay_aligned-trackers-missing", {
          parts: missing.map((part) => props.store.t(missingPartLabelKey(part))).join(", "),
        }),
      };
    }
    if (detectedPoseState() !== "ready") {
      return {
        tone: "neutral",
        badge: props.store.t("settings-stay_aligned-status-badge-not_correcting"),
        text: props.store.t("settings-stay_aligned-status-text-pose_unusable"),
      };
    }
    return {
      tone: "success",
      badge: props.store.t("settings-stay_aligned-status-badge-correcting"),
      text: props.store.t("settings-stay_aligned-status-text-correcting"),
    };
  });

  const positionStatus = computed((): { tone: PillTone; badge: string; poseName: string | null; text: string } => {
    const current = state();
    const enabled = current?.enabled === true;
    const detected = current?.detectedPose ?? null;
    const poseState = detectedPoseState();
    const poseName = detected ? props.store.t("settings-stay_aligned-status-pose-name", { pose: props.store.t(positionLabelKey(detected)) }) : null;
    if (poseState === "ready") {
      return {
        tone: enabled ? "success" : "neutral",
        badge: props.store.t("settings-stay_aligned-status-badge-pose-ready"),
        poseName,
        text: props.store.t("settings-stay_aligned-status-pose-ready"),
      };
    }
    if (poseState === "not_recorded") {
      return {
        tone: enabled ? "warning" : "neutral",
        badge: props.store.t("settings-stay_aligned-status-badge-pose-not_recorded"),
        poseName,
        text: props.store.t("settings-stay_aligned-status-pose-not_recorded"),
      };
    }
    if (poseState === "disabled") {
      return {
        tone: "neutral",
        badge: props.store.t("settings-stay_aligned-status-badge-pose-disabled"),
        poseName,
        text: props.store.t("settings-stay_aligned-status-pose-disabled"),
      };
    }
    return {
      tone: enabled ? "warning" : "neutral",
      badge: props.store.t("settings-stay_aligned-status-badge-pose-unknown"),
      poseName: null,
      text: props.store.t("settings-stay_aligned-status-pose-unknown"),
    };
  });

  const largestDescription = computed(() => {
    if (!state()?.enabled) return props.store.t("settings-stay_aligned-status-largest_correction-off");
    const top = largest();
    if (!top) return props.store.t("settings-stay_aligned-status-largest_correction-none");
    return props.store.t("settings-stay_aligned-status-largest_correction-part", {
      part: trackerLabel(props.store, top.tracker),
    });
  });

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

  function formatReport() {
    const current = state();
    const settings = poseOrder.map((id) => {
      const pose = current?.poses[id];
      const angles = pose?.angles;
      const measures = angles ? ` (upper_leg=${angles.upperLeg.toFixed(1)}, lower_leg=${angles.lowerLeg.toFixed(1)}, foot=${angles.foot.toFixed(1)})` : "";
      return `${id}: ${current ? `${pose?.enabled ? "enabled" : "disabled"}, ${pose?.source ?? "unrecorded"}${measures}` : "unavailable"}`;
    });
    const corrections = trackers().map((row) => `${trackerLabel(props.store, row.tracker)}: correction=${row.yaw.toFixed(1)}° locked=${row.tracker.stayAlignedLocked === true}`);
    return [
      "Stay Aligned debug info:", "", "GENERAL",
      `Enabled: ${current?.enabled ?? "unavailable"}`,
      `Pause centering when not upright: ${current?.pauseCenteringWhenNotUpright ?? "unavailable"}`,
      `Detected position: ${current?.detectedPose ?? "unknown"}`, "",
      "RELAXED POSES", ...settings, "",
      "TRACKERS", ...(corrections.length ? corrections : ["No tracker corrections reported."]),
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
    <View class="min-h-0 flex-1">
      <Scroll class="min-h-0 flex-1" testID="stay-aligned-page">
        <View class="gap-5 pb-6">
          <RichLocalizedText spans={props.store.tRich("settings-stay_aligned-description")} class="max-w-3xl text-(length:--type-sm) text-muted-foreground" />

          <Card class="gap-2">
            <View class="flex-row items-center justify-between gap-3">
              <View class="min-w-0 flex-1 flex-row items-start gap-2">
                <View class="size-7 shrink-0 items-center justify-center">
                  <IconButton
                    size="sm"
                    icon="rotate-ccw"
                    disabled={!settingsEditable() || saving() || !(state()?.enabled ?? false)}
                    class={state()?.enabled ? "opacity-90" : "opacity-25"}
                    accessibilityLabel={props.store.t("settings-reset_default")}
                    tooltip={<Tooltip label={props.store.t("settings-reset_default")} />}
                    onPress={() => update({ kind: "enabled", enabled: false })}
                  />
                </View>
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-enabled-label")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-stay_aligned-enabled-label-description")}</Text>
                </View>
              </View>
              <Switch
                testID="stay-aligned-enabled"
                accessibilityLabel={props.store.t("settings-stay_aligned-enabled-label")}
                checked={state()?.enabled ?? false}
                disabled={!settingsEditable() || saving()}
                onChange={(event) => update({ kind: "enabled", enabled: event.checked })}
              />
            </View>
            <View class="flex-row items-center justify-between gap-3 border-t border-border pt-2">
              <View class="min-w-0 flex-1 flex-row items-start gap-2">
                <View class="size-7 shrink-0 items-center justify-center">
                  <IconButton
                    size="sm"
                    icon="rotate-ccw"
                    disabled={!settingsEditable() || saving() || !(state()?.pauseCenteringWhenNotUpright ?? false)}
                    class={state()?.pauseCenteringWhenNotUpright ? "opacity-90" : "opacity-25"}
                    accessibilityLabel={props.store.t("settings-reset_default")}
                    tooltip={<Tooltip label={props.store.t("settings-reset_default")} />}
                    onPress={() => update({ kind: "pauseNotUpright", enabled: false })}
                  />
                </View>
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-pause_not_upright-label")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-stay_aligned-pause_not_upright-description")}</Text>
                </View>
              </View>
              <Switch
                testID="stay-aligned-pause-not-upright"
                accessibilityLabel={props.store.t("settings-stay_aligned-pause_not_upright-label")}
                checked={state()?.pauseCenteringWhenNotUpright ?? false}
                disabled={!settingsEditable() || saving() || !(state()?.enabled ?? false)}
                onChange={(event) => update({ kind: "pauseNotUpright", enabled: event.checked })}
              />
            </View>
            <If when={state() === null}>
              <Text class="pl-9 text-(length:--type-xs) text-muted-foreground">
                {props.store.t(props.stayAlignedState ? "settings-stay_aligned-loading" : "settings-stay_aligned-settings_unavailable")}
              </Text>
            </If>
            <If when={error()}>{(message) => <Text class="pl-9 text-(length:--type-xs) text-destructive">{message()}</Text>}</If>
          </Card>

          <View class="gap-2">
            <View class="flex-row items-center gap-3">
              <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
                {props.store.t("settings-stay_aligned-status_group")}
              </Text>
              <View class="h-px flex-1 bg-border" />
            </View>
            <Card testID="stay-aligned-status" class="gap-0 py-1">
              <View class="flex-row items-center justify-between gap-3 py-3">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-status-correction")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{correctionStatus().text}</Text>
                </View>
                <StatusPill label={correctionStatus().badge} tone={correctionStatus().tone} />
              </View>
              <View class="flex-row items-center justify-between gap-3 border-t border-border py-3">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-status-position")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">
                    {positionStatus().poseName ? `${positionStatus().poseName} ${positionStatus().text}` : positionStatus().text}
                  </Text>
                </View>
                <StatusPill label={positionStatus().badge} tone={positionStatus().tone} />
              </View>
              <View class="flex-row items-center justify-between gap-3 border-t border-border py-3">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-status-largest_correction")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{largestDescription()}</Text>
                </View>
                <Text class="shrink-0 px-2 text-(length:--type-sm) font-bold tabular-nums text-foreground">
                  {(largest()?.yaw ?? 0).toFixed(1)}°
                </Text>
              </View>
            </Card>
          </View>

          <View class="gap-2">
            <View class="flex-row items-center gap-3">
              <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
                {props.store.t("settings-stay_aligned-poses_group")}
              </Text>
              <View class="h-px flex-1 bg-border" />
            </View>
            <RichLocalizedText spans={props.store.tRich("settings-stay_aligned-poses_group-description")} class="max-w-3xl text-(length:--type-xs) text-muted-foreground" />
            <Card class="gap-0 py-1">
              <Each of={poseOrder}>
                {(pose, idx) => (
                  <PosePresetRow
                    store={props.store}
                    pose={pose()}
                    state={state() ? state()?.poses[pose()] ?? null : undefined}
                    saving={saving()}
                    editing={settingsEditable()}
                    recording={recording()?.phase === "running"}
                    divider={idx() > 0}
                    onRecord={() => selectedPose.set(pose())}
                    onUpdate={update}
                  />
                )}
              </Each>
            </Card>
          </View>

          <View class="gap-2">
            <View class="flex-row items-center gap-3">
              <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
                {props.store.t("settings-stay_aligned-debug-label")}
              </Text>
              <View class="h-px flex-1 bg-border" />
            </View>
            <Card testID="stay-aligned-diagnostics" class="gap-3">
              <View class="flex-row items-center justify-between gap-3">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-stay_aligned-debug-copy-label")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-stay_aligned-debug-description")}</Text>
                </View>
                <Button
                  testID="stay-aligned-copy-diagnostics"
                  size="sm"
                  variant="secondary"
                  busy={copying()}
                  label={props.store.t("settings-stay_aligned-debug-copy-short")}
                  accessibilityLabel={props.store.t("settings-stay_aligned-debug-copy-label")}
                  onPress={copy}
                />
              </View>
              <If when={feedback()}>
                {(value) => <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t(
                  value() === "written" ? "settings-stay_aligned-debug-copied"
                    : value() === "requested" ? "settings-stay_aligned-debug-copy_requested"
                      : "settings-stay_aligned-debug-copy_failed",
                )}</Text>}
              </If>
              <Collapsible
                open={detailsOpen()}
                onOpenChange={(event) => {
                  if (event.open) details.set(formatReport());
                  detailsOpen.set(event.open);
                }}
                label={props.store.t("settings-stay_aligned-debug-report")}
              >
                <Text class="select-text font-mono text-(length:--type-xs) text-card-foreground">{details()}</Text>
              </Collapsible>
            </Card>
          </View>
        </View>
      </Scroll>
      <If when={selectedPose()}>
        {(pose) => (
          <PoseRecorderDialog
            store={props.store}
            pose={pose()}
            recording={state() !== null ? recording : undefined}
            detectedPose={() => state()?.detectedPose ?? null}
            missingParts={() => state()?.missingParts ?? []}
            onCancelPoseRecording={props.onCancelPoseRecording}
            onClose={() => selectedPose.set(null)}
          />
        )}
      </If>
    </View>
  );
}
