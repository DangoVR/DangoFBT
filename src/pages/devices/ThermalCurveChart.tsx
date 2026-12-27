import { computed, Image, signal, Text, token, View } from "nsh";
import type { Translate } from "../../store";
import type { ThermalAxisSnapshot, ThermalDumpAnalysisSnapshot } from "../../store/deviceManagement";
import { Button } from "../../ui";

const axes = ["X", "Y", "Z"] as const;
const height = 152;

function svg(width: number, height: number, content: string) {
  const image = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">${content}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(image)}`;
}

function paint() {
  return {
    raw: token("foreground").slice(0, 7),
    surface: token("card").slice(0, 7),
    linear: token("warning-text").slice(0, 7),
    mls: token("primary").slice(0, 7),
    extension: token("muted-foreground").slice(0, 7),
    grid: token("border").slice(0, 7),
  };
}

function scale(min: number, max: number, minimumSpan: number) {
  const center = (min + max) / 2;
  const radius = Math.max(max - min, minimumSpan) * 0.5;
  return [center - radius, center + radius] as const;
}

function bounds(axis: ThermalAxisSnapshot) {
  let left = Infinity, right = -Infinity, bottom = Infinity, top = -Infinity;
  for (const series of [axis.raw, axis.linear, axis.mls, axis.mlsBand, axis.extrapolationLow, axis.extrapolationHigh]) {
    for (const [t, low, high] of series) {
      left = Math.min(left, t);
      right = Math.max(right, t);
      bottom = Math.min(bottom, low);
      top = Math.max(top, high ?? low);
    }
  }
  return { x: scale(left, right, 1), y: scale(bottom, top, 0.02) };
}

type Domain = { x: readonly [number, number]; y: readonly [number, number] };

function plot(axis: ThermalAxisSnapshot, domain: Domain, width: number) {
  const c = paint();
  const [left, right] = domain.x;
  const [bottom, top] = domain.y;
  const x = (t: number) => (6 + (width - 12) * (t - left) / (right - left)).toFixed(2);
  const y = (bias: number) => (6 + (height - 12) * (top - bias) / (top - bottom)).toFixed(2);
  const point = (t: number, bias: number) => `${x(t)},${y(bias)} `;
  function line(series: ThermalAxisSnapshot["raw"], color: string, dash = "none") {
    if (!series.length) return "";
    const [t, bias] = series[0];
    if (series.length === 1) return `<circle cx="${x(t)}" cy="${y(bias)}" r="2.5" fill="${color}"/>`;
    let points = "";
    for (const [t, bias] of series) points += point(t, bias);
    return `<polyline points="${points}" fill="none" stroke="${color}" stroke-width="2" stroke-linejoin="round" stroke-dasharray="${dash}"/>`;
  }

  let content = "";
  for (let i = 0; i <= 4; i++) {
    content += `<path d="M6 ${6 + (height - 12) * i / 4}H${width - 6} M${6 + (width - 12) * i / 4} 6V${height - 6}" stroke="${c.grid}"/>`;
  }
  const band = axis.mlsBand;
  if (band.length) {
    let points = "";
    for (const [t, low] of band) points += point(t, low);
    for (let i = band.length - 1; i >= 0; i--) points += point(band[i][0], band[i][2]);
    content += `<polygon points="${points}" fill="${c.mls}" fill-opacity="0.18" stroke="${c.mls}" stroke-opacity="0.45" stroke-width="${band.length === 1 ? 5 : 1}"/>`;
  }
  content += line(axis.extrapolationLow, c.extension, "3 4") + line(axis.extrapolationHigh, c.extension, "3 4");
  content += line(axis.mls, c.mls) + line(axis.linear, c.linear, "9 5");
  for (const [t, bias] of axis.raw) {
    content += `<circle cx="${x(t)}" cy="${y(bias)}" r="3.5" fill="${c.raw}" stroke="${c.surface}"/>`;
  }
  return svg(width, height, content);
}

function value(n: number | null) {
  return n === null ? "—" : String(Number(n.toPrecision(5)));
}

