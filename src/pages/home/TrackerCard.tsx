import { computed, Text, View } from "nsh";
import {
  trackerRoute,
  type AppRouter,
  type EngineStore,
  type TrackerChecklistWarning,
  type TrackerKeyId,
  type TrackerSummary,
  type Translate,
} from "../../store";
import { Badge, Button, Icon, Tooltip } from "../../ui";
import { trackerGlowMotion } from "../../ui/styles";
import {
  batteryIcon,
  batteryTone,
  formatBatteryRuntime,
  formatDeveloperFirmwareSummary,
  formatPacketLoss,
  formatPacketLossSummary,
  formatHeadingDegrees,
  formatTrackerVector,
  handSlotClass,
  isTrackerCharging,
  isWristBone,
  signalIcon,
  signalTone,
  trackerBatteryPercent,
  trackerBoneLabel,
  trackerGlyphIcon,
  trackerName,
  trackerPrimaryStatusInfo,
  warmupBadgeInfo,
  type TrackerDetails,
  type TrackerDetailsLookup,
  type WarmupBadgeInfo,
} from "../../lib/trackerDisplay";
import { trackerGlowStyle } from "../../lib/trackerVelocity";

export {
  batteryIcon,
  batteryTone,
  formatBatteryRuntime,
  formatPacketLoss,
  formatPacketLossSummary,
  formatHeadingDegrees,
  formatTrackerVector,
  isTrackerCharging,
  signalIcon,
  signalTone,
  trackerBatteryPercent,
  trackerBoneLabel,
  trackerGlyphIcon,
  trackerName,
  warmupBadgeInfo,
  type TrackerDetails,
  type TrackerDetailsLookup,
  type WarmupBadgeInfo,
};

export interface TrackerCardProps {
  store: EngineStore;
  router: AppRouter;
  trackerKey: TrackerKeyId;
  trackerDetails?: TrackerDetailsLookup;
  velocity?: () => number;
  warning?: () => TrackerChecklistWarning | undefined;
  showBatteryVoltage?: boolean;
  showNumericSignal?: boolean;
  showPairingId?: boolean;
  showMountingAngle?: boolean;
  showTrackerStatusDetails?: boolean;
}

/** The shared name and live connection state rendered by both tracker layouts. */
export function TrackerIdentityCell(props: {
  tracker: TrackerSummary;
  details?: TrackerDetails;
  warning?: TrackerChecklistWarning;
  showMountingAngle?: boolean;
  showTrackerStatusDetails?: boolean;
  t: Translate;
  locale: string;
}) {
  const name = computed(() => props.details?.name || (props.tracker.assignedBone
    ? trackerBoneLabel(props.t, props.tracker.assignedBone) : trackerName(props.tracker, props.details, props.t)));
  const status = computed(() => trackerPrimaryStatusInfo(props.tracker));
  const mounting = computed(() => {
    if (props.showMountingAngle === false) return null;
    const angle = props.tracker.mountingYawDeg;
    return angle == null ? null : formatHeadingDegrees(angle, props.locale);
  });
  const statusText = computed(() => {
    const label = props.t(status().labelKey);
    if (!props.showTrackerStatusDetails) return label;
    const details = formatDeveloperFirmwareSummary(props.tracker.firmwareState, props.t, props.tracker.status);
    if (!details) return label;
    const text = `${label} · ${details}`;
    return props.locale.startsWith("zh") || props.locale === "ja" ? text.replaceAll(" · ", "·") : text;
  });

  return (
    <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
      <View class={`relative size-7 shrink-0 items-center justify-center rounded-md bg-primary/20 ${
        props.warning ? "border-2 border-warning" : ""
      }`}>
        <Icon name={trackerGlyphIcon(props.tracker)} size={18} tone="primary" />
        <If when={props.warning}>
          {(warn) => (
            <View class="absolute -end-1.5 -bottom-1 rounded-full bg-card p-0.5">
              <Icon
                name="alert-triangle"
                size={12}
                tone="warning"
                accessibilityLabel={props.t(warn().labelKey)}
              />
            </View>
          )}
        </If>
      </View>
      <View class="min-w-0 flex-1 gap-0.5">
        <View class="flex-row items-center gap-1.5">
          <Text
            style={{ numberOfLines: 1 }}
            class="min-w-0 shrink truncate text-(length:--type-sm) font-semibold text-foreground"
            tooltip={<Tooltip label={name()} />}
          >{name()}</Text>
          <If when={mounting()}>
            {(angle) => (
              <Text
                class="shrink-0 text-(length:--type-xs) tabular-nums text-muted-foreground"
                style={{ numberOfLines: 1 }}
                accessibilityLabel={props.t("tracker-mounting-angle-value", { angle: angle() })}
                tooltip={<Tooltip label={props.t("tracker-mounting-angle")} />}
              >{angle()}</Text>
            )}
          </If>
        </View>
        <View class="flex-row items-center gap-1.5">
          <View class="min-w-0 shrink flex-row items-center gap-1">
            <View class={`size-1.5 shrink-0 rounded-full ${status().dot}`} />
            <Text
              style={{ numberOfLines: 1 }}
              class="min-w-0 shrink truncate text-(length:--type-xs) text-muted-foreground"
              tooltip={props.showTrackerStatusDetails ? <Tooltip label={statusText()} /> : undefined}
            >
              {statusText()}
            </Text>
          </View>
          <If when={props.tracker.fallbackActive} else={(
            <If when={isWristBone(props.tracker.assignedBone) && handSlotClass(props.tracker) === "physical"}>
              <Badge label={props.t("onboarding-assign_trackers-role-fallback")} class="min-h-5 shrink-0 px-1.5 py-0" />
            </If>
          )}>
            <Badge status="warning" label={props.t("tracker-status-fallback")} class="min-h-5 shrink-0 px-1.5 py-0" />
          </If>
        </View>
      </View>
    </View>
  );
}

