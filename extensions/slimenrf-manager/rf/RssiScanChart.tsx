import { computed, signal, Text, token, View, type ViewRef } from "nsh";
import { formatActionError, typeXsStyle, typeSmStyle, type PluginTranslate } from "../helpers";
import type { DangoFbtPluginUi, RssiScanSnapshot } from "../host";

export interface RssiScanChartProps {
  scan: RssiScanSnapshot;
  currentChannel: number | null;
  ui: DangoFbtPluginUi;
  t: PluginTranslate;
  onSelectChannel?: (channel: number) => void;
  onDraftChannel?: (channel: number) => void;
  disabled?: boolean;
  allowedRange?: { readonly min: number; readonly max: number } | null;
}

const levels = [
  { id: "quiet", colorToken: "success", label: "devices-scan-quiet", legend: "devices-scan-quiet-limit" },
  { id: "moderate", colorToken: "warning", label: "devices-scan-moderate", legend: "devices-scan-moderate" },
  { id: "strong", colorToken: "destructive", label: "devices-scan-strong", legend: "devices-scan-strong" },
] as const;

const grid = [30, 60, 90, 120] as const;
const wifi = [
  { channel: 1, low: 2, high: 22 },
  { channel: 6, low: 27, high: 47 },
  { channel: 11, low: 52, high: 72 },
] as const;