function AxisPlot(props: { axis: ThermalAxisSnapshot; name: string; t: Translate }) {
  const width = signal(400);
  const domain = computed(() => bounds(props.axis));
  const image = computed(() => plot(props.axis, domain(), width()));
  const label = computed(() => props.t("devices-cal-curve-axis", { axis: props.name }));
  const stats = () => props.axis.statistics;
  return (
    <View class="gap-2">
      <Text class="text-(length:--type-sm) font-medium text-foreground">{label()}</Text>
      <View class="flex-row gap-2">
        <View class="justify-between items-end" style={{ height }}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{value(domain().y[1])}</Text>
          <Text class="text-(length:--type-xs) text-muted-foreground">°/s</Text>
          <Text class="text-(length:--type-xs) text-muted-foreground">{value(domain().y[0])}</Text>
        </View>
        <View class="flex-1 min-w-0" onLayout={(event) => width.set(Math.max(16, Math.round(event.bounds.size.width)))}>
          <Image testID={`cal-curve-${props.name.toLowerCase()}`} role="image" accessibilityLabel={label()} src={image()} class="w-full" style={{ height, objectFit: "fill" }} />
          <View class="flex-row justify-between">
            <Text class="text-(length:--type-xs) text-muted-foreground">{value(domain().x[0])}</Text>
            <Text class="text-(length:--type-xs) text-muted-foreground">°C</Text>
            <Text class="text-(length:--type-xs) text-muted-foreground">{value(domain().x[1])}</Text>
          </View>
        </View>
      </View>
      <View class="flex-row flex-wrap gap-x-4 gap-y-1">
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("devices-cal-curve-slope", { value: value(stats().linearSlope) })}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("devices-cal-curve-linear-error", { value: value(stats().linearResidualSumSquares) })}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("devices-cal-curve-mls-error", { value: value(stats().mlsResidualSumSquares) })}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("devices-cal-curve-bias", { value: value(stats().biasRange) })}</Text>
      </View>
    </View>
  );
}

export function ThermalCurveChart(props: {
  analysis: ThermalDumpAnalysisSnapshot;
  t: Translate;
  disabled?: boolean;
  onExportSvg?: () => Promise<void>;
}) {
  const exporting = signal(false);
  const failed = signal(false);
  const range = computed(() => props.analysis.slotIndices.length && props.analysis.axes.some((axis) => axis.raw.length)
    ? props.analysis.temperatureRangeC : null);
  const legend = computed(() => {
    const c = paint();
    const series = props.analysis.axes;
    const entries: [string, string][] = [
      ["devices-cal-curve-raw", `<circle cx="12" cy="6" r="3.5" fill="${c.raw}"/>`],
    ];
    if (series.some((axis) => axis.linear.length)) {
      entries.push(["devices-cal-curve-linear", `<path d="M0 6H24" stroke="${c.linear}" stroke-width="2" stroke-dasharray="9 5"/>`]);
    }
    if (series.some((axis) => axis.mls.length)) {
      entries.push(["devices-cal-curve-mls", `<rect width="24" height="12" fill="${c.mls}" fill-opacity="0.18"/><path d="M0 6H24" stroke="${c.mls}" stroke-width="2"/>`]);
    }
    if (series.some((axis) => axis.extrapolationLow.length || axis.extrapolationHigh.length)) {
      entries.push(["devices-cal-curve-extension", `<path d="M0 6H24" stroke="${c.extension}" stroke-width="2" stroke-dasharray="3 4"/>`]);
    }
    return entries;
  });
  async function exportSvg() {
    if (props.disabled || exporting() || !props.onExportSvg) return;
    exporting.set(true);
    failed.set(false);
    try {
      await props.onExportSvg();
    } catch {
      failed.set(true);
    } finally {
      exporting.set(false);
    }
  }
  return (
    <If when={range()} else={<Text class="text-(length:--type-sm) text-muted-foreground">{props.t("devices-cal-curve-empty")}</Text>}>
      {(temperatures) => (
        <View class="gap-4">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-medium text-foreground">{props.t("devices-cal-curve-summary", { min: temperatures()[0], max: temperatures()[1], count: props.analysis.slotIndices.length })}</Text>
            <If when={props.onExportSvg !== undefined}>
              <Button testID="cal-export-svg" size="sm" class="pointer-coarse:min-h-12" icon="download"
                disabled={props.disabled} busy={exporting()} onPress={exportSvg} label={props.t("devices-cal-export-svg")} />
            </If>
          </View>
          <If when={failed()}>
            <Text class="text-(length:--type-sm) text-destructive">{props.t("devices-cal-curve-export-error")}</Text>
          </If>
          <View class="flex-row flex-wrap gap-x-4 gap-y-1">
            <Each of={legend()} key={(entry) => entry[0]}>
              {(entry) => (
                <View class="flex-row items-center gap-1">
                  <Image src={svg(24, 12, entry()[1])} style={{ width: 24, height: 12 }} accessible={false} />
                  <Text class="text-(length:--type-xs) text-foreground">{props.t(entry()[0])}</Text>
                </View>
              )}
            </Each>
          </View>
          <Each of={axes} key={(axis) => axis}>
            {(axis, index) => (
              <If when={props.analysis.axes[index()].raw.length > 0}>
                <AxisPlot axis={props.analysis.axes[index()]} name={axis()} t={props.t} />
              </If>
            )}
          </Each>
        </View>
      )}
    </If>
  );
}
