import { cleanup, computed, effect, Image, linkedSignal, signal, Text, token, View } from "nsh";
import type { DangoFbtPluginUi } from "./dango-plugin-ui";
import type {
  GyroMode,
  PluginDevToolsController,
  VqfChartPoint,
  VqfDrift,
  VqfParams,
  VqfReplaySnapshot,
  VqfSettings,
} from "./host";
import type { DevToolPanelProps } from "./DevToolsTab";
import { typeSmStyle, warningSmStyle, type DevToolsWorkspaceState } from "./state";

const defaults = new WeakMap<PluginDevToolsController, VqfSettings>();
const yaml = [{ name: "YAML", extensions: ["yaml", "yml"] }];
const groups = [
  { label: "devices-dev-vqf-time", keys: ["tauAcc", "tauMag"] },
  { label: "devices-dev-vqf-bias", keys: ["motionBiasEstEnabled", "restBiasEstEnabled", "biasClip", "biasSigmaInit",
    "biasForgettingTime", "biasSigmaMotion", "biasSigmaRest", "biasVerticalForgettingFactor"] },
  { label: "devices-dev-vqf-rest", keys: ["restMinT", "restFilterTau", "restThGyr", "restThAcc"] },
  { label: "devices-dev-vqf-magnetic", keys: ["magDistRejectionEnabled", "magCurrentTau", "magRefTau", "magNormTh",
    "magDipTh", "magNewTime", "magNewFirstTime", "magNewMinGyr", "magMinUndisturbedTime", "magMaxRejectionTime", "magRejectionFactor"] },
] as const satisfies readonly { label: string; keys: readonly (keyof VqfParams)[] }[];
const paramUnits: Partial<Record<keyof VqfParams, string>> = {
  tauAcc: "s", tauMag: "s", biasForgettingTime: "s", restMinT: "s", restFilterTau: "s",
  magCurrentTau: "s", magRefTau: "s", magNewTime: "s", magNewFirstTime: "s",
  magMinUndisturbedTime: "s", magMaxRejectionTime: "s",
  biasClip: "°/s", biasSigmaInit: "°/s", biasSigmaMotion: "°/s", biasSigmaRest: "°/s",
  restThGyr: "°/s", magNewMinGyr: "°/s", restThAcc: "m/s²", magDipTh: "°",
};
const options = [
  { key: "accel", label: "devices-dev-vqf-accel" },
  { key: "mag", label: "devices-dev-vqf-mag" },
  { key: "useMag", label: "devices-dev-vqf-use-mag" },
  { key: "mode9d", label: "devices-dev-vqf-mode9d" },
] as const;
const charts = [
  [{ value: "eulerDeg", label: "devices-dev-vqf-euler", unit: "°" }],
  [{ value: "biasDegS", label: "devices-dev-vqf-gyro-bias", unit: "°/s" }],
  [
    { value: "temperatureC", label: "devices-dev-vqf-temperature", unit: "°C" },
    { value: "magneticNormGauss", label: "devices-dev-vqf-norm", unit: "G" },
  ],
  [
    { value: "headingDifferenceDeg", label: "devices-dev-vqf-heading", unit: "°" },
    { value: "linearAccelMagnitudeG", label: "devices-dev-vqf-linear", unit: "g" },
  ],
] as const;
type Metric = typeof charts[number][number];
const axes = ["primary", "special", "warning-text"] as const;
const row = "min-w-0 flex-row flex-wrap items-center gap-2";
const reading = "text-foreground font-mono tabular-nums";

