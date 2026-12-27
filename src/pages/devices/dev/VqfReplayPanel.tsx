import { cleanup, computed, effect, Image, linkedSignal, signal, Text, token, View } from "nsh";
import type { DevToolsController, GyroMode, VqfChartPoint, VqfDrift, VqfParams, VqfSettings } from "../../../store/devTools";
import { Accordion, AccordionItem, AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Checkbox, NumberInput, Progress, Select } from "../../../ui";
import type { DevToolsWorkspaceState } from "../workspaceState";
import type { DevToolPanelProps } from "./DevToolsTab";

const defaults = new WeakMap<DevToolsController, VqfSettings>();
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
const reading = "text-(length:--type-sm) text-foreground font-mono tabular-nums";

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

export async function loadRecording(controller: DevToolsController, workspace: DevToolsWorkspaceState,
  t: DevToolPanelProps["t"], path: string, mounted: () => boolean) {
  if (controller.vqfExporting()) return false;
  const draft = workspace.vqfDraft();
  if (draft) {
    const result = await AlertDialog.show({
      title: t("devices-dev-vqf-unsaved"),
      description: t("devices-dev-vqf-replace"),
      actions: [
        { id: "cancel", label: t("devices-dev-raw-cancel"), role: "cancel" },
        { id: "discard", label: t("devices-dev-vqf-discard-load"), role: "destructive" },
      ],
      closeOnEscape: true,
    });
    if (!mounted() || result.action !== "discard" || controller.vqfExporting()) return false;
  }
  const next = await controller.loadVqfRecording(path);
  if (next !== controller.vqfReplay()) return false;
  defaults.set(controller, next.settings);
  if (workspace.vqfDraft() === draft) {
    workspace.vqfEmptyParam.set(null);
    workspace.vqfDraft.set(null);
  }
  return true;
}

export function VqfReplayPanel(props: DevToolPanelProps & { workspaceState: DevToolsWorkspaceState }) {
  const replay = () => props.controller.vqfReplay();
  const ready = () => !replay()?.loading && !replay()?.computing && (replay()?.frames ?? 0) > 0;
  const working = () => Boolean(replay()?.loading || replay()?.computing || props.controller.vqfExporting());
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
  const draft = props.workspaceState.vqfDraft;
  const emptyParam = props.workspaceState.vqfEmptyParam;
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
    if (mounted && result === props.controller.drift()) {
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
    if (!defaults.has(props.controller)) defaults.set(props.controller, snapshot.settings);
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
    emptyParam.set(null);
    draft.set(null);
  }

  async function load() {
    const title = props.t("devices-dev-vqf-load");
    const path = await props.pickOpenFile(title, [{ name: title, extensions: ["slimecap", "csv", "zip"] }]);
    if (!path || !mounted) return;
    const loaded = await loadRecording(props.controller, props.workspaceState, props.t, path, () => mounted);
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
    draft.set({ ...current, preset: { name: "Custom", params: { ...current.preset.params, [key]: value } } });
  }

  async function apply(value: VqfSettings) {
    const submitted = draft();
    const next = await props.controller.updateVqfSettings(value);
    if (next === replay() && submitted === draft()) discard();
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
          <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-destructive">{error() || replay()?.error || replay()?.exportError}</Text>
        </If>
        <If when={saved()}><CardDescription accessibilityLiveRegion="polite">{props.t("devices-dev-vqf-saved", { path: saved() })}</CardDescription></If>
        <If when={working() && !failedPoll()}>
          <Progress value={replay()?.computing ? replay()!.progressPermille / 10 : undefined}>
            <Text>{replay()?.loading ? props.t("devices-dev-vqf-loading") : props.controller.vqfExporting() ? props.t("devices-dev-vqf-exporting") : props.t("devices-dev-vqf-computing")}</Text>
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
              {warning => <Text class="text-(length:--type-sm) text-warning-text">{warning()}</Text>}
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
                <Text accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-(length:--type-sm) text-destructive">{chartError()}</Text>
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
                          <Text class="text-(length:--type-sm) text-foreground">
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
                    <View class="size-3 bg-success/30" />
                    <Text class="text-(length:--type-sm) text-foreground">{props.t("devices-dev-vqf-still")}</Text>
                  </View>
                  <View class="flex-row items-center gap-1">
                    <View class="size-3 bg-destructive/30" />
                    <Text class="text-(length:--type-sm) text-foreground">{props.t("devices-dev-vqf-disturbed")}</Text>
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
                              <Text class={reading}>{Number(graph().max.toPrecision(4))}</Text>
                              <Text class={reading}>{Number(graph().min.toPrecision(4))}</Text>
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
                <Text class={reading}>#0</Text>
                <Text class={reading}>#{replay()!.frames - 1}</Text>
              </View>
            </View>
            <View class={row}>
              <Button size="sm" testID="dev-vqf-auto" label={props.t("devices-dev-vqf-auto")} disabled={locked()}
                onPress={() => void run(() => drift())} />
              <Each of={[a, b]}>
                {(frame, index) => (
                  <View class="flex-row items-center gap-1">
                    <Text class={reading}>{props.t(index() ? "devices-dev-vqf-frame-b" : "devices-dev-vqf-frame-a")}</Text>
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
                    <Text class={reading}>{props.t("devices-dev-vqf-frame-a")} {result().a} – {props.t("devices-dev-vqf-frame-b")} {result().b} · {result().durationS.toFixed(3)} s</Text>
                    <Badge status={result().continuous ? "ok" : "warning"} label={result().continuous ? props.t("devices-dev-vqf-continuous") : props.t("devices-dev-vqf-gap")} />
                  </View>
                  <Text class={reading}>6D   {measure(result().drift6Deg, "°")}   {measure(result().rate6DegMin, "°/min")}</Text>
                  <Text class={reading}>9D   {measure(result().drift9Deg, "°")}   {measure(result().rate9DegMin, "°/min")}</Text>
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
            <Text class="text-(length:--type-sm) text-foreground">{props.t("devices-dev-vqf-gyro")}</Text>
            <Select size="sm" class="w-52 max-w-full" testID="dev-vqf-gyroMode" accessibilityLabel={props.t("devices-dev-vqf-gyro")}
              value={settings().gyroMode} items={gyroItems()} disabled={locked()}
              onChange={({ value }) => { if (value) draft.set({ ...settings(), gyroMode: value as GyroMode }); }} />
          </View>
          <View class={row}>
            <Each of={options}>
              {option => <Checkbox size="sm" testID={`dev-vqf-${option().key}`} label={props.t(option().label)} checked={settings()[option().key]}
                disabled={locked()} onChange={({ checked }) => draft.set({ ...settings(), [option().key]: checked })} />}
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
                            <Text class={reading}>{label()}</Text>
                            <NumberInput size="sm" class="w-48 max-w-full" testID={`dev-vqf-${key()}`} accessibilityLabel={label()}
                              disabled={locked()} value={emptyParam() === key() ? null : Number(value())} step={key() === "biasVerticalForgettingFactor" ? 0.0001 : 0.01}
                              onBlur={() => emptyParam.set(null)} onChange={event => {
                                emptyParam.set(event.value === null ? key() : null);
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
            <Button size="sm" testID="dev-vqf-reset" label={props.t("devices-dev-vqf-reset")} disabled={locked()}
              onPress={() => void run(() => apply(defaults.get(props.controller)!))} />
          </View>
        </Card>
      </If>
    </View>
  );
}
