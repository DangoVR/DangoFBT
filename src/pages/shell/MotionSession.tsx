import { computed, effect, Scroll, signal, Text, View, windowSize, type Accessor } from "nsh";
import { pickSavePath } from "nsh/desktop";
import { Viewport3D } from "../../components/Viewport3D";
import type { Translate } from "../../store";
import { Button, Dialog, IconButton, Slider, Tooltip } from "../../ui";

export interface MotionFiles {
  motionSession?: (action: string, path: string, value: number, end: number) => unknown;
  pickMotionPath?: (title: string) => Promise<string | null>;
}

type Snapshot = {
  capture: {
    phase: "idle" | "starting" | "recording" | "saving" | "saved" | "error";
    elapsedMs: number;
    path: string;
    error: string | null;
  };
  replay: {
    phase: "closed" | "loading" | "paused" | "playing" | "saving" | "error";
    path: string;
    positionMs: number;
    durationMs: number;
    speed: number;
    incomplete: boolean;
    comparison: boolean;
    build: string;
    platform: string;
    trackerCount: number;
    events: { ms: number; label: string }[];
    diagnostics: string;
    error: string | null;
  };
};

type Action = "status" | "record" | "stop" | "open" | "close" | "play" | "pause" | "seek" | "prev" | "next" | "speed" | "excerpt";

function clock(ms: number, precise = true) {
  const minutes = Math.floor(ms / 60000);
  const seconds = String(Math.floor(ms / 1000) % 60).padStart(2, "0");
  return `${minutes}:${seconds}${precise ? `.${String(ms % 1000).padStart(3, "0")}` : ""}`;
}

interface Session {
  t: Translate;
  open: Accessor<boolean>;
  show(): void;
  hide(): void;
  busy: Accessor<boolean>;
  picking: Accessor<boolean>;
  active: Accessor<boolean>;
  recording: Accessor<boolean>;
  reviewing: Accessor<boolean>;
  capture: Accessor<Snapshot["capture"] | undefined>;
  replay: Accessor<Snapshot["replay"] | undefined>;
  status: Accessor<string>;
  failure: Accessor<string>;
  exported: Accessor<boolean>;
  send(action: Action, value?: number, path?: string, end?: number): void;
  choose(action: "open" | "record" | "excerpt", start?: number, end?: number): Promise<void>;
}

export function createMotionSession(
  t: Translate,
  request: NonNullable<MotionFiles["motionSession"]>,
  pick: NonNullable<MotionFiles["pickMotionPath"]>,
  save = pickSavePath,
): Session {
  const open = signal(false);
  const picking = signal(false);
  const failure = signal("");
  const exported = signal(false);
  const state = signal<Snapshot | null>(null);
  const capture = computed(() => state()?.capture);
  const replay = computed(() => state()?.replay);
  const recording = computed(() => capture()?.phase === "recording");
  const active = computed(() => recording() || capture()?.phase === "starting" || capture()?.phase === "saving");
  const reviewing = computed(() => replay()?.phase === "paused" || replay()?.phase === "playing" || replay()?.phase === "saving");
  const busy = computed(() => picking() || replay()?.phase === "saving" || replay()?.phase === "loading");

  function send(action: Action, value = 0, path = "", end = 0) {
    try {
      if (action !== "status") failure.set("");
      const next = request(action, path, value, end) as Snapshot;
      if (replay()?.phase === "saving" && next.replay.phase === "paused" && !next.replay.error) exported.set(true);
      if (action === "excerpt" || action === "open") exported.set(false);
      state.set(next);
    } catch (error) {
      failure.set(error instanceof Error ? error.message : String(error));
    }
  }

  const interval = computed(() => {
    if (open() && (replay()?.phase === "loading" || reviewing())) return 200;
    return active() ? 500 : 0;
  });
  effect(() => {
    const ms = interval();
    if (!ms) return;
    const timer = setInterval(() => send("status"), ms);
    return () => clearInterval(timer);
  });

  async function choose(action: "open" | "record" | "excerpt", start = 0, end = 0) {
    if (busy()) return;
    picking.set(true);
    failure.set("");
    try {
      const path = action === "open" ? await pick(t("motion-open")) : await save({
        title: t(action === "record" ? "motion-record" : "motion-export"),
        fileName: `DangoFBT-${new Date().toISOString().slice(0, 19).replace(/:/g, "-")}.dango`,
        filters: [{ name: "DangoFBT", extensions: ["dango"] }],
      });
      if (path) send(action, start, path, end);
    } catch (error) {
      failure.set(error instanceof Error ? error.message : String(error));
    } finally {
      picking.set(false);
    }
  }

  function show() {
    failure.set("");
    send("status");
    open.set(true);
  }
  function hide() {
    if (picking() || replay()?.phase === "saving") return;
    if (replay() && replay()?.phase !== "closed") send("close");
    open.set(false);
  }
  const status = computed(() => {
    const current = capture();
    if (!current || current.phase === "idle") return "";
    return t(`motion-${current.phase}`, { time: clock(current.elapsedMs, false) });
  });
  return { t, open, show, hide, busy, picking, active, recording, reviewing, capture, replay, status, failure, exported, send, choose };
}