/**
 * Compact Home card matching upstream `TrackerCard` (`TrackerSmol`): displays only
 * low-rate status/battery/signal/Stay Aligned indicators so stationary IMU float noise
 * never triggers full-window text layout & Direct2D redraws.
 */
export function TrackerCard(props: TrackerCardProps) {
  const tracker = () => props.store.tracker(props.trackerKey);
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const warning = () => props.warning?.();
  const glow = computed(() => trackerGlowStyle(props.velocity?.() ?? 0));
  const warmup = computed(() => warmupBadgeInfo(tracker()?.warmupState, props.store.t));

  return (
    <If when={tracker()}>
      {(row) => (
        <Button
          testID={`tracker-card-${props.trackerKey}`}
          role="link"
          variant="card"
          class={`min-h-16 flex-1 flex-col items-stretch gap-1.5 rounded-lg border px-3 py-2.5 ${
            warning() ? "border-warning/80" : "border-transparent"
          } ${trackerGlowMotion}`}
          style={glow()}
          tooltip={warning()
            ? <Tooltip label={props.store.t(warning()!.labelKey)} />
            : warmup()
              ? <Tooltip label={warmup()!.detail} />
              : undefined}
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class="flex-row items-center gap-2">
            <TrackerIdentityCell
              tracker={row()} details={details()} warning={warning()} t={props.store.t} locale={props.store.locale()}
              showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
            />
            <Icon name="chevron-right" tone="muted-foreground" />
          </View>
          <If when={row().batteryPct != null || row().batteryVolts != null || row().rssiDbm != null || row().pingMs != null || row().continuousCalibrationYawDeg != null || row().continuousCalibrationLocked || warmup() !== null || (props.showPairingId && details()?.pairingId != null)}>
            <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
              <If when={props.showPairingId && details()?.pairingId != null}>
                <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                  {`#${details()!.pairingId}`}
                </Text>
              </If>
              <If when={row().batteryPct != null || row().batteryVolts != null}>
                <View class="flex-row items-center gap-1.5">
                  <Icon name={batteryIcon(row())} size={18} tone={batteryTone(row())} />
                  <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {[
                      (!isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs)) || trackerBatteryPercent(row()),
                      !isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs) ? trackerBatteryPercent(row()) : null,
                      props.showBatteryVoltage !== false && row().batteryVolts != null ? `${row().batteryVolts?.toFixed(2)}V` : null,
                    ].filter(Boolean).join(" · ") || `${row().batteryVolts?.toFixed(2)}V`}
                  </Text>
                </View>
              </If>
              <If when={row().rssiDbm != null || row().pingMs != null}>
                <View class="flex-row items-center gap-1.5">
                  <Icon name={signalIcon(row())} size={18} tone={signalTone(row())} />
                  <If when={props.showNumericSignal !== false}>
                    <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {[
                        row().rssiDbm == null ? null : `${row().rssiDbm} dBm`,
                        row().pingMs == null ? null : `${row().pingMs} ms`,
                      ].filter(Boolean).join(" · ")}
                    </Text>
                  </If>
                </View>
              </If>
              <If when={row().continuousCalibrationYawDeg != null || row().continuousCalibrationLocked}>
                <View class="flex-row items-center gap-1">
                  <If when={props.store.continuousCalibrationBypassed?.() && row().continuousCalibrationYawDeg != null}>
                    <View
                      class="size-1.5 shrink-0 rounded-full bg-warning"
                      accessibilityLabel={props.store.t("tracker-continuous_calibration-bypassed")}
                    />
                  </If>
                  <If when={!props.store.continuousCalibrationBypassed?.() && row().continuousCalibrationLocked}>
                    <Icon
                      name="lock"
                      size={13}
                      tone="lock"
                      accessibilityLabel={props.store.t("tracker-continuous_calibration-locked")}
                    />
                  </If>
                  <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {formatHeadingDegrees(row().continuousCalibrationYawDeg ?? 0, props.store.locale())}
                  </Text>
                </View>
              </If>
              <If when={warmup()}>
                {(info) => (
                  <View testID={`tracker-card-warmup-${props.trackerKey}`} class="flex-row items-center gap-1">
                    <View class={`size-1.5 shrink-0 rounded-full ${info().dot}`} />
                    <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) text-muted-foreground">
                      {info().short}
                    </Text>
                  </View>
                )}
              </If>
            </View>
          </If>
        </Button>
      )}
    </If>
  );
}