function sameVqfParams(a: VqfParams, b: VqfParams): boolean {
  if (a === b) return true;
  return a.tauAcc === b.tauAcc
    && a.tauMag === b.tauMag
    && a.biasClip === b.biasClip
    && a.biasSigmaInit === b.biasSigmaInit
    && a.biasForgettingTime === b.biasForgettingTime
    && a.biasSigmaMotion === b.biasSigmaMotion
    && a.biasSigmaRest === b.biasSigmaRest
    && a.biasVerticalForgettingFactor === b.biasVerticalForgettingFactor
    && a.restMinT === b.restMinT
    && a.restFilterTau === b.restFilterTau
    && a.restThGyr === b.restThGyr
    && a.restThAcc === b.restThAcc
    && a.magCurrentTau === b.magCurrentTau
    && a.magRefTau === b.magRefTau
    && a.magNormTh === b.magNormTh
    && a.magDipTh === b.magDipTh
    && a.magNewTime === b.magNewTime
    && a.magNewFirstTime === b.magNewFirstTime
    && a.magNewMinGyr === b.magNewMinGyr
    && a.magMinUndisturbedTime === b.magMinUndisturbedTime
    && a.magMaxRejectionTime === b.magMaxRejectionTime
    && a.magRejectionFactor === b.magRejectionFactor
    && a.motionBiasEstEnabled === b.motionBiasEstEnabled
    && a.restBiasEstEnabled === b.restBiasEstEnabled
    && a.magDistRejectionEnabled === b.magDistRejectionEnabled;
}

function sameVqfSettings(a: VqfSettings, b: VqfSettings): boolean {
  if (a === b) return true;
  return a.accel === b.accel
    && a.mag === b.mag
    && a.gyroMode === b.gyroMode
    && a.useMag === b.useMag
    && a.mode9d === b.mode9d
    && a.rawRateHz === b.rawRateHz
    && a.gyroRateHz === b.gyroRateHz
    && a.accelRateHz === b.accelRateHz
    && a.magRateHz === b.magRateHz
    && a.preset.name === b.preset.name
    && sameVqfParams(a.preset.params, b.preset.params);
}

function sameVqfReplay(a: VqfReplaySnapshot | null, b: VqfReplaySnapshot | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.generation === b.generation
    && a.loading === b.loading
    && a.computing === b.computing
    && a.progressPermille === b.progressPermille
    && a.error === b.error
    && a.activeTrack === b.activeTrack
    && a.frames === b.frames
    && a.segments === b.segments
    && a.durationS === b.durationS
    && a.profile === b.profile
    && a.effectiveGyroMode === b.effectiveGyroMode
    && a.effectiveAccel === b.effectiveAccel
    && a.effectiveMag === b.effectiveMag
    && a.has9d === b.has9d
    && a.autoAbError === b.autoAbError
    && a.exporting === b.exporting
    && a.exportError === b.exportError
    && a.tracks.length === b.tracks.length
    && a.warnings.length === b.warnings.length
    && sameVqfSettings(a.settings, b.settings);
}

function sameVqfDrift(a: VqfDrift | null, b: VqfDrift | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.a === b.a
    && a.b === b.b
    && a.durationS === b.durationS
    && a.continuous === b.continuous
    && a.drift6Deg === b.drift6Deg
    && a.drift9Deg === b.drift9Deg
    && a.rate6DegMin === b.rate6DegMin
    && a.rate9DegMin === b.rate9DegMin;
}

function plot(points: readonly VqfChartPoint[], metric: Metric, drift: VqfDrift | null) {
  const values = (p: VqfChartPoint, axis: number) => {
    const sample = p[metric.value];
    return typeof sample === "number" ? sample : sample?.[axis];
  };
  const channels = metric.value === "eulerDeg" || metric.value === "biasDegS" ? 3 : 1;
  let min = Infinity, max = -Infinity;
  for (const p of points) {
    for (let axis = 0; axis < channels; axis++) {
      const v = values(p, axis);
      if (v !== undefined) {
        min = Math.min(min, v);
        max = Math.max(max, v);
      }
    }
  }
  if (!Number.isFinite(min)) return null;
  const last = points[points.length - 1]!.frame;
  const x = (frame: number) => last ? Math.round(1000 * frame / last) : 500;
  const y = (v: number) => min === max ? 110 : 200 - Math.round(180 * (v - min) / (max - min));
  const svg = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="-4 0 1008 220" preserveAspectRatio="none">'];
  svg.push(`<path d="M0 20H1000M0 110H1000M0 200H1000" stroke="${token("border")}"/>`);
  for (const state of ["rest", "magDisturbed"] as const) {
    let bands = "";
    for (let i = 0; i < points.length; i++) {
      const start = points[i]!;
      if (!start[state]) continue;
      while (points[i + 1]?.[state] && points[i + 1]!.segment === start.segment) i++;
      bands += `M${x(start.frame)} 0H${Math.max(x(start.frame) + 2, x(points[i]!.frame))}V220H${x(start.frame)}Z`;
    }
    if (bands) svg.push(`<path d="${bands}" fill="${token(state === "rest" ? "success" : "destructive")}" fill-opacity="0.16"/>`);
  }
  for (let axis = 0; axis < channels; axis++) {
    let path = "", previous: number | undefined, segment = -1;
    for (const p of points) {
      const v = values(p, axis);
      if (v !== undefined) {
        const gap = previous === undefined || segment !== p.segment || (metric.unit === "°" && Math.abs(v - previous) > 180);
        path += `${gap ? "M" : "L"}${x(p.frame)} ${y(v)}${gap ? "h0" : ""}`;
      }
      previous = v;
      segment = p.segment;
    }
    svg.push(`<path d="${path}" stroke="${token(axes[axis]!)}" stroke-width="2.5" stroke-linecap="round" fill="none"/>`);
  }
  if (drift) {
    const a = x(drift.a), b = x(drift.b);
    svg.push(`<path d="M${a} 0V220M${b} 0V220" stroke="${token("foreground")}" stroke-width="2" stroke-dasharray="6 4"/>`,
      `<path d="M${a - 4} 0h8l-4 12ZM${b - 4} 220h8l-4 -12Z" fill="${token("foreground")}"/>`);
  }
  svg.push("</svg>");
  return { src: `data:image/svg+xml,${encodeURIComponent(svg.join(""))}`, min, max };
}