export function MotionStrip(props: { session: Session }) {
  const s = props.session;
  return (
    <If when={s.active() || (!s.open() && (s.failure() || s.capture()?.phase === "error"))}>
      <View class="flex-row items-center justify-center gap-2 bg-background px-2 py-1">
        <Button testID="motion-strip" variant="ghost" size="sm" class="min-w-0 shrink" icon={s.active() ? "record" : "activity"}
          label={s.active() || s.capture()?.phase === "error" ? s.status() : s.failure()} onPress={s.show} />
        <If when={s.recording()}>
          <Button testID="motion-strip-stop" variant="destructive" size="sm" label={s.t("motion-stop")}
            onPress={() => { s.show(); s.send("stop"); }} />
        </If>
      </View>
    </If>
  );
}

export function MotionDialog(props: { session: Session }) {
  const s = props.session;
  const t = s.t;
  return (
    <Dialog open={s.open()} onOpenChange={({ open }) => { if (!open) s.hide(); }}
      accessibilityLabel={t("motion-title")} class={s.reviewing() ? "w-[94%] max-w-[1000px] max-h-[94%]" : "w-[92%] max-w-lg max-h-[94%]"}>
      <View class="flex-row items-center justify-between gap-2">
        <Text role="header" class="min-w-0 shrink text-(length:--type-lg) font-semibold">{t(s.reviewing() ? "motion-review" : "motion-title")}</Text>
        <IconButton testID="motion-close" icon="close" size="sm" variant="ghost" accessibilityLabel={t("titlebar-close")}
          disabled={s.picking() || s.replay()?.phase === "saving"} onPress={s.hide} />
      </View>
      <Scroll class="min-h-0 shrink" contentClass="gap-3">
        <If when={s.reviewing()} else={(
          <View class="gap-3">
            <Text class="text-muted-foreground">{t("motion-privacy")}</Text>
            <If when={s.status()}>
              <Text class="font-medium tabular-nums">{s.status()}</Text>
              <Text style={{ userSelect: "text", writingDirection: "ltr" }} class="text-(length:--type-xs) text-muted-foreground">{s.capture()?.path}</Text>
            </If>
            <If when={s.capture()?.error}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
            <If when={s.active()} else={(
              <View class="flex-row flex-wrap gap-2">
                <If when={s.capture()?.phase === "saved"}>
                  <Button testID="motion-review" variant="primary" icon="play" label={t("motion-review")} disabled={s.busy()}
                    onPress={() => s.send("open", 0, s.capture()!.path)} />
                </If>
                <Button testID="motion-record" icon="record" variant={s.capture()?.phase === "saved" ? "secondary" : "primary"}
                  label={t("motion-record")} disabled={s.busy()} onPress={() => { void s.choose("record"); }} />
                <Button testID="motion-open" icon="folder" busy={s.replay()?.phase === "loading"} disabled={s.busy()}
                  label={t("motion-open")} onPress={() => { void s.choose("open"); }} />
              </View>
            )}>
              <Text>{t("motion-background")}</Text>
              <View class="flex-row flex-wrap gap-2">
                <Button testID="motion-stop" variant="destructive" label={t("motion-stop")} disabled={!s.recording()} onPress={() => s.send("stop")} />
                <Button label={t("motion-hide")} onPress={s.hide} />
              </View>
            </If>
          </View>
        )}>
          <Player session={s} />
        </If>
        <If when={s.failure() || s.replay()?.error}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
      </Scroll>
    </Dialog>
  );
}