export function RssiScanChart(props: RssiScanChartProps) {
  const { Badge, Button, CardDescription } = props.ui;
  const progress = computed(() => {
    const scan = props.scan;
    if (scan === "idle" || "failed" in scan) return null;
    return "scanning" in scan ? scan.scanning : scan.complete;
  });
  const width = signal(0);
  const frameWidth = signal(0);
  const inset = computed(() => (frameWidth() - width()) / 2);
  let plotRef: ViewRef | null = null;
  const pointerX = signal<number | null>(null);
  let pointerY: number | null = null;
  const keyboardChannel = signal<number | null>(null);
  const mode = signal<"pointer" | "keyboard">("pointer");
  function selectPointer(x: number, y: number) {
    pointerX.set(x);
    pointerY = y;
    mode.set("pointer");
  }
  const plot = computed(() => {
    const data = progress();
    if (!data) return null;
    const peaks = new Map<number, number>();
    for (const sample of data.samples) peaks.set(sample.channel, sample.peakDbm);
    const excluded = new Set(data.excludedChannels);
    const range = data.channelRange ?? (peaks.size || excluded.size
      ? [Math.min(...peaks.keys(), ...excluded), Math.max(...peaks.keys(), ...excluded)] as const
      : null);
    if (!range) return null;
    const [min, max] = range;
    const columns = Array.from({ length: max - min + 1 }, (_, index) => {
      const channel = min + index;
      const skipped = excluded.has(channel);
      const peak = skipped ? undefined : peaks.get(channel);
      const level = peak === undefined ? null : levels[peak <= -85 ? 0 : peak <= -65 ? 1 : 2];
      return { channel, skipped, peak, level };
    });
    const intervals = Math.min(4, max - min);
    const ticks = Array.from({ length: intervals + 1 }, (_, i) =>
      min + Math.round(i * (max - min) / Math.max(1, intervals)));
    const bands = wifi.filter((band) => band.high >= min && band.low <= max).map((band) => ({
      channel: band.channel,
      offset: Math.max(min, band.low) - min,
      count: Math.min(max, band.high) - Math.max(min, band.low) + 1,
    }));
    return { min, max, columns, ticks, bands };
  });
  const current = () => props.currentChannel;
  const step = computed(() => width() / (plot()?.columns.length || 1));
  const hoveredChannel = computed(() => {
    const x = pointerX();
    const axis = plot();
    if (x === null || !axis || !step()) return null;
    return Math.max(axis.min, Math.min(axis.max, axis.min + Math.floor((x - inset()) / step())));
  });
  const active = computed(() => {
    const axis = plot();
    const channel = mode() === "keyboard"
      ? keyboardChannel() ?? hoveredChannel()
      : hoveredChannel() ?? keyboardChannel();
    return axis && channel !== null ? axis.columns[channel - axis.min] : null;
  });
  function selectable(channel: number) {
    const axis = plot();
    const bounds = props.allowedRange;
    return Boolean(
      axis
      && axis.columns[channel - axis.min]?.peak !== undefined
      && (!bounds || (channel >= bounds.min && channel <= bounds.max)),
    );
  }
  const recommended = computed(() => {
    const scan = props.scan;
    if (scan === "idle" || !("complete" in scan)) return null;
    const channel = scan.complete.recommendedChannel;
    return channel !== null && selectable(channel) ? channel : null;
  });
  const canDraft = computed(() => {
    const column = active();
    return Boolean(
      column
      && props.onDraftChannel
      && props.allowedRange !== null
      && selectable(column.channel),
    );
  });
  function fill() {
    if (canDraft()) props.onDraftChannel?.(active()!.channel);
  }
  function applyRecommendation() {
    const channel = recommended();
    if (channel !== null && !props.disabled && props.allowedRange !== null) {
      props.onSelectChannel?.(channel);
    }
  }

  return (
    <If when={props.scan !== "idle"}>
      <View testID="devices-scan-chart" class="min-w-0 gap-2">
        <If when={props.scan !== "idle" && "failed" in props.scan ? props.scan.failed : null}>
          {(failure) => (
            <Text class="text-destructive">
              {props.t("devices-scan-failed", { reason: formatActionError(failure().reason, props.t) })}
            </Text>
          )}
        </If>
        <If when={progress()}>
          {(data) => (
            <View class="min-w-0 gap-2">
              <View class="flex-row flex-wrap items-center gap-2">
                <If when={props.scan !== "idle" && "scanning" in props.scan}>
                  <Text class="font-medium text-foreground" style={typeSmStyle()}>
                    {props.t("devices-scan-running")}
                  </Text>
                </If>
                <CardDescription>{props.t("devices-scan-count", { count: data().samples.length })}</CardDescription>
              </View>
              <If when={plot()}>
                {(axis) => (
                  <View class="gap-1">
                    <Text class="font-medium text-foreground" style={typeSmStyle()}>
                      {props.t("devices-scan-axes")}
                    </Text>
                    <View
                      testID="devices-scan-readout"
                      accessibilityLiveRegion="polite"
                      class={`justify-center gap-1 tabular-nums text-foreground ${width() < 440 ? "min-h-24" : "min-h-16"}`}
                    >
                      <If when={!active()}>
                        <View class="flex-row flex-wrap items-center gap-2">
                          <Each of={levels} key={(level) => level.id}>
                            {(level) => (
                              <View class="flex-row items-center gap-1">
                                <View
                                  testID={`devices-legend-${level().id}`}
                                  class="size-2 rounded-sm"
                                  style={{ backgroundColor: token(level().colorToken) }}
                                />
                                <Text style={typeXsStyle()}>{props.t(level().legend)}</Text>
                              </View>
                            )}
                          </Each>
                        </View>
                        <Text class="text-muted-foreground" style={typeXsStyle()}>
                          {props.t("devices-scan-inspect")}
                        </Text>
                      </If>
                      <If when={active()}>
                        {(column) => (
                          <View class="gap-1">
                            <View class="flex-row flex-wrap items-center gap-1">
                              <Text class="font-medium" style={typeXsStyle()}>
                                {props.t("devices-scan-channel", {
                                  channel: column().channel,
                                  frequency: String(2400 + column().channel),
                                })}
                              </Text>
                              <If when={column().level}>
                                {(level) => (
                                  <>
                                    <Text style={typeXsStyle()}>
                                      {`· ${props.t("devices-scan-peak", { peak: column().peak! })}`}
                                    </Text>
                                    <View class="min-w-0 max-w-full flex-row items-center gap-1">
                                      <View
                                        class="size-2 rounded-sm"
                                        style={{ backgroundColor: token(level().colorToken) }}
                                      />
                                      <Text class="min-w-0 shrink" style={typeXsStyle()}>
                                        {props.t(level().label)}
                                      </Text>
                                    </View>
                                  </>
                                )}
                              </If>
                              <If when={!column().level}>
                                <Text class="text-muted-foreground" style={typeXsStyle()}>
                                  {props.t(column().skipped ? "devices-scan-skipped" : "devices-scan-unmeasured")}
                                </Text>
                              </If>
                            </View>
                            <View class="flex-row flex-wrap items-center gap-1">
                              <If when={column().channel === current()}>
                                <Badge label={props.t("devices-scan-current")} />
                              </If>
                              <If when={column().channel === recommended()}>
                                <Badge class="bg-primary/15" label={props.t("devices-scan-best")} />
                              </If>
                              <If when={canDraft()}>
                                <Text class="text-muted-foreground" style={typeXsStyle()}>
                                  {props.t("devices-scan-fill")}
                                </Text>
                              </If>
                            </View>
                          </View>
                        )}
                      </If>
                    </View>
                    <View class="flex-row gap-2" style={{ direction: "ltr" }}>
                      <View class="h-32 w-11">
                        <Each of={grid} key={(value) => value}>
                          {(value) => (
                            <Text
                              class="absolute right-0 h-6 tabular-nums text-muted-foreground"
                              style={{ ...typeXsStyle(), top: value() - 11, textAlignVertical: "center" }}
                            >
                              {-value()}
                            </Text>
                          )}
                        </Each>
                      </View>
                      <View class="min-w-0 flex-1 gap-1">
                        <View
                          ref={(node) => { plotRef = node; }}
                          testID="devices-scan-plot"
                          class="rounded-md border border-border bg-muted px-1 focus-visible:ring-2 focus-visible:ring-ring"
                          focusable={true}
                          accessibilityLabel={`${props.t("devices-scan-axes")}. ${props.t("devices-scan-inspect")}`}
                          captureKeys={["left", "right", "home", "end", "escape", "enter", "space"]}
                          onLayout={({ bounds }) => frameWidth.set(bounds.size.width)}
                          onMouseMove={({ position }) => {
                            if (position.x !== pointerX() || position.y !== pointerY) {
                              selectPointer(position.x, position.y);
                            }
                          }}
                          onMouseLeave={() => pointerX.set(null)}
                          onFocusOut={() => keyboardChannel.set(null)}
                          onPress={(event) => {
                            plotRef?.focus();
                            if (event.clickCount !== 0) selectPointer(event.position.x, event.position.y);
                            fill();
                          }}
                          onKeyDown={(event) => {
                            const { min, max } = axis();
                            switch (event.key) {
                              case "ArrowLeft":
                                keyboardChannel.set(Math.max(min, (keyboardChannel() ?? max + 1) - 1));
                                break;
                              case "ArrowRight":
                                keyboardChannel.set(Math.min(max, (keyboardChannel() ?? min - 1) + 1));
                                break;
                              case "Home":
                                keyboardChannel.set(min);
                                break;
                              case "End":
                                keyboardChannel.set(max);
                                break;
                              case "Escape":
                                keyboardChannel.set(null);
                                return;
                              case "Enter":
                              case " ":
                                fill();
                                return;
                              default:
                                return;
                            }
                            mode.set("keyboard");
                          }}
                        >
                          <View class="h-32 flex-row" onLayout={({ bounds }) => width.set(bounds.size.width)}>
                            <Each of={grid} key={(value) => value}>
                              {(value) => (
                                <View
                                  class="absolute inset-x-0 h-px bg-muted-foreground/30"
                                  style={{ top: value() }}
                                />
                              )}
                            </Each>
                            <Each of={axis().columns} key={(column) => column.channel}>
                              {(column) => (
                                <View
                                  testID={`devices-bin-${column().channel}`}
                                  class="h-full min-w-0 flex-1 items-center justify-end"
                                >
                                  <If when={column().level}>
                                    {(level) => (
                                      <View
                                        testID={`devices-sample-${column().channel}`}
                                        accessibilityLabel={props.t("devices-scan-sample", {
                                          channel: column().channel,
                                          peak: column().peak!,
                                        })}
                                        class={`max-w-8 w-[90%] rounded-t-sm ${column().channel === recommended() ? "ring-1 ring-primary" : ""} ${active() && active()?.channel !== column().channel ? "opacity-75" : ""}`}
                                        style={{
                                          height: Math.max(1, Math.min(128, 128 + column().peak!)),
                                          backgroundColor: token(level().colorToken),
                                        }}
                                      />
                                    )}
                                  </If>
                                  <If when={column().skipped}>
                                    <View class="h-full w-full bg-muted-foreground/20" />
                                  </If>
                                  <If when={column().channel === current()}>
                                    <View class="absolute top-0 h-full w-0.5 bg-foreground" />
                                  </If>
                                  <If when={column().channel === active()?.channel}>
                                    <View class="absolute top-0 h-full w-px bg-ring" />
                                  </If>
                                  <If when={column().channel === recommended()}>
                                    <View class="absolute top-0 size-3 rounded-full border border-background bg-primary" />
                                  </If>
                                </View>
                              )}
                            </Each>
                          </View>
                        </View>
                        <View class="h-6 tabular-nums text-muted-foreground">
                          <Each of={axis().ticks} key={(tick) => tick}>
                            {(tick) => (
                              <Text
                                class="absolute w-6 text-center"
                                style={{
                                  ...typeXsStyle(),
                                  left: inset() + Math.max(0, Math.min(width() - 24, (tick() - axis().min + 0.5) * step() - 12)),
                                }}
                              >
                                {tick()}
                              </Text>
                            )}
                          </Each>
                        </View>
                        <If when={axis().bands.length > 0}>
                          <View class="h-6 overflow-hidden">
                            <Each of={axis().bands} key={(band) => band.channel}>
                              {(band) => (
                                <View
                                  class="absolute h-full items-center justify-center overflow-hidden rounded-sm bg-muted"
                                  accessibilityLabel={props.t("devices-scan-wifi", { channel: band().channel })}
                                  style={{
                                    left: inset() + band().offset * step(),
                                    width: band().count * step(),
                                  }}
                                >
                                  <Text
                                    class="text-muted-foreground"
                                    style={{ ...typeXsStyle(), numberOfLines: 1 }}
                                  >
                                    {band().count * step() >= 56
                                      ? props.t("devices-scan-wifi", { channel: band().channel })
                                      : band().channel}
                                  </Text>
                                </View>
                              )}
                            </Each>
                          </View>
                        </If>
                      </View>
                    </View>
                  </View>
                )}
              </If>
              <View class="flex-row flex-wrap items-center gap-3">
                <If when={current() !== null}>
                  <View class="flex-row items-center gap-1.5">
                    <View class="h-4 w-0.5 bg-foreground" />
                    <CardDescription>{props.t("devices-channel-current", { channel: current()! })}</CardDescription>
                  </View>
                </If>
                <If when={recommended() !== null}>
                  <View class="flex-row items-center gap-1.5">
                    <View class="size-2 rounded-full bg-primary" />
                    <CardDescription>{props.t("devices-scan-recommended", { channel: recommended()! })}</CardDescription>
                  </View>
                </If>
                <If when={data().excludedChannels.length > 0}>
                  <CardDescription>
                    {props.t("devices-scan-excluded", { channels: data().excludedChannels.join(", ") })}
                  </CardDescription>
                </If>
              </View>
              <If when={recommended() !== null && props.onSelectChannel !== undefined && props.allowedRange !== null}>
                <Button
                  testID="devices-scan-apply"
                  class="self-start pointer-coarse:min-h-12"
                  variant="primary"
                  label={props.t("devices-scan-apply", { channel: recommended()! })}
                  disabled={props.disabled}
                  onPress={applyRecommendation}
                />
              </If>
              <CardDescription>{props.t("devices-scan-traffic")}</CardDescription>
            </View>
          )}
        </If>
      </View>
    </If>
  );
}
