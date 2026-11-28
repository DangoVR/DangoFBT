import { Canvas, computed, signal, Text, token, View } from "nsh";
import type { Translate } from "../../store";
import type { GapEvent, GapLane } from "../../store/telemetry";
import { Card, CardTitle } from "../../ui";
import type { ChartWindow } from "./TimeSeriesChart";

export type { GapEvent, GapLane } from "../../store/telemetry";

export interface GapEventsChartProps {
  title?: string;
  lanes: readonly GapLane[];
  endMs: number | null;
  windowSec: ChartWindow;
  cursor?: number | null;
  onCursorChange?: (fraction: number | null) => void;
  emptyLabel?: string;
  t?: Translate;
}

const LANE_HEIGHT = 28;

/** One row per receiver-tracked radio link. Bars show the observed gap, not its reporting latency. */
export function GapEventsChart(props: GapEventsChartProps) {
  const localCursor = signal<number | null>(null);
  const width = signal(0);
  const cursor = () => props.cursor === undefined ? localCursor() : props.cursor;
  const duration = () => props.windowSec * 1000;
  const startMs = () => (props.endMs ?? 0) - duration();
  const setCursor = (fraction: number | null) => {
    const next = fraction === null ? null : Math.max(0, Math.min(1, fraction));
    if (props.onCursorChange) props.onCursorChange(next);
    else localCursor.set(next);
  };
  const setFromX = (x: number) => {
    if (width() > 0) setCursor(x / width());
  };
  const lanes = computed(() => {
    const start = startMs();
    const end = props.endMs;
    return props.lanes.map((lane) => ({
      id: lane.id,
      label: lane.label,
      events: end === null ? [] : lane.events.filter((event) =>
        event.endMs >= start && event.endMs - event.durationMs <= end),
    }));
  });
  const eventCount = computed(() => lanes().reduce((count, lane) => count + lane.events.length, 0));
  const stepEvent = (direction: -1 | 1) => {
    const start = startMs();
    const span = duration();
    const current = cursor() ?? (direction < 0 ? Infinity : -Infinity);
    let next = direction < 0 ? -Infinity : Infinity;
    for (const lane of lanes()) {
      for (const event of lane.events) {
        const left = Math.max(start, event.endMs - event.durationMs);
        const right = Math.min(start + span, event.endMs);
        const middle = ((left + right) / 2 - start) / span;
        if (direction < 0 ? middle < current && middle > next : middle > current && middle < next) next = middle;
      }
    }
    if (Number.isFinite(next)) setCursor(next);
  };
  const selected = computed(() => {
    const position = cursor();
    if (position === null) return [];
    const time = startMs() + position * duration();
    const tolerance = width() > 0 ? duration() / width() : 0;
    const rows = [];
    for (const lane of lanes()) {
      let event: GapEvent | undefined;
      let distance = tolerance;
      for (const entry of lane.events) {
        const offset = Math.max(entry.endMs - entry.durationMs - time, time - entry.endMs, 0);
        if (offset === 0) {
          event = entry;
          break;
        }
        if (offset <= distance) {
          distance = offset;
          event = entry;
        }
      }
      if (event) rows.push({ id: lane.id, label: lane.label, event });
    }
    return rows;
  });

  return (
    <Card class="min-w-0 gap-2">
      <CardTitle>{props.title ?? (props.t ? props.t("charts-packet_gaps") : "Packet gaps and drops")}</CardTitle>
      <If when={lanes().length > 0 && props.endMs !== null} else={
        <Text class="text-muted-foreground">{props.emptyLabel ?? (props.t ? props.t("charts-no_receiver_history") : "No receiver history")}</Text>
      }>
        <View class="flex-row gap-2">
          <View class="w-24">
            <Each of={lanes()} key={(lane) => lane.id}>
              {(lane) => (
                <View class="justify-center" style={{ height: LANE_HEIGHT }}>
                  <Text class="truncate text-sm text-card-foreground" accessibilityLabel={lane().label}>
                    {lane().label}
                  </Text>
                </View>
              )}
            </Each>
          </View>
          <View class="min-w-0 flex-1 gap-1">
            <Canvas
              class="bg-muted focus-visible:ring-2 focus-visible:ring-ring"
              style={{ height: LANE_HEIGHT * lanes().length }}
              accessibilityLabel={props.t ? props.t("charts-gap_timeline_label") : "Packet gap timeline. Use the arrow keys to inspect events."}
              focusable={eventCount() > 0}
              captureKeys={["left", "right", "home", "end", "escape"]}
              onLayout={(event) => width.set(event.bounds.size.width)}
              onMouseMove={(event) => setFromX(event.position.x)}
              onMouseLeave={() => setCursor(null)}
              onTouchEnd={(event) => setFromX(event.locationX)}
              onKeyDown={(event) => {
                switch (event.key) {
                  case "ArrowLeft": stepEvent(-1); break;
                  case "ArrowRight": stepEvent(1); break;
                  case "Home": setCursor(0); break;
                  case "End": setCursor(1); break;
                  case "Escape": setCursor(null); break;
                }
              }}
              draw={(cx, size) => {
                const rows = lanes();
                const start = startMs();
                const span = duration();
                const delayed = token("warning");
                const dropped = token("destructive");
                cx.strokeStyle = token("border");
                cx.lineWidth = 1;
                cx.beginPath();
                for (let i = 0; i <= rows.length; i++) {
                  cx.moveTo(0, i * LANE_HEIGHT);
                  cx.lineTo(size.width, i * LANE_HEIGHT);
                }
                for (let i = 0; i <= 4; i++) {
                  cx.moveTo(i * size.width / 4, 0);
                  cx.lineTo(i * size.width / 4, size.height);
                }
                cx.stroke();
                for (let i = 0; i < rows.length; i++) {
                  for (const event of rows[i].events) {
                    const left = Math.max(0, (event.endMs - event.durationMs - start) / span * size.width);
                    const right = Math.min(size.width, (event.endMs - start) / span * size.width);
                    const x = Math.max(0, Math.min(size.width - 2, left));
                    // Drops use a taller bar so the distinction is visible without color.
                    const height = event.packetsLost > 0 ? 16 : 8;
                    cx.fillStyle = event.packetsLost > 0 ? dropped : delayed;
                    cx.fillRect(x, i * LANE_HEIGHT + (LANE_HEIGHT - height) / 2, Math.max(2, right - x), height);
                  }
                }
                const position = cursor();
                if (position !== null) {
                  cx.strokeStyle = token("ring");
                  cx.beginPath();
                  cx.moveTo(position * size.width, 0);
                  cx.lineTo(position * size.width, size.height);
                  cx.stroke();
                }
              }}
            />
            <View class="flex-row justify-between">
              <Text class="text-sm tabular-nums text-muted-foreground">−{props.windowSec} s</Text>
              <Text class="text-sm tabular-nums text-muted-foreground">−{props.windowSec / 2} s</Text>
              <Text class="text-sm text-muted-foreground">{props.t ? props.t("charts-now") : "Now"}</Text>
            </View>
          </View>
        </View>
        <If when={eventCount() > 0} else={<Text class="text-muted-foreground">{props.t ? props.t("charts-no_gaps") : "No observed gaps in this window"}</Text>}>
          <Text class="text-sm tabular-nums text-muted-foreground">
            {props.t
              ? props.t("charts-gaps_summary", { count: eventCount() })
              : `${eventCount()} ${eventCount() === 1 ? "gap" : "gaps"} in this window · Short bars: delayed · Tall bars: dropped`}
          </Text>
          <Each of={selected()} key={(row) => row.id}>
            {(row) => (
              <Text class="text-sm tabular-nums text-card-foreground">
                {row().label}: {row().event.durationMs.toFixed(0)} ms · {row().event.packetsLost > 0
                  ? (props.t ? props.t("charts-packets_dropped", { count: row().event.packetsLost }) : `${row().event.packetsLost} dropped`)
                  : (props.t ? props.t("charts-no_confirmed_loss") : "no confirmed packet loss")}
              </Text>
            )}
          </Each>
        </If>
      </If>
    </Card>
  );
}