function measure(value: number | null, unit: string) {
  return value === null ? "—" : `${value.toFixed(3)} ${unit}`;
}

function readVqfDraft(controller: PluginDevToolsController, workspace: DevToolsWorkspaceState): VqfSettings | null {
  return typeof controller.vqfDraft === "function" ? controller.vqfDraft() : workspace.vqfDraft();
}

function writeVqfDraft(
  controller: PluginDevToolsController,
  workspace: DevToolsWorkspaceState,
  value: VqfSettings | null,
): void {
  if (typeof controller.setVqfDraft === "function") {
    controller.setVqfDraft(value);
  } else {
    workspace.vqfDraft.set(value);
  }
}

function readVqfEmptyParam(
  controller: PluginDevToolsController,
  workspace: DevToolsWorkspaceState,
): keyof VqfParams | null {
  return typeof controller.vqfEmptyParam === "function" ? controller.vqfEmptyParam() : workspace.vqfEmptyParam();
}

function writeVqfEmptyParam(
  controller: PluginDevToolsController,
  workspace: DevToolsWorkspaceState,
  value: keyof VqfParams | null,
): void {
  if (typeof controller.setVqfEmptyParam === "function") {
    controller.setVqfEmptyParam(value);
  } else {
    workspace.vqfEmptyParam.set(value);
  }
}

function sameOptionalVqfSettings(a: VqfSettings | null, b: VqfSettings | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return sameVqfSettings(a, b);
}

function isVqfLoadPending(controller: PluginDevToolsController): boolean {
  return typeof controller.vqfLoadPending === "function" && controller.vqfLoadPending();
}

export async function loadRecording(
  controller: PluginDevToolsController,
  workspace: DevToolsWorkspaceState,
  ui: Pick<DangoFbtPluginUi, "AlertDialog">,
  t: DevToolPanelProps["t"],
  path: string,
  mounted: () => boolean,
) {
  if (controller.vqfExporting() || isVqfLoadPending(controller)) return false;
  const draft = readVqfDraft(controller, workspace);
  if (draft) {
    const result = await ui.AlertDialog.show({
      title: t("devices-dev-vqf-unsaved"),
      description: t("devices-dev-vqf-replace"),
      actions: [
        { id: "cancel", label: t("devices-dev-raw-cancel"), role: "cancel" },
        { id: "discard", label: t("devices-dev-vqf-discard-load"), role: "destructive" },
      ],
      closeOnEscape: true,
    });
    if (!mounted() || result.action !== "discard" || controller.vqfExporting() || isVqfLoadPending(controller)) return false;
  }
  const next = await controller.loadVqfRecording(path);
  if (!sameVqfReplay(next, controller.vqfReplay())) return false;
  if (!next.loading && !next.error && next.frames > 0) {
    defaults.set(controller, next.settings);
    if (typeof controller.setVqfDraft !== "function" && sameOptionalVqfSettings(readVqfDraft(controller, workspace), draft)) {
      writeVqfEmptyParam(controller, workspace, null);
      writeVqfDraft(controller, workspace, null);
    }
  }
  return true;
}

