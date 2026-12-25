import { Clipboard, computed, Scroll, signal, Text, View } from "nsh";
import { trackerKeyId, type EngineStore, type TrackerSummary } from "../../store";
import { Button, Card, Collapsible, IconButton, RichLocalizedText, Switch, Tooltip } from "../../ui";
import { formatHeadingDegrees, trackerName } from "../../lib/trackerDisplay";
import type {
  ContinuousCalibrationTrackerEntry,
  ContinuousCalibrationUiState,
  ContinuousCalibrationUpdate,
} from "./types";

export interface ContinuousCalibrationPageProps {
  store: EngineStore;
  continuousCalibrationState?: () => ContinuousCalibrationUiState | null;
  onUpdateContinuousCalibration?: (update: ContinuousCalibrationUpdate) => Promise<void>;
  /** When hosted inside `SettingsRouter`, let the parent scroll view own scrolling. */
  embedded?: boolean;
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

function boneLabel(store: EngineStore, bone: string | null | undefined): string {
  return store.t(`body_part-${bone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE"}`);
}

interface TrackerRowView {
  key: string;
  label: string;
  bone: string;
  locked: boolean;
  yaw: number | null;
  mountingYawDeg: number | null;
  sigmaDeg: number | null;
  mountingMismatchDeg: number | null;
  magEnabled: boolean;
  reliableReference: boolean;
}

/** Continuous Calibration automatic 6-axis drift stabilization settings and live filter telemetry. */
export function ContinuousCalibrationPage(props: ContinuousCalibrationPageProps) {
  const saving = signal(false);
  const error = signal<string | null>(null);
  const detailsOpen = signal(false);
  const details = signal("");
  const copying = signal(false);
  const feedback = signal<"written" | "requested" | "failed" | null>(null);

  const state = () => props.continuousCalibrationState?.() ?? null;
  const settingsEditable = () => props.onUpdateContinuousCalibration !== undefined && state() !== null;
  const isBypassed = () => (state()?.enabled ?? false) && ((state()?.bypassed ?? false) || (props.store.continuousCalibrationBypassed?.() ?? false));

  const metaByKey = computed(() => {
    const map = new Map<string, ContinuousCalibrationTrackerEntry>();
    for (const item of state()?.trackers ?? []) {
      if (item.id) map.set(`${item.id.slot}:${item.id.generation}`, item);
    }
    return map;
  });

  const trackers = computed((): readonly TrackerRowView[] => {
    const metaMap = metaByKey();
    const rows: TrackerRowView[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker: TrackerSummary | undefined = props.store.tracker(key);
      if (!tracker || tracker.status.kind === "Disconnected") continue;
      const meta = metaMap.get(trackerKeyId(tracker.key));
      if (tracker.assignedBone == null && tracker.continuousCalibrationYawDeg == null) continue;
      rows.push({
        key,
        label: meta?.name ?? trackerName(tracker, undefined, props.store.t),
        bone: boneLabel(props.store, tracker.assignedBone),
        locked: tracker.continuousCalibrationLocked === true,
        yaw: tracker.continuousCalibrationYawDeg ?? meta?.yawCorrectionDeg ?? null,
        mountingYawDeg: tracker.mountingYawDeg ?? null,
        sigmaDeg: tracker.continuousCalibrationSigmaDeg ?? meta?.sigmaDeg ?? null,
        mountingMismatchDeg: tracker.mountingMismatchDeg ?? meta?.mountingMismatchDeg ?? null,
        magEnabled: meta?.magEnabled === true,
        reliableReference: meta?.reliableReference === true,
      });
    }
    return rows;
  });

  const largest = computed(() =>
    trackers().reduce<TrackerRowView | null>(
      (highest, row) => row.yaw != null && (highest?.yaw == null || Math.abs(row.yaw) > Math.abs(highest.yaw)) ? row : highest,
      null,
    ),
  );

  const correctionStatus = computed((): { tone: PillTone; badge: string; text: string } => {
    const current = state();
    if (!current || !current.enabled) {
      return {
        tone: "neutral",
        badge: props.store.t("settings-continuous_calibration-status-badge-disabled"),
        text: props.store.t("settings-continuous_calibration-status-text-disabled"),
      };
    }
    if (isBypassed()) {
      return {
        tone: "warning",
        badge: props.store.t("settings-continuous_calibration-status-badge-bypassed"),
        text: props.store.t("settings-continuous_calibration-status-text-bypassed"),
      };
    }
    return {
      tone: "success",
      badge: props.store.t("settings-continuous_calibration-status-badge-correcting"),
      text: props.store.t("settings-continuous_calibration-status-text-correcting"),
    };
  });

  const largestDescription = computed(() => {
    if (!state()?.enabled) return props.store.t("settings-continuous_calibration-status-largest_correction-off");
    const top = largest();
    if (top?.yaw == null || Math.abs(top.yaw) < 0.05) {
      return props.store.t("settings-continuous_calibration-status-largest_correction-none");
    }
    return props.store.t("settings-continuous_calibration-status-largest_correction-part", {
      part: top.bone,
    });
  });

  function rowStatusBadge(row: TrackerRowView): { label: string; tone: PillTone } {
    if (row.reliableReference) {
      return { label: props.store.t("settings-continuous_calibration-tracker-bypass-ref"), tone: "neutral" };
    }
    if (row.magEnabled) {
      return { label: props.store.t("settings-continuous_calibration-tracker-bypass-mag"), tone: "neutral" };
    }
    if (isBypassed()) {
      return { label: props.store.t("settings-continuous_calibration-tracker-bypassed"), tone: "warning" };
    }
    if (row.locked) {
      return { label: props.store.t("tracker-continuous_calibration-locked"), tone: "success" };
    }
    return { label: props.store.t("settings-continuous_calibration-tracker-tracking"), tone: "success" };
  }

  async function update(change: ContinuousCalibrationUpdate) {
    const apply = props.onUpdateContinuousCalibration;
    if (!apply || saving() || state() === null) return;
    saving.set(true);
    error.set(null);
    try {
      await apply(change);
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : props.store.t("settings-continuous_calibration-save_error"));
    } finally {
      saving.set(false);
    }
  }

