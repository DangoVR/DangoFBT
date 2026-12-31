import { Clipboard, cleanup, computed, effect, Image, linkedSignal, signal, Text, token, untracked, View } from "nsh";
import type { DangoFbtPluginUi } from "./dango-plugin-ui";
import type { RawCaptureSource, RawCaptureTarget, RawPreviewPoint } from "./host";
import type { DevToolPanelProps } from "./DevToolsTab";
import { typeSmStyle, warningSmStyle, type DevToolsWorkspaceState } from "./state";

const rates = [50, 100, 200].map(rate => ({ value: String(rate), title: `${rate} Hz` }));
const sourceId = (source: RawCaptureSource) => `${source.transport}:${source.serial}`;
const fieldLabel = "text-muted-foreground";
const axes = ["X", "Y", "Z"];
const quaternion = ["W", ...axes];
const captureStarts = new WeakMap<DevToolPanelProps["controller"], number>();

function elapsedTime(seconds: number) {
  return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}

function SavedPath(props: { ui: Pick<DangoFbtPluginUi, "IconButton" | "Tooltip">; path: string; t: DevToolPanelProps["t"] }) {
  const { IconButton, Tooltip } = props.ui;
  const status = signal<"copying" | "copied" | "failed" | null>(null);
  const label = computed(() => props.t(status() === "copied" ? "devices-dev-hid-copied" : "devices-dev-raw-copy-path"));
  let mounted = true;
  cleanup(() => { mounted = false; });
  effect(() => {
    if (status() !== "copied") return;
    const timer = setTimeout(() => status.set(null), 1500);
    return () => clearTimeout(timer);
  });

  async function copy() {
    status.set("copying");
    const result = await Clipboard.writeText(props.path).catch(() => "failed");
    if (mounted) status.set(result === "failed" ? "failed" : "copied");
  }

  return (
    <View class="min-w-0 gap-1">
      <View class="min-w-0 flex-row items-center gap-2">
        <View selectable class="min-w-0 flex-1">
          <Text class="font-mono" style={typeSmStyle()}>{props.path}</Text>
        </View>
        <IconButton testID="dev-raw-copy-path" size="sm" variant="ghost" icon={status() === "copied" ? "check" : "copy"}
          accessibilityLabel={label()} tooltip={<Tooltip label={label()} />} disabled={status() === "copying"} onPress={() => void copy()} />
      </View>
      <If when={status() === "failed"}>
        <Text accessibilityLiveRegion="polite" class="text-destructive">{props.t("devices-dev-hid-copy-error")}</Text>
      </If>
    </View>
  );
}