export function VqfReplayPanel(props: DevToolPanelProps & { workspaceState: DevToolsWorkspaceState }) {
  const { Accordion, AccordionItem, Badge, Button, Card, CardDescription, CardTitle, Checkbox, NumberInput, Progress, Select } = props.ui;
  const replay = () => props.controller.vqfReplay();
  const loadPending = () => isVqfLoadPending(props.controller);
  const ready = () => !loadPending() && !replay()?.loading && !replay()?.computing && (replay()?.frames ?? 0) > 0;
  const working = () => Boolean(loadPending() || replay()?.loading || replay()?.computing || props.controller.vqfExporting());
  const pending = signal(false);
  const failedPoll = signal(false);
  const locked = () => pending() || working();
  const error = signal("");
  const saved = signal("");
  const chartKey = computed(() => {
    const snapshot = replay();
    return snapshot && ready() ? `${snapshot.generation}:${snapshot.activeTrack}:${snapshot.settings.mode9d}` : "";
  });
  const chartError = linkedSignal<string | null>(() => { chartKey(); return null; });
  const draft = () => readVqfDraft(props.controller, props.workspaceState);
  const setDraft = (value: VqfSettings | null) => writeVqfDraft(props.controller, props.workspaceState, value);
  const emptyParam = () => readVqfEmptyParam(props.controller, props.workspaceState);
  const setEmptyParam = (value: keyof VqfParams | null) => writeVqfEmptyParam(props.controller, props.workspaceState, value);
  const initialSettings = () =>
    (typeof props.controller.vqfInitialSettings === "function" ? props.controller.vqfInitialSettings() : null)
    ?? defaults.get(props.controller)
    ?? replay()?.settings
    ?? null;
  const dirty = () => draft() !== null;
  const settings = () => draft() ?? replay()!.settings;
  const expanded = signal<string[]>([]);
  const selectedChart = signal<typeof charts[number]>(charts[0]);
  const traces = (): readonly Metric[] => selectedChart();
  const metricTitle = (metric: Metric) => `${props.t(metric.label)} (${metric.unit})`;
  const metricItems = computed(() => charts.map(series => ({
    value: series[0].value, title: series.map(metricTitle).join(" + "),
  })));
  const gyroItems = computed(() => [
    { value: "none", title: props.t("devices-dev-vqf-none") },
    { value: "bias", title: props.t("devices-dev-vqf-offset") },
    { value: "thermal", title: props.t("devices-dev-vqf-thermal") },
  ]);
  const tracks = computed(() => (replay()?.tracks ?? []).map((track, index) => ({
    value: String(index), disabled: !track.samples,
    title: `${track.receiver} #${track.slot}${track.rfAddress ? ` · ${track.rfAddress}` : ""}`,
    details: `${props.t("devices-dev-vqf-samples", { count: track.samples })} · RAW/ACC/MAG ${track.rawRateHz ?? "—"}/${track.accelRateHz ?? "—"}/${track.magRateHz ?? "—"} Hz`,
  })));
  const a = signal<number | null>(null);
  const b = signal<number | null>(null);
  const validInterval = computed(() => [a(), b()].every(frame =>
    frame !== null && Number.isInteger(frame) && frame >= 0 && frame < (replay()?.frames ?? 0)));
  let mounted = true;
  let fetched = "";
  let exporting = "";
  cleanup(() => { mounted = false; });

  async function run(action: () => Promise<unknown>) {
    if (pending() || !mounted) return;
    pending.set(true);
    error.set("");
    saved.set("");
    try {
      await action();
    } catch (cause) {
      if (mounted) error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      if (mounted) pending.set(false);
    }
  }

  async function drift(...interval: [] | [number, number]) {
    const result = await props.controller.vqfDrift(...interval);
    if (mounted && sameVqfDrift(result, props.controller.drift())) {
      a.set(result.a);
      b.set(result.b);
    }
  }

  async function poll() {
    try {
      const next = await props.controller.pollVqfReplay();
      if (!mounted) return;
      failedPoll.set(false);
      if (exporting && !next.exporting) {
        if (!next.exportError) saved.set(exporting);
        exporting = "";
      }
    } catch (cause) {
      if (mounted) failedPoll.set(true);
      throw cause;
    }
  }

  effect(() => {
    const snapshot = replay();
    if (!snapshot || pending()) return;
    if (!defaults.has(props.controller) && !snapshot.loading && !snapshot.error && snapshot.frames > 0) {
      defaults.set(props.controller, snapshot.settings);
    }
    const key = chartKey();
    if (!key) fetched = "";
    if (key && key !== fetched && chartError() === null) {
      const initial = setTimeout(() => {
        const result = props.controller.drift();
        a.set(result?.a ?? 0);
        b.set(result?.b ?? snapshot.frames - 1);
        const needChart = !props.controller.chartPoints().length;
        const needDrift = !result && !snapshot.autoAbError;
        if (!needChart && !needDrift) {
          fetched = key;
          return;
        }
        void run(async () => {
          const [points, interval] = await Promise.allSettled([needChart && props.controller.vqfChartPoints(512), needDrift && drift()]);
          if (!mounted) return;
          if (points.status === "rejected") {
            if (key === chartKey()) chartError.set(points.reason instanceof Error ? points.reason.message : String(points.reason));
          } else {
            fetched = key;
          }
          if (interval.status === "rejected") throw interval.reason;
        });
      }, 0);
      cleanup(() => clearTimeout(initial));
    }
    if (!(snapshot.loading || snapshot.computing || snapshot.exporting) || failedPoll()) return;
    const timer = setTimeout(() => void run(poll), 200);
    return () => clearTimeout(timer);
  });

  function discard() {
    setEmptyParam(null);
    setDraft(null);
  }

  async function load() {
    const title = props.t("devices-dev-vqf-load");
    const path = await props.pickOpenFile(title, [{ name: title, extensions: ["slimecap", "csv", "zip"] }]);
    if (!path || !mounted) return;
    const loaded = await loadRecording(props.controller, props.workspaceState, props.ui, props.t, path, () => mounted);
    if (!loaded || !mounted) return;
    fetched = "";
    exporting = "";
    chartError.set(null);
    failedPoll.set(false);
  }

  async function transfer(action: "import" | "preset" | "zip") {
    if (action === "import") {
      const path = await props.pickOpenFile(props.t("devices-dev-vqf-import"), yaml);
      if (path && mounted) await props.controller.importVqfPreset(path);
      return;
    }
    const path = action === "zip"
      ? await props.pickSaveFile(props.t("devices-dev-vqf-zip"), "recording.zip", [{ name: "ZIP", extensions: ["zip"] }])
      : await props.pickSaveFile(props.t("devices-dev-vqf-preset"), "vqf.yaml", yaml);
    if (!path || !mounted) return;
    if (action === "zip") {
      await props.controller.exportVqfZip(path);
      if (!mounted) return;
      exporting = path;
      await poll();
    } else {
      await props.controller.exportVqfPreset(path);
      if (mounted) saved.set(path);
    }
  }

  function editParam(key: keyof VqfParams, value: number | boolean) {
    const current = settings();
    setDraft({ ...current, preset: { name: "Custom", params: { ...current.preset.params, [key]: value } } });
  }

  async function apply(value: VqfSettings) {
    const submitted = draft();
    const next = await props.controller.updateVqfSettings(value);
    if (sameVqfReplay(next, replay()) && sameOptionalVqfSettings(submitted, draft())) discard();
  }

  return (
    <View class="min-w-0 gap-4">
      <Card>
        <View class={row}>
          <Button size="sm" icon="folder" variant="primary" testID="dev-vqf-load" label={props.t("devices-dev-vqf-load")}
            disabled={pending() || props.controller.vqfExporting() || (working() && !failedPoll())} onPress={() => void run(load)} />
          <Button size="sm" icon="download" testID="dev-vqf-zip" label={props.t("devices-dev-vqf-zip")}
            disabled={locked() || !replay()?.tracks.length} onPress={() => void run(() => transfer("zip"))} />
          <If when={!replay()}><CardDescription>.slimecap · .csv · .zip</CardDescription></If>
          <If when={failedPoll()}>
            <Button size="sm" icon="refresh-cw" label={props.t("devices-dev-vqf-retry")} disabled={pending()} onPress={() => void run(poll)} />
          </If>
        </View>
        <If when={error() || replay()?.error || replay()?.exportError}>
          <Text accessibilityLiveRegion="polite" class="text-destructive" style={typeSmStyle()}>{error() || replay()?.error || replay()?.exportError}</Text>
        </If>
        <If when={saved()}><CardDescription accessibilityLiveRegion="polite">{props.t("devices-dev-vqf-saved", { path: saved() })}</CardDescription></If>
        <If when={working() && !failedPoll()}>
          <Progress value={replay()?.computing ? replay()!.progressPermille / 10 : undefined}>
            <Text>{(loadPending() || replay()?.loading) ? props.t("devices-dev-vqf-loading") : props.controller.vqfExporting() ? props.t("devices-dev-vqf-exporting") : props.t("devices-dev-vqf-computing")}</Text>
          </Progress>
        </If>
        <If when={replay()?.tracks.length}>
          <View class="min-w-0 gap-2">
            <CardDescription>{props.t("devices-dev-vqf-track")}</CardDescription>
            <Select size="sm" testID="dev-vqf-track" accessibilityLabel={props.t("devices-dev-vqf-track")}
              items={tracks()} value={String(replay()?.activeTrack)} disabled={locked()}
              onChange={({ value }) => { if (value !== null) void run(() => props.controller.selectVqfTrack(Number(value))); }} />
            <If when={tracks()[replay()?.activeTrack ?? -1]}>
              {track => <View selectable><CardDescription>{track().details}</CardDescription></View>}
            </If>
            <Each of={replay()?.warnings ?? []}>
              {warning => <Text style={warningSmStyle()}>{warning()}</Text>}
            </Each>
          </View>
        </If>
      </Card>
      <If when={replay()?.tracks.length}>
        <If when={ready()}>
          <Card>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <View selectable class="min-w-0">
                <CardDescription>{props.t("devices-dev-vqf-frames", { frames: replay()!.frames, segments: replay()!.segments })} · {replay()!.durationS.toFixed(2)} s</CardDescription>
              </View>
              <Select size="sm" class="w-96 max-w-full" testID="dev-vqf-metric" accessibilityLabel={props.t("devices-dev-vqf-metric")}
                value={selectedChart()[0].value} items={metricItems()} onChange={({ value }) => {
                  const selected = charts.find(series => series[0].value === value);
                  if (selected) selectedChart.set(selected);
                }} />
            </View>
            <If when={chartError()}>
              <View class={row}>
                <Text accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-destructive" style={typeSmStyle()}>{chartError()}</Text>
                <Button size="sm" testID="dev-vqf-chart-retry" icon="refresh-cw" label={props.t("devices-dev-vqf-retry")}
                  disabled={pending()} onPress={() => chartError.set(null)} />
              </View>
            </If>
            <View class="gap-2">
              <View class="min-w-0 flex-row flex-wrap items-center gap-x-5 gap-y-2">
                <If when={traces().length === 1}>
                  <View class={row}>
                    <CardDescription>{props.t("devices-dev-vqf-legend-lines")}</CardDescription>
                    <Each of={axes}>
                      {(color, index) => (
                        <View class="flex-row items-center gap-1">
                          <View class="w-3 h-0.5" style={{ backgroundColor: token(color()) }} />
                          <Text class="text-foreground" style={typeSmStyle()}>
                            {selectedChart()[0].value === "biasDegS" ? ["X", "Y", "Z"][index()] : props.t(["devices-dev-vqf-roll", "devices-dev-vqf-pitch", "devices-dev-vqf-yaw"][index()]!)}
                          </Text>
                        </View>
                      )}
                    </Each>
                  </View>
                </If>
                <View class={row}>
                  <CardDescription>{props.t("devices-dev-vqf-legend-bands")}</CardDescription>
                  <View class="flex-row items-center gap-1">
                    <View class="size-3" style={{ backgroundColor: token("success"), opacity: 0.3 }} />
                    <Text class="text-foreground" style={typeSmStyle()}>{props.t("devices-dev-vqf-still")}</Text>
                  </View>
                  <View class="flex-row items-center gap-1">
                    <View class="size-3 bg-destructive/30" />
                    <Text class="text-foreground" style={typeSmStyle()}>{props.t("devices-dev-vqf-disturbed")}</Text>
                  </View>
                </View>
              </View>
              <Each of={traces()} key={metric => metric.value}>
                {metric => {
                  const chart = computed(() => plot(props.controller.chartPoints(), metric(), props.controller.drift()));
                  return (
                    <View class="gap-1">
                      <If when={traces().length > 1}><CardDescription>{metricTitle(metric())}</CardDescription></If>
                      <If when={chart()} else={<CardDescription>{props.t("devices-dev-vqf-unavailable")}</CardDescription>}>
                        {graph => (
                          <View class="flex-row gap-2">
                            <View class="w-20 shrink-0 items-end justify-between py-2">
                              <Text class={reading} style={typeSmStyle()}>{Number(graph().max.toPrecision(4))}</Text>
                              <Text class={reading} style={typeSmStyle()}>{Number(graph().min.toPrecision(4))}</Text>
                            </View>
                            <Image role="image" accessible accessibilityLabel={metricTitle(metric())}
                              class={traces().length > 1 ? "min-w-0 flex-1 h-28" : "min-w-0 flex-1 h-44"}
                              style={{ objectFit: "fill" }} src={graph().src} />
                          </View>
                        )}
                      </If>
                    </View>
                  );
                }}
              </Each>
              <View class="ml-22 flex-row justify-between">
                <Text class={reading} style={typeSmStyle()}>#0</Text>
                <Text class={reading} style={typeSmStyle()}>#{replay()!.frames - 1}</Text>
              </View>
            </View>
            <View class={row}>
              <Button size="sm" testID="dev-vqf-auto" label={props.t("devices-dev-vqf-auto")} disabled={locked()}
                onPress={() => void run(() => drift())} />
              <Each of={[a, b]}>
                {(frame, index) => (
                  <View class="flex-row items-center gap-1">
                    <Text class={reading} style={typeSmStyle()}>{props.t(index() ? "devices-dev-vqf-frame-b" : "devices-dev-vqf-frame-a")}</Text>
                    <NumberInput size="sm" class="w-40" testID={index() ? "dev-vqf-b" : "dev-vqf-a"}
                      accessibilityLabel={props.t(index() ? "devices-dev-vqf-frame-b" : "devices-dev-vqf-frame-a")}
                      min={0} max={replay()!.frames - 1} value={frame()()} disabled={locked()} onChange={({ value }) => frame().set(value)} />
                  </View>
                )}
              </Each>
              <Button size="sm" testID="dev-vqf-drift" label={props.t("devices-dev-vqf-drift")}
                disabled={locked() || !validInterval()} onPress={() => void run(() => drift(a()!, b()!))} />
            </View>
            <If when={props.controller.drift()} else={<CardDescription>{replay()?.autoAbError}</CardDescription>}>
              {result => (
                <View selectable class="min-w-0 gap-2">
                  <View class={row}>
                    <Text class={reading} style={typeSmStyle()}>{props.t("devices-dev-vqf-frame-a")} {result().a} – {props.t("devices-dev-vqf-frame-b")} {result().b} · {result().durationS.toFixed(3)} s</Text>
                    <Badge status={result().continuous ? "ok" : "warning"} label={result().continuous ? props.t("devices-dev-vqf-continuous") : props.t("devices-dev-vqf-gap")} />
                  </View>
                  <Text class={reading} style={typeSmStyle()}>6D   {measure(result().drift6Deg, "°")}   {measure(result().rate6DegMin, "°/min")}</Text>
                  <Text class={reading} style={typeSmStyle()}>9D   {measure(result().drift9Deg, "°")}   {measure(result().rate9DegMin, "°/min")}</Text>
                </View>
              )}
            </If>
          </Card>
        </If>
        <Card>
          <View class={row}>
            <CardTitle>{props.t("devices-dev-vqf-settings")}</CardTitle>
            <If when={dirty()}><Badge status="warning" label={props.t("devices-dev-vqf-unsaved")} /></If>
            <Button size="sm" testID="dev-vqf-import" label={props.t("devices-dev-vqf-import")} disabled={locked() || dirty()} onPress={() => void run(() => transfer("import"))} />
            <Button size="sm" testID="dev-vqf-preset" label={props.t("devices-dev-vqf-preset")} disabled={locked() || dirty()} onPress={() => void run(() => transfer("preset"))} />
          </View>
          <If when={dirty()}>
            <CardDescription accessibilityLiveRegion="polite">{props.t("devices-dev-vqf-yaml-dirty-hint")}</CardDescription>
          </If>
          <If when={ready()}>
            <View selectable class={row}>
              <CardDescription>{props.t("devices-dev-vqf-effective")} {replay()?.profile}</CardDescription>
              <Badge label={`${props.t("devices-dev-vqf-gyro")}: ${replay()?.effectiveGyroMode ?? "—"}`} />
              <Badge label={`${props.t("devices-dev-vqf-accel")}: ${props.t(replay()?.effectiveAccel ? "devices-dev-vqf-on" : "devices-dev-vqf-off")}`} />
              <Badge label={`${props.t("devices-dev-vqf-mag")}: ${props.t(replay()?.effectiveMag ? "devices-dev-vqf-on" : "devices-dev-vqf-off")}`} />
              <Badge label={replay()?.has9d ? "6D + 9D" : "6D"} />
            </View>
          </If>
          <View class={row}>
            <Text class="text-foreground" style={typeSmStyle()}>{props.t("devices-dev-vqf-gyro")}</Text>
            <Select size="sm" class="w-52 max-w-full" testID="dev-vqf-gyroMode" accessibilityLabel={props.t("devices-dev-vqf-gyro")}
              value={settings().gyroMode} items={gyroItems()} disabled={locked()}
              onChange={({ value }) => { if (value) setDraft({ ...settings(), gyroMode: value as GyroMode }); }} />
          </View>
          <View class={row}>
            <Each of={options}>
              {option => <Checkbox size="sm" testID={`dev-vqf-${option().key}`} label={props.t(option().label)} checked={settings()[option().key]}
                disabled={locked()} onChange={({ checked }) => setDraft({ ...settings(), [option().key]: checked })} />}
            </Each>
          </View>
          <Accordion multiple value={expanded()} onChange={({ value }) => expanded.set(value)}>
            <Each of={groups}>
              {group => (
                <AccordionItem value={group().label} label={props.t(group().label)}>
                  <Each of={group().keys}>
                    {key => {
                      const value = () => settings().preset.params[key()];
                      const label = computed(() => {
                        const unit = paramUnits[key()];
                        return unit ? `${key()} (${unit})` : key();
                      });
                      return (
                        <If when={typeof value() === "boolean"} else={
                          <View class="flex-row flex-wrap items-center justify-between gap-2">
                            <Text class={reading} style={typeSmStyle()}>{label()}</Text>
                            <NumberInput size="sm" class="w-48 max-w-full" testID={`dev-vqf-${key()}`} accessibilityLabel={label()}
                              disabled={locked()} value={emptyParam() === key() ? null : Number(value())} step={key() === "biasVerticalForgettingFactor" ? 0.0001 : 0.01}
                              onBlur={() => setEmptyParam(null)} onChange={event => {
                                setEmptyParam(event.value === null ? key() : null);
                                if (event.value !== null) editParam(key(), event.value);
                              }} />
                          </View>
                        }>
                          <Checkbox size="sm" testID={`dev-vqf-${key()}`} label={key()} disabled={locked()} checked={Boolean(value())}
                            onChange={({ checked }) => editParam(key(), checked)} />
                        </If>
                      );
                    }}
                  </Each>
                </AccordionItem>
              )}
            </Each>
          </Accordion>
          <View class={row}>
            <Button size="sm" variant="primary" testID="dev-vqf-apply" label={props.t("devices-dev-vqf-apply")} disabled={locked() || !dirty()}
              onPress={() => void run(() => apply(settings()))} />
            <If when={dirty()}>
              <Button size="sm" testID="dev-vqf-discard" label={props.t("devices-dev-vqf-discard")} disabled={locked()} onPress={discard} />
            </If>
            <Button size="sm" testID="dev-vqf-reset" label={props.t("devices-dev-vqf-reset")} disabled={locked() || !initialSettings()}
              onPress={() => {
                const target = initialSettings();
                if (target) void run(() => apply(target));
              }} />
          </View>
        </Card>
      </If>
    </View>
  );
}