  function angle(value: number | null | undefined) {
    return value == null ? "—" : formatHeadingDegrees(value, props.store.locale());
  }

  function formatReport() {
    const current = state();
    const corrections = trackers().map((row) => {
      const mounting = row.mountingYawDeg == null ? "n/a" : `${row.mountingYawDeg.toFixed(1)}°`;
      const correction = row.yaw == null ? "n/a" : `${row.yaw.toFixed(1)}°`;
      const sigma = row.sigmaDeg == null ? "n/a" : `±${row.sigmaDeg.toFixed(1)}°`;
      const mountErr = row.mountingMismatchDeg == null ? "" : ` mountErr=${row.mountingMismatchDeg.toFixed(1)}°`;
      const bypass = row.reliableReference ? " ref" : row.magEnabled ? " mag" : isBypassed() ? " bypassed" : "";
      return `${row.bone} (${row.label}): mountingYaw=${mounting} correction=${correction} sigma=${sigma}${mountErr} locked=${row.locked}${bypass}`;
    });
    return [
      "Continuous Calibration 6-axis heading estimator debug info:", "", "GENERAL",
      `Enabled: ${current?.enabled ?? "unavailable"}`,
      `Bypassed: ${current ? isBypassed() : "unavailable"}`, "",
      "TRACKERS", ...(corrections.length ? corrections : ["No active assigned trackers reported."]),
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

  const content = (
    <View testID={props.embedded ? "continuous-calibration-page" : undefined} class="gap-4 pb-6 sm:gap-5">
      <RichLocalizedText spans={props.store.tRich("settings-continuous_calibration-description")} class="pt-0.5 text-(length:--type-xs) leading-relaxed text-muted-foreground" />

      <Card class="gap-3 p-3 sm:p-4">
        <View class="gap-2">
          <View class="flex-row items-center justify-between gap-2.5 sm:gap-3">
            <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-continuous_calibration-enabled-label")}</Text>
              <IconButton
                size="sm"
                icon="rotate-ccw"
                hitSlop={6}
                disabled={!settingsEditable() || saving() || state()?.enabled !== false}
                class={`size-7 pointer-coarse:size-7 shrink-0 ${state()?.enabled === false ? "opacity-90" : "opacity-25"}`}
                accessibilityLabel={props.store.t("settings-reset_default")}
                tooltip={<Tooltip label={props.store.t("settings-reset_default")} />}
                onPress={() => update({ kind: "enabled", enabled: true })}
              />
            </View>
            <Switch
              testID="continuous-calibration-enabled"
              accessibilityLabel={props.store.t("settings-continuous_calibration-enabled-label")}
              checked={state()?.enabled ?? false}
              disabled={!settingsEditable() || saving()}
              onChange={(event) => update({ kind: "enabled", enabled: event.checked })}
            />
          </View>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{props.store.t("settings-continuous_calibration-enabled-label-description")}</Text>
        </View>

        <View class="gap-2 border-t border-border pt-3">
          <View class="flex-row items-center justify-between gap-2.5 sm:gap-3">
            <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
              <Text class={`min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold ${state()?.enabled ? "text-foreground" : "text-muted-foreground"}`}>
                {props.store.t("settings-continuous_calibration-bypass-label")}
              </Text>
              <IconButton
                size="sm"
                icon="rotate-ccw"
                hitSlop={6}
                disabled={!settingsEditable() || saving() || !isBypassed()}
                class={`size-7 pointer-coarse:size-7 shrink-0 ${isBypassed() ? "opacity-90" : "opacity-25"}`}
                accessibilityLabel={props.store.t("settings-reset_default")}
                tooltip={<Tooltip label={props.store.t("settings-reset_default")} />}
                onPress={() => update({ kind: "bypass", bypassed: false })}
              />
            </View>
            <Switch
              testID="continuous-calibration-bypass"
              accessibilityLabel={props.store.t("settings-continuous_calibration-bypass-label")}
              checked={isBypassed()}
              disabled={!settingsEditable() || saving() || !(state()?.enabled ?? false)}
              onChange={(event) => update({ kind: "bypass", bypassed: event.checked })}
            />
          </View>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{props.store.t("settings-continuous_calibration-bypass-description")}</Text>
        </View>

        <If when={state() === null}>
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {props.store.t(props.continuousCalibrationState ? "settings-continuous_calibration-loading" : "settings-continuous_calibration-settings_unavailable")}
          </Text>
        </If>
        <If when={error()}>{(message: () => string) => <Text class="text-(length:--type-xs) text-destructive">{message()}</Text>}</If>
      </Card>

      <View class="gap-2">
        <View class="flex-row items-center gap-3">
          <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {props.store.t("settings-continuous_calibration-status_group")}
          </Text>
          <View class="h-px flex-1 bg-border" />
        </View>
        <Card testID="continuous-calibration-status" class="gap-0 py-1">
          <View class="flex-row items-center justify-between gap-3 py-3">
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-continuous_calibration-status-correction")}</Text>
              <Text class="text-(length:--type-xs) text-muted-foreground">{correctionStatus().text}</Text>
            </View>
            <StatusPill label={correctionStatus().badge} tone={correctionStatus().tone} />
          </View>
          <View class="flex-row items-center justify-between gap-3 border-t border-border py-3">
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-continuous_calibration-status-largest_correction")}</Text>
              <Text class="text-(length:--type-xs) text-muted-foreground">{largestDescription()}</Text>
            </View>
            <Text class={`shrink-0 px-2 text-(length:--type-sm) font-bold tabular-nums ${isBypassed() ? "text-muted-foreground" : "text-foreground"}`}>
              {angle(largest()?.yaw)}
            </Text>
          </View>
        </Card>
      </View>

      <View class="gap-2">
        <View class="flex-row items-center gap-3">
          <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {props.store.t("settings-continuous_calibration-trackers_group")}
          </Text>
          <View class="h-px flex-1 bg-border" />
        </View>
        <If when={trackers().some((row) => row.mountingYawDeg != null)}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("tracker-mounting-angle-reference")}</Text>
        </If>
        <Card testID="continuous-calibration-trackers" class="gap-0 py-1">
          <If
            when={trackers().length > 0}
            else={
              <Text class="py-3 text-(length:--type-xs) text-muted-foreground">
                {props.store.t("settings-continuous_calibration-tracker-none")}
              </Text>
            }
          >
            <Each of={trackers()} key={(row) => row.key}>
              {(row, idx) => (
                <View class={`flex-row flex-wrap items-center gap-3 py-2.5 ${idx() > 0 ? "border-t border-border" : ""}`}>
                  <View class="min-w-28 flex-1 gap-0.5">
                    <Text class="truncate text-(length:--type-sm) font-semibold text-foreground">{row().bone}</Text>
                    <Text class="truncate text-(length:--type-xs) text-muted-foreground">{row().label}</Text>
                  </View>
                  <If when={(row().mountingMismatchDeg ?? 0) >= 8.0}>
                    <StatusPill
                      tone="warning"
                      label={props.store.t("settings-continuous_calibration-tracker-mount_warn", {
                        deg: angle(row().mountingMismatchDeg),
                      })}
                    />
                  </If>
                  <StatusPill label={rowStatusBadge(row()).label} tone={rowStatusBadge(row()).tone} />
                  <View class="flex-1 basis-64 flex-row flex-wrap items-start gap-3">
                    <View class="min-w-28 flex-1 items-end gap-0.5">
                      <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("tracker-mounting-angle")}</Text>
                      <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">{angle(row().mountingYawDeg)}</Text>
                    </View>
                    <View class="min-w-32 flex-1 items-end gap-0.5">
                      <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("tracker-heading-correction")}</Text>
                      <Text class={`text-(length:--type-sm) font-semibold tabular-nums ${isBypassed() && !row().reliableReference && !row().magEnabled ? "text-muted-foreground" : "text-foreground"}`}>
                        {angle(row().yaw)}
                      </Text>
                      <If when={row().sigmaDeg != null}>
                        <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                          {props.store.t("settings-continuous_calibration-tracker-sigma", { sigma: angle(row().sigmaDeg) })}
                        </Text>
                      </If>
                    </View>
                  </View>
                </View>
              )}
            </Each>
          </If>
        </Card>
      </View>