function sparkline(points: readonly RawPreviewPoint[], read: (point: RawPreviewPoint) => number | null) {
  let low = Infinity;
  let high = -Infinity;
  let latest: number | null = null;
  for (const point of points) {
    const value = read(point);
    if (value == null) continue;
    latest = value;
    low = Math.min(low, value);
    high = Math.max(high, value);
  }
  if (latest == null) return null;
  const start = points[0]!.tSec;
  const span = points[points.length - 1]!.tSec - start;
  let path = "";
  for (const point of points) {
    const value = read(point);
    if (value == null) continue;
    const x = span > 0 ? 1 + Math.round(238 * (point.tSec - start) / span) : 239;
    const y = high > low ? 26 - Math.round(24 * (value - low) / (high - low)) : 14;
    path += `${path ? "L" : "M"}${x} ${y}`;
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 28" preserveAspectRatio="none"><path d="${path}h0.1" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
  return { value: latest.toFixed(3), src: `data:image/svg+xml,${encodeURIComponent(svg)}` };
}

function SensorRow(props: {
  label: string;
  axes?: readonly string[];
  points: readonly RawPreviewPoint[];
  read: (point: RawPreviewPoint, axis: number) => number | null;
}) {
  return (
    <View class="gap-1">
      <Text class={fieldLabel} style={typeSmStyle()}>{props.label}</Text>
      <View class="flex-row flex-wrap gap-3">
        <Each of={props.axes ?? [""]}>
          {(axis, index) => {
            const trace = computed(() => sparkline(props.points, point => props.read(point, index())));
            return (
              <View class="min-w-24 flex-1 gap-1">
                <Text class="font-mono tabular-nums" style={typeSmStyle()}>{`${axis()} ${trace()?.value ?? "—"}`.trim()}</Text>
                <View class="h-7 bg-muted rounded-sm">
                  <If when={trace()}>
                    {line => <Image class="w-full h-full object-fill" src={line().src} style={{ tintColor: token("primary") }}
                      accessible={false} />}
                  </If>
                </View>
              </View>
            );
          }}
        </Each>
      </View>
    </View>
  );
}

export function RawCapturePanel(props: Omit<DevToolPanelProps, "pickOpenFile"> & {
  workspaceState: DevToolsWorkspaceState;
  onOpenInVqf: (path: string, mounted: () => boolean) => Promise<void>;
}) {
  const { AlertDialog, Badge, Button, Card, Icon, NumberInput, Select } = props.ui;
  const chosen = props.workspaceState.rawSource;
  const sources = computed(() => props.controller.rawCaptureSources().filter(item =>
    props.connectedReceivers?.some(receiver => receiver.online && receiver.serial === item.serial)));
  const source = computed(() => {
    const selected = chosen();
    return selected ? sources().find(item => sourceId(item) === sourceId(selected)) : sources()[0];
  });
  const allPaired = signal(false);
  const slotReceiver = computed(() => chosen()?.serial ?? source()?.serial);
  const slot = linkedSignal<number | null>(() => { slotReceiver(); return 0; });
  const pairedSlots = computed(() => {
    const serial = source()?.serial;
    return props.connectedTrackers?.filter(item => item.receiverSerial === serial).map(item => ({
      value: String(item.slot),
      title: props.t(item.online ? "devices-dev-raw-slot-paired" : "devices-dev-raw-slot-offline", { slot: item.slot, name: item.name }),
      disabled: !item.online,
    })) ?? [];
  });
  const pairedSlot = computed(() => pairedSlots().find(item => item.value === String(slot()))?.value ?? null);
  const slotLabel = computed(() => props.t(pairedSlots().length ? "devices-dev-raw-manual-slot" : "devices-dev-raw-slot"));
  function selectSlot(value: number | null) {
    if (!chosen() && source()) chosen.set(source()!);
    slot.set(value);
  }
  const rate = signal("100");
  const target = computed<RawCaptureTarget | null>(() => {
    if (allPaired()) return { allPaired: { rateHz: Number(rate()) } };
    const single = slot();
    return single !== null && Number.isInteger(single) && single >= 0 && single < 16 ? { single } : null;
  });
  const capture = () => props.controller.rawCapture();
  const summary = () => props.controller.rawCaptureSummary();
  const trackSlot = signal<number | null>(null);
  const track = computed(() => {
    const tracks = capture()?.tracks;
    return tracks?.find(item => item.slot === trackSlot()) ?? tracks?.[0];
  });
  const warnings = computed(() => (capture()?.warnings ?? summary()?.warnings ?? []).join("\n"));
  const localAction = signal<"start" | "stop" | "open" | null>(null);
  const pending = computed(() => localAction() ?? (props.controller.capturePending() ? (capture() ? "stop" : "start") : null));
  const exportPollError = signal("");
  const refreshing = signal(false);
  const actionError = signal("");
  const sourceError = signal("");
  const pollError = signal("");
  const error = computed(() => actionError() || capture()?.error || pollError() || sourceError());
  const onlineSerials = computed(() => {
    if (refreshing() || sourceError() || capture() || sources().length) return "";
    return props.connectedReceivers?.filter(item => item.online).map(item => item.serial).join(", ") ?? "";
  });
  const message = (cause: unknown) => cause instanceof Error ? cause.message : String(cause);
  let mounted = true;
  cleanup(() => { mounted = false; });

  async function refresh() {
    if (refreshing()) return;
    refreshing.set(true);
    sourceError.set("");
    try {
      await props.controller.listRawCaptureSources();
      if (mounted && !chosen() && sources().length) chosen.set(sources()[0]!);
    } catch (cause) {
      if (mounted) sourceError.set(message(cause));
    } finally {
      if (mounted) refreshing.set(false);
    }
  }
  void untracked(refresh);

  effect(() => {
    if (!props.controller.vqfReplay()?.exporting || exportPollError() || props.controller.busy()) return;
    const timer = setTimeout(async () => {
      try {
        await props.controller.pollVqfReplay();
      } catch (cause) {
        if (mounted) exportPollError.set(message(cause));
      }
    }, 200);
    return () => clearTimeout(timer);
  });

  const startedAtMs = () => {
    if (typeof props.controller.rawCaptureStartedAtMs === "function") {
      return props.controller.rawCaptureStartedAtMs();
    }
    return captureStarts.get(props.controller) ?? null;
  };
  const endedAtMs = () =>
    typeof props.controller.rawCaptureEndedAtMs === "function"
      ? props.controller.rawCaptureEndedAtMs()
      : null;
  const polling = computed(() => capture() !== null && !capture()?.error && pending() !== "stop");
  const nowMs = linkedSignal(() => {
    polling();
    return Date.now();
  });
  const elapsed = computed(() => {
    const start = startedAtMs();
    if (start === null) return 0;
    const end = endedAtMs() ?? nowMs();
    return Math.max(0, Math.floor((end - start) / 1000));
  });

  effect(() => {
    if (!polling()) return;
    let active = true;
    let reading = false;
    const timer = setInterval(async () => {
      nowMs.set(Date.now());
      if (reading || props.controller.busy()) return;
      reading = true;
      try {
        await props.controller.pollRawCapture();
        if (active) pollError.set("");
      } catch (cause) {
        if (active) pollError.set(message(cause));
      } finally {
        reading = false;
      }
    }, 250);
    return () => { active = false; clearInterval(timer); };
  });

  async function run(action: "start" | "stop" | "open") {
    if (pending()) return;
    localAction.set(action);
    actionError.set("");
    try {
      if (action === "stop") {
        try {
          await props.controller.stopRawCapture();
        } finally {
          captureStarts.delete(props.controller);
          if (mounted) pollError.set("");
        }
      } else if (action === "open") {
        const saved = summary();
        if (saved) await props.onOpenInVqf(saved.path, () => mounted);
      } else {
        const receiver = source();
        const selection = target();
        if (!receiver || !selection || capture() || refreshing()) return;
        if (!chosen()) chosen.set(receiver);
        if ("allPaired" in selection) {
          const answer = await AlertDialog.show({
            title: props.t("devices-dev-raw-confirm-title"),
            description: props.t("devices-dev-raw-interruption"),
            actions: [
              { id: "cancel", label: props.t("devices-dev-raw-cancel"), role: "cancel" },
              { id: "confirm", label: props.t("devices-dev-raw-confirm") },
            ],
            closeOnEscape: true,
          });
          if (!mounted || answer.action !== "confirm") return;
        }
        const path = await props.pickSaveFile(props.t("devices-dev-raw-save"), "capture.slimecap",
          [{ name: "SlimeNRF (.slimecap)", extensions: ["slimecap"] }]);
        if (!mounted || !path) return;
        await refresh();
        if (!mounted) return;
        const current = source();
        if (!current || sourceId(current) !== sourceId(receiver)) return;
        trackSlot.set(null);
        const startNow = Date.now();
        nowMs.set(startNow);
        captureStarts.set(props.controller, startNow);
        await props.controller.startRawCapture(receiver, selection, path);
        if (mounted) nowMs.set(Date.now());
      }
    } catch (cause) {
      if (mounted) actionError.set(message(cause));
    } finally {
      if (mounted) localAction.set(null);
    }
  }

  return (
    <View class="min-w-0 gap-4">
      <If when={capture()} else={
        <Card class="min-w-0 gap-3">
          <View class="min-w-0 gap-1">
            <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-raw-source")}</Text>
            <View class="flex-row flex-wrap items-center gap-2">
              <Select testID="dev-raw-source" size="sm" class="min-w-44 flex-1" accessibilityLabel={props.t("devices-dev-raw-source")}
                items={sources().map(item => ({ value: sourceId(item), title: `${item.transport === "hid" ? "HID 0xFF00" : "USB CDC"} · ${item.serial}` }))}
                placeholder={chosen() ? props.t("devices-dev-raw-disconnected", { serial: chosen()!.serial }) : onlineSerials() || props.t("devices-dev-raw-empty")}
                value={source() ? sourceId(source()!) : null} disabled={!!pending() || refreshing() || !sources().length}
                onChange={event => {
                  const selected = sources().find(item => sourceId(item) === event.value);
                  if (selected) chosen.set(selected);
                }} />
              <Button testID="dev-raw-refresh" size="sm" icon="refresh-cw" label={props.t("devices-dev-raw-refresh")}
                busy={refreshing()} disabled={!!pending()} onPress={() => void refresh()} />
            </View>
          </View>
          <View class="flex-row flex-wrap items-end gap-3">
            <View class="min-w-44 flex-1 gap-1">
              <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-raw-target")}</Text>
              <Select testID="dev-raw-target" size="sm" accessibilityLabel={props.t("devices-dev-raw-target")}
                items={[{ value: "single", title: props.t("devices-dev-raw-single") }, { value: "allPaired", title: props.t("devices-dev-raw-all") }]}
                disabled={!!pending()} value={allPaired() ? "allPaired" : "single"} onChange={event => allPaired.set(event.value === "allPaired")} />
            </View>
            <If when={!allPaired() && pairedSlots().length > 0}>
              <View class="min-w-44 flex-1 gap-1">
                <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-cal-choose")}</Text>
                <Select testID="dev-raw-paired-slot" size="sm" accessibilityLabel={props.t("devices-cal-choose")}
                  placeholder={props.t("devices-cal-choose")} items={pairedSlots()} value={pairedSlot()} disabled={!!pending()}
                  onChange={event => { if (event.value !== null) selectSlot(Number(event.value)); }} />
              </View>
            </If>
            <View class="min-w-36 flex-1 gap-1">
              <If when={allPaired()} else={
                <View class="gap-1">
                  <Text class={fieldLabel} style={typeSmStyle()}>{slotLabel()}</Text>
                  <NumberInput testID="dev-raw-slot" size="sm" accessibilityLabel={slotLabel()} min={0} max={15}
                    step={1} value={slot()} disabled={!!pending()} onChange={event => selectSlot(event.value)} />
                </View>
              }>
                <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-raw-rate")}</Text>
                <Select testID="dev-raw-rate" size="sm" accessibilityLabel={props.t("devices-dev-raw-rate")} items={rates}
                  value={rate()} disabled={!!pending()} onChange={event => { if (event.value) rate.set(event.value); }} />
              </If>
            </View>
            <Button testID="dev-raw-start" size="sm" variant="primary" icon="record" label={props.t("devices-dev-raw-start")}
              busy={pending() === "start"} disabled={!!pending() || refreshing() || !source() || !target()} onPress={() => void run("start")} />
          </View>
        </Card>
      }>
        {live => (
          <Card class="min-w-0 flex-row flex-wrap items-center justify-between gap-2">
            <View class="min-w-0 flex-row flex-wrap items-center gap-3">
              <If when={!live().error}><Badge status="info" label={props.t("devices-dev-raw-recording")} /></If>
              <Text testID="dev-raw-elapsed" class="font-medium tabular-nums text-foreground" style={typeSmStyle()}>{elapsedTime(elapsed())}</Text>
              <Text class="tabular-nums text-foreground" style={typeSmStyle()}>{props.t("devices-dev-raw-samples", { count: live().sampleCount })}</Text>
            </View>
            <Button testID="dev-raw-stop" size="sm" variant="destructive" label={props.t("devices-dev-raw-stop")}
              busy={pending() === "stop"} disabled={!!pending()} onPress={() => void run("stop")} />
          </Card>
        )}
      </If>
      <If when={onlineSerials()}>
        <Card testID="dev-raw-datacollect-hint" class="min-w-0 flex-row items-start gap-2">
          <Icon name="info" size={15} tone="primary" class="mt-0.5 shrink-0" />
          <Text accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-card-foreground" style={typeSmStyle()}>
            {props.t("devices-dev-raw-datacollect-hint", { serials: onlineSerials() })}
          </Text>
        </Card>
      </If>
      <If when={error()}>
        <View class="flex-row items-center gap-2 rounded-(--radius) bg-destructive/10 p-3">
          <Icon name="alert-circle" tone="destructive" />
          <Text accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-foreground" style={typeSmStyle()}>{error()}</Text>
        </View>
      </If>
      <If when={warnings()}>
        <View class="flex-row items-center gap-2 rounded-(--radius) bg-muted p-3">
          <Icon name="alert-triangle" tone="warning-text" />
          <Text class="min-w-0 flex-1" style={warningSmStyle()}>{warnings()}</Text>
        </View>
      </If>
      <If when={props.controller.vqfReplay()?.exportError}>
        {failure => <Text accessibilityLiveRegion="polite" class="text-destructive" style={typeSmStyle()}>{failure()}</Text>}
      </If>
      <If when={props.controller.vqfExporting()}>
        <If when={exportPollError()} else={<Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-vqf-exporting")}</Text>}>
          <View class="flex-row flex-wrap items-center gap-3">
            <Text accessibilityLiveRegion="polite" class="text-destructive">{exportPollError()}</Text>
            <Button size="sm" icon="refresh-cw" label={props.t("devices-dev-vqf-retry")} onPress={() => exportPollError.set("")} />
          </View>
        </If>
      </If>
      <If when={track()}>
        {selected => (
          <Card>
            <View class="gap-1">
              <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-raw-track")}</Text>
              <View class="flex-row flex-wrap items-center gap-2">
                <Select testID="dev-raw-track" size="sm" class="min-w-44 flex-1" accessibilityLabel={props.t("devices-dev-raw-track")}
                  items={capture()?.tracks.map(item => ({ value: String(item.slot), title: `${item.slot} · ${item.rfAddress}` })) ?? []}
                  value={String(selected().slot)} onChange={event => trackSlot.set(event.value === null ? null : Number(event.value))} />
                <Text class="tabular-nums" style={typeSmStyle()}>{props.t("devices-dev-raw-samples", { count: selected().sampleCount })}</Text>
              </View>
            </View>
            <If when={selected().points.some(point => "RatesDps" in point.gyro)}>
              <SensorRow label={`${props.t("devices-dev-raw-gyro")} (°/s)`} axes={axes} points={selected().points}
                read={(point, i) => "RatesDps" in point.gyro ? point.gyro.RatesDps[i] ?? null : null} />
            </If>
            <If when={selected().points.some(point => "IntegratedQuat" in point.gyro)}>
              <SensorRow label={props.t("devices-dev-raw-quaternion")} axes={quaternion} points={selected().points}
                read={(point, i) => "IntegratedQuat" in point.gyro ? point.gyro.IntegratedQuat[i] ?? null : null} />
            </If>
            <SensorRow label={`${props.t("devices-dev-raw-accel")} (g)`} axes={axes} points={selected().points} read={(point, i) => point.accelG?.[i] ?? null} />
            <SensorRow label={`${props.t("devices-dev-raw-magnitude")} (g)`} points={selected().points} read={point => point.rawAccelMagG} />
            <SensorRow label={`${props.t("devices-dev-raw-temperature")} (°C)`} points={selected().points} read={point => point.tempC} />
          </Card>
        )}
      </If>
      <If when={summary()}>
        {saved => (
          <Card>
            <SavedPath ui={props.ui} path={saved().path} t={props.t} />
            <View class="flex-row flex-wrap items-center gap-3">
              <Text class="tabular-nums" style={typeSmStyle()}>{props.t("devices-dev-raw-samples", { count: saved().sampleCount })}</Text>
              <Text class="tabular-nums" style={typeSmStyle()}>{props.t("devices-dev-raw-tracks", { count: saved().trackCount })}</Text>
              <Button testID="dev-raw-vqf" size="sm" icon="play" label={props.t("devices-dev-raw-vqf")}
                disabled={!!pending() || props.controller.vqfExporting() || (typeof props.controller.vqfLoadPending === "function" && props.controller.vqfLoadPending())} busy={pending() === "open"} onPress={() => void run("open")} />
            </View>
          </Card>
        )}
      </If>
    </View>
  );
}