function TimeScale(props: { duration: number }) {
  const midpoint = computed(() => Math.round(props.duration / 2));
  return (
    <If when={props.duration > 0}>
      <View class="flex-row justify-between px-2">
        <Each of={[0, 1, 2, 3, 4]}>
          {(tick) => <View class={tick() % 2 ? "w-px h-1 bg-muted-foreground" : "w-px h-2 bg-muted-foreground"} />}
        </Each>
      </View>
      <View class="flex-row items-center tabular-nums text-muted-foreground text-(length:--type-xs)">
        <Text class="flex-1" style={{ writingDirection: "ltr" }}>{clock(0, false)}</Text>
        <If when={props.duration > 1}>
          <Text style={{ writingDirection: "ltr" }}>{clock(midpoint(), midpoint() % 1000 !== 0)}</Text>
        </If>
        <Text class="flex-1 text-end" style={{ writingDirection: "ltr" }}>{clock(props.duration, props.duration % 1000 !== 0)}</Text>
      </View>
    </If>
  );
}

const jumpSeconds = 5;

function Player(props: { session: Session }) {
  const s = props.session;
  const t = s.t;
  const replay = () => s.replay()!;
  const playing = computed(() => replay().phase === "playing");
  const drag = signal<number | null>(null);
  const position = computed(() => drag() ?? replay().positionMs);
  const duration = computed(() => replay().durationMs);
  let resumeAfterDrag = false;

  function seek(ms: number, resume: boolean) {
    const target = Math.max(0, Math.min(ms, duration()));
    s.send("seek", target);
    if (resume && target < duration() && !s.failure() && !replay().error) s.send("play");
  }

  const panel = signal<"events" | "inspect" | "excerpt">("events");
  const start = signal(0);
  const end = signal(replay().durationMs);
  const wide = computed(() => windowSize().width >= 840);
  const height = computed(() => Math.max(200, Math.min(420, windowSize().height * 0.44)));
  return (
    <View class="gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="min-w-0 flex-1 gap-1">
          <Text style={{ numberOfLines: 1, writingDirection: "ltr" }} class="font-medium">{replay().path.split(/[\\/]/).pop()}</Text>
          <Text class="text-muted-foreground text-(length:--type-xs)">{t("motion-info", { count: replay().trackerCount, build: replay().build, platform: replay().platform })}</Text>
        </View>
        <Button size="sm" variant="ghost" label={t("motion-back")} disabled={s.busy()} onPress={() => s.send("close")} />
      </View>
      <If when={replay().incomplete}><Text class="text-destructive">{t("motion-incomplete")}</Text></If>
      <If when={replay().comparison}><Text class="text-muted-foreground">{t("motion-comparison")}</Text></If>
      <View class={wide() ? "flex-row gap-3" : "gap-3"}>
        <View class={wide() ? "min-w-0 flex-1 gap-2" : "gap-2"}>
          <Viewport3D testID="motion-viewport" scene="skeleton" replay t={t} styleMode="mesh" style={{ height: height() }} class="rounded-(--radius) overflow-hidden" />
          <View style={{ direction: "ltr" }}>
            <View class="flex-row flex-wrap justify-between items-center gap-2">
              <Text testID="motion-time" style={{ writingDirection: "ltr" }} class="font-medium tabular-nums">{clock(position())} / {clock(duration())}</Text>
              <Text class="text-muted-foreground text-(length:--type-xs)">{t("motion-offline")}</Text>
            </View>
            <Slider testID="motion-timeline" accessibilityLabel={t("motion-timeline")} value={position()} max={duration()}
              disabled={s.busy() || !duration()}
              onChange={({ value }) => {
                if (drag() == null) {
                  resumeAfterDrag = playing();
                  if (resumeAfterDrag) s.send("pause");
                }
                drag.set(Number(value));
              }}
              onChangeEnd={({ value }) => { seek(Number(value), resumeAfterDrag); drag.set(null); }} />
            <TimeScale duration={duration()} />
          </View>
          <View class="flex-row flex-wrap items-center justify-center gap-1" style={{ direction: "ltr" }}>
            <IconButton testID="motion-prev" size="sm" icon="chevron-left" accessibilityLabel={t("motion-prev")}
              tooltip={<Tooltip label={t("motion-prev")} />} disabled={s.busy()} onPress={() => s.send("prev")} />
            <Button testID="motion-rewind" size="sm" label={t("motion-rewind", { seconds: jumpSeconds })}
              disabled={s.busy() || position() <= 0} onPress={() => seek(position() - jumpSeconds * 1000, playing())} />
            <Button testID="motion-play" size="sm" icon={playing() ? "pause" : "play"} variant="primary" disabled={s.busy() || !duration()}
              label={t(playing() ? "motion-pause" : "motion-play")} onPress={() => s.send(playing() ? "pause" : "play")} />
            <Button testID="motion-forward" size="sm" label={t("motion-forward", { seconds: jumpSeconds })}
              disabled={s.busy() || position() >= duration()} onPress={() => seek(position() + jumpSeconds * 1000, playing())} />
            <IconButton testID="motion-next" size="sm" icon="chevron-right" accessibilityLabel={t("motion-next")}
              tooltip={<Tooltip label={t("motion-next")} />} disabled={s.busy()} onPress={() => s.send("next")} />
          </View>
          <View class="flex-row flex-wrap items-center justify-center gap-1">
            <Text class="text-muted-foreground text-(length:--type-xs)">{t("motion-speed")}</Text>
            <Each of={[0.25, 0.5, 1, 2, 4]}>
              {(rate) => <Button testID={`motion-rate-${rate()}`} size="sm" variant={rate() === replay().speed ? "secondary" : "ghost"}
                selected={rate() === replay().speed} disabled={s.busy()} label={`${rate()}×`} onPress={() => s.send("speed", rate())} />}
            </Each>
          </View>
        </View>
        <View class={wide() ? "w-[40%] gap-2" : "gap-2"}>
          <View class="flex-row flex-wrap gap-1">
            <Each of={["events", "inspect", "excerpt"] as const}>
              {(item) => <Button size="sm" testID={`motion-${item()}`} variant={panel() === item() ? "secondary" : "ghost"} selected={panel() === item()}
                label={t(`motion-${item()}`)} onPress={() => panel.set(item())} />}
            </Each>
          </View>
          <Scroll style={{ maxHeight: height() + 100 }} contentClass="gap-2">
            <If when={panel() === "events"}>
              <If when={!replay().events.length}><Text class="text-muted-foreground">{t("motion-no-events")}</Text></If>
              <Each of={replay().events}>
                {(event, index) => (
                  <Button testID={`motion-event-${index()}`} size="sm" variant="ghost" class="justify-start" disabled={s.busy()}
                    accessibilityLabel={`${clock(event().ms)} ${event().label}`} tooltip={<Tooltip label={event().label} />}
                    onPress={() => s.send("seek", event().ms)}>
                    <Text class="tabular-nums text-primary" style={{ writingDirection: "ltr" }}>{clock(event().ms)}</Text>
                    <Text class="min-w-0 shrink" style={{ numberOfLines: 1 }}>{event().label}</Text>
                  </Button>
                )}
              </Each>
            </If>
            <If when={panel() === "inspect"}>
              <Text testID="motion-diagnostics" class="text-(length:--type-xs) tabular-nums" style={{ userSelect: "text", writingDirection: "ltr" }}>{replay().diagnostics}</Text>
            </If>
            <If when={panel() === "excerpt"}>
              <Text class="text-muted-foreground">{t("motion-privacy")}</Text>
              <Text style={{ writingDirection: "ltr" }} class="tabular-nums font-medium">{clock(start())} – {clock(end())}</Text>
              <Slider style={{ direction: "ltr" }} value={[start(), end()]} min={0} max={duration()} disabled={s.busy()}
                startAccessibilityLabel={t("motion-in")} accessibilityLabel={t("motion-out")}
                onChange={({ value }) => { if (typeof value !== "number") { start.set(value[0]); end.set(value[1]); } }} />
              <View class="flex-row flex-wrap gap-2">
                <Button size="sm" testID="motion-in" label={t("motion-in")} disabled={s.busy() || playing() || position() >= end()} onPress={() => start.set(position())} />
                <Button size="sm" testID="motion-out" label={t("motion-out")} disabled={s.busy() || playing() || position() <= start()} onPress={() => end.set(position())} />
              </View>
              <Button testID="motion-export" label={t("motion-export")} variant="primary" busy={replay().phase === "saving"}
                disabled={s.busy() || start() >= end()} onPress={() => { if (playing()) s.send("pause"); void s.choose("excerpt", start(), end()); }} />
              <If when={s.exported()}><Text testID="motion-exported">{t("motion-exported")}</Text></If>
            </If>
          </Scroll>
        </View>
      </View>
    </View>
  );
}