      <View class="gap-2">
        <View class="flex-row items-center gap-3">
          <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {props.store.t("settings-continuous_calibration-debug-label")}
          </Text>
          <View class="h-px flex-1 bg-border" />
        </View>
        <Card testID="continuous-calibration-diagnostics" class="gap-3">
          <View class="flex-row items-center justify-between gap-3">
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.store.t("settings-continuous_calibration-debug-copy-label")}</Text>
              <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-continuous_calibration-debug-description")}</Text>
            </View>
            <Button
              testID="continuous-calibration-copy-diagnostics"
              size="sm"
              variant="secondary"
              busy={copying()}
              label={props.store.t("settings-continuous_calibration-debug-copy-short")}
              accessibilityLabel={props.store.t("settings-continuous_calibration-debug-copy-label")}
              onPress={copy}
            />
          </View>
          <If when={feedback()}>
            {(value: () => "written" | "requested" | "failed") => (
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.store.t(
                  value() === "written" ? "settings-continuous_calibration-debug-copied"
                    : value() === "requested" ? "settings-continuous_calibration-debug-copy_requested"
                      : "settings-continuous_calibration-debug-copy_failed",
                )}
              </Text>
            )}
          </If>
          <View class="border-t border-border pt-2">
            <Collapsible
              open={detailsOpen()}
              onOpenChange={(event) => {
                if (event.open) details.set(formatReport());
                detailsOpen.set(event.open);
              }}
              label={props.store.t("settings-continuous_calibration-debug-report")}
            >
              <Text class="select-text font-mono text-(length:--type-xs) text-card-foreground">{details()}</Text>
            </Collapsible>
          </View>
        </Card>
      </View>
    </View>
  );

  if (props.embedded) return content;

  return (
    <View class="min-h-0 flex-1">
      <Scroll class="min-h-0 flex-1" testID="continuous-calibration-page">
        {content}
      </Scroll>
    </View>
  );
}
