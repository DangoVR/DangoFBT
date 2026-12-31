import { cleanup, computed, effect, linkedSignal, Scroll, signal, Text, untracked, View, windowSize, type Accessor } from "nsh";
import { FileDialog } from "nsh/desktop";
import { createViewportCamera, Viewport3D } from "../../components/Viewport3D";
import { formatAvatarDisplay } from "../../lib/avatarDisplay";
import { formatLocalDateTime, type DateFormatPreference } from "../../lib/dateFormat";
import type { AppRouter, ProfileEpoch, Translate } from "../../store";
import { Button, Card, Icon, IconButton, Select, Slider, Tooltip } from "../../ui";
import type { GameProportions, SettingsBackend } from "../settings";
import { MotionMarkers, type MotionMarker } from "./MotionMarkers";

export const RECORDING_EXTENSION = "dangofbt_rec";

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

interface RecordingHistory {
  entries: { path: string; durationMs: number; recordedAtMs: number }[];
  error?: string | null;
}

function fileName(path: string) {
  return path.slice(Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1);
}

export interface MotionSession {
  t: Translate;
  enterPage(): () => void;
  history(action: "recent" | "forget", path?: string): RecordingHistory;
  busy: Accessor<boolean>;
  active: Accessor<boolean>;
  recording: Accessor<boolean>;
  reviewing: Accessor<boolean>;
  capture: Accessor<Snapshot["capture"] | undefined>;
  replay: Accessor<Snapshot["replay"] | undefined>;
  markers: Accessor<readonly MotionMarker[]>;
  status: Accessor<string>;
  failure: Accessor<string>;
  exported: Accessor<boolean>;
  send(action: Action, value?: number, path?: string, end?: number): void;
  choose(action: "open" | "record" | "excerpt", start?: number, end?: number): Promise<void>;
}

export function createMotionSession(
  t: Translate,
  request: (action: string, path: string, value: number, end: number) => unknown,
  pick: (title: string) => Promise<string | null>,
  save: (options: Parameters<typeof FileDialog.saveFile>[0]) => Promise<string | null> = (options) => FileDialog.saveFile(options),
): MotionSession {
  const visible = signal(false);
  const markers = signal<readonly MotionMarker[]>([]);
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
      if (!reviewing() && next.replay.phase === "paused") {
        markers.set(request("markers", "", 0, 0) as MotionMarker[]);
      } else if (reviewing() && (next.replay.phase === "closed" || next.replay.phase === "error")) {
        markers.set([]);
      }
      state.set(next);
    } catch (error) {
      failure.set(error instanceof Error ? error.message : String(error));
    }
  }

  const interval = computed(() => {
    if (replay()?.phase === "saving" || (visible() && (replay()?.phase === "loading" || reviewing()))) return 200;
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
        fileName: `DangoFBT-${new Date().toISOString().slice(0, 19).replace(/:/g, "-")}.${RECORDING_EXTENSION}`,
        filters: [{ name: "DangoFBT", extensions: [RECORDING_EXTENSION] }],
      });
      if (path) send(action, start, path, end);
    } catch (error) {
      failure.set(error instanceof Error ? error.message : String(error));
    } finally {
      picking.set(false);
    }
  }

  function history(action: "recent" | "forget", path = "") {
    return request(action, path, 0, 0) as RecordingHistory;
  }

  function enterPage() {
    send("status");
    visible.set(true);
    return () => {
      visible.set(false);
      if (reviewing() && replay()?.phase !== "saving") send("pause");
    };
  }
  const status = computed(() => {
    const current = capture();
    if (!current || current.phase === "idle") return "";
    return t(`motion-${current.phase}`, { time: clock(current.elapsedMs, false) });
  });
  return { t, enterPage, history, busy, active, recording, reviewing, capture, replay, markers, status, failure, exported, send, choose };
}

export function MotionStrip(props: { session: MotionSession; router: AppRouter }) {
  const s = props.session;
  const show = () => props.router.navigate("/recordings");
  return (
    <If when={s.active() || s.failure() || s.capture()?.phase === "error"}>
      <View class="flex-row items-center justify-center gap-2 bg-background px-2 py-1">
        <Button testID="motion-strip" variant="ghost" size="sm" class="min-w-0 shrink" icon={s.active() ? "record" : "activity"}
          label={s.active() || s.capture()?.phase === "error" ? s.status() : s.failure()} onPress={show} />
        <If when={s.recording()}>
          <Button testID="motion-strip-stop" variant="destructive" size="sm" label={s.t("motion-stop")}
            onPress={() => { s.send("stop"); show(); }} />
        </If>
      </View>
    </If>
  );
}

interface RecordingsPageProps {
  session: MotionSession;
  settings?: Pick<SettingsBackend, "gameOffsets" | "listGameAvatars" | "gameAvatarNames">;
  profileEpoch?: Accessor<ProfileEpoch | null>;
  router: AppRouter;
  openDirectory: (recordingPath: string) => Promise<void>;
  locale?: Accessor<string>;
  dateFormat?: Accessor<DateFormatPreference | undefined>;
}

export function RecordingsPage(props: RecordingsPageProps) {
  const s = props.session;
  const t = s.t;
  cleanup(untracked(s.enterPage));

  return (
    <Scroll testID="recordings-page" class="min-h-0 flex-1 bg-background">
      <View class={`w-full self-center gap-4 p-4 ${s.reviewing() ? "max-w-6xl" : "max-w-3xl"}`}>
        <View class="flex-row items-center gap-2">
          <If when={props.router.canGoBack()}>
            <IconButton testID="motion-back-page" icon="arrow-left" size="sm" accessibilityLabel={t("tracker-rotation-back")}
              onPress={() => props.router.goBack()} />
          </If>
          <Text role="header" class="min-w-0 flex-1 text-(length:--type-xl) font-semibold">
            {t(s.reviewing() ? "motion-review" : "motion-title")}
          </Text>
        </View>
        <If when={s.reviewing()} else={<RecordingChoices {...props} />}>
          <Player session={s} settings={props.settings} profileEpoch={props.profileEpoch} />
        </If>
        <If when={s.failure() || (s.reviewing() && s.replay()?.error)}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
      </View>
    </Scroll>
  );
}

function RecordingChoices(props: RecordingsPageProps) {
  const s = props.session;
  const t = s.t;
  return (
    <View class="gap-4">
      <If when={s.active() || s.capture()?.phase === "error"}>
        <Card class="gap-2">
          <View class="flex-row items-center gap-2">
            <Icon name={s.active() ? "record" : "folder"} size={20} tone={s.active() ? "destructive" : "primary"} />
            <Text class="min-w-0 flex-1 font-semibold tabular-nums">{s.status()}</Text>
          </View>
          <Text style={{ userSelect: "text", writingDirection: "ltr" }} class="text-(length:--type-sm) text-muted-foreground">{s.capture()?.path}</Text>
          <If when={s.active()}>
            <Text>{t("motion-background")}</Text>
            <View class="flex-row flex-wrap gap-2 pt-2">
              <Button testID="motion-hide" variant="primary" label={t("motion-hide")} onPress={() => props.router.navigate("/")} />
              <Button testID="motion-stop" variant="destructive" label={t("motion-stop")} disabled={!s.recording()} onPress={() => s.send("stop")} />
            </View>
          </If>
        </Card>
      </If>
      <If when={s.capture()?.error}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
      <If when={!s.active()}>
        <RecordingFiles {...props} />
      </If>
    </View>
  );
}

function RecordingFiles(props: RecordingsPageProps) {
  const s = props.session;
  const t = s.t;
  const history = signal(untracked(() => s.history("recent")));
  const entries = () => history().entries;
  const recentPath = computed(() => entries().find((entry) => entry.path === s.replay()?.path)?.path);
  const openError = computed(() => {
    const replay = s.replay();
    return replay?.phase === "error" && replay.error
      ? `${t("motion-open-error", { name: fileName(replay.path) })} ${replay.error}` : "";
  });

  function forget(path: string) {
    const next = s.history("forget", path);
    if (!next.error && s.replay()?.path === path) s.send("close");
    history.set(next);
  }

  return (
    <View class="gap-4">
      <View class="gap-3">
        <Each of={["record", "open"] as const}>
          {(action) => (
            <Button testID={`motion-${action()}`} variant="card" class="justify-start gap-4 p-5"
              accessibilityLabel={t(`motion-${action()}`)} accessibilityHint={t(`motion-${action()}-description`)}
              busy={action() === "open" && s.replay()?.phase === "loading" && !recentPath()}
              disabled={s.busy()} onPress={() => { void s.choose(action()); }}>
              <Icon name={action() === "record" ? "record" : "play"} size={26} tone="primary" />
              <View class="min-w-0 flex-1 gap-1">
                <Text class="font-semibold text-(length:--type-base)">{t(`motion-${action()}`)}</Text>
                <Text class="font-normal text-muted-foreground">{t(`motion-${action()}-description`)}</Text>
              </View>
              <Icon name="chevron-right" size={18} tone="muted-foreground" />
            </Button>
          )}
        </Each>
      </View>
      <If when={openError() && !recentPath()}>
        <Text accessibilityLiveRegion="polite" class="text-destructive">{openError()}</Text>
      </If>
      <If when={history().error}>
        <Text accessibilityLiveRegion="polite" class="text-destructive">{history().error}</Text>
        <If when={s.capture()?.phase === "saved" && !entries().some(entry => entry.path === s.capture()?.path)}>
          <Button icon="play" class="self-start" label={t("motion-review")} disabled={s.busy()}
            onPress={() => s.send("open", 0, s.capture()!.path)} />
        </If>
      </If>
      <If when={entries().length > 0}>
        <View testID="motion-recents" class="gap-2 pt-2">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text role="header" class="font-semibold text-(length:--type-base)">{t("motion-recent")}</Text>
            <If when={s.capture()?.phase === "saved" && s.capture()?.path === entries()[0]?.path}>
              <Text class="text-muted-foreground tabular-nums">{s.status()}</Text>
            </If>
          </View>
          <Each of={entries()} key={(entry) => entry.path}>
            {(entry, index) => {
              const path = entry().path;
              const name = fileName(path);
              const directory = path.slice(0, -name.length);
              const recordedAt = computed(() => formatLocalDateTime(
                new Date(entry().recordedAtMs), props.dateFormat?.() ?? "auto", props.locale?.() ?? "en",
              ));
              const loading = () => recentPath() === path && s.replay()?.phase === "loading";
              const removeLabel = () => t("motion-forget", { name });
              const folder = signal<"idle" | "opening" | "failed">("idle");

              async function openFolder() {
                folder.set("opening");
                try {
                  await props.openDirectory(path);
                  folder.set("idle");
                } catch {
                  folder.set("failed");
                }
              }

              return (
                <View class="gap-1 border-t border-border pt-2">
                  <View class="flex-row items-center gap-1">
                    <Button testID={`motion-recent-${index()}`} variant="ghost" class="min-w-0 flex-1 justify-start gap-3 px-2 py-2"
                      accessibilityLabel={`${t("motion-review")}: ${path}, ${recordedAt()}`} tooltip={<Tooltip label={path} />}
                      busy={loading()} disabled={s.busy()} onPress={() => s.send("open", 0, path)}>
                      <If when={!loading()}><Icon name="play" size={18} tone="primary" /></If>
                      <View class="min-w-0 flex-1 gap-0.5">
                        <View class="flex-row items-center gap-3">
                          <Text class="min-w-0 flex-1" style={{ numberOfLines: 1, textOverflow: "ellipsis-middle", writingDirection: "ltr" }}>{name}</Text>
                          <Text class="tabular-nums text-muted-foreground" style={{ writingDirection: "ltr" }}>{clock(entry().durationMs, entry().durationMs < 1000)}</Text>
                        </View>
                        <View class="flex-row items-center gap-3 font-normal text-muted-foreground text-(length:--type-xs)">
                          <Text class="min-w-0 flex-1" style={{ numberOfLines: 1, textOverflow: "ellipsis-start", writingDirection: "ltr" }}>{directory}</Text>
                          <Text class="tabular-nums" style={{ writingDirection: "ltr" }}>{recordedAt()}</Text>
                        </View>
                      </View>
                    </Button>
                    <IconButton testID={`motion-folder-${index()}`} icon="folder"
                      accessibilityLabel={`${t("motion-open-folder")}: ${directory || name}`}
                      tooltip={<Tooltip label={t("motion-open-folder")} />} busy={folder() === "opening"}
                      disabled={s.busy()} onPress={() => { void openFolder(); }} />
                    <IconButton testID={`motion-forget-${index()}`} icon="close" accessibilityLabel={removeLabel()}
                      tooltip={<Tooltip label={removeLabel()} />} disabled={s.busy()} onPress={() => forget(path)} />
                  </View>
                  <If when={folder() === "failed"}>
                    <Text accessibilityLiveRegion="polite" class="text-destructive">{t("motion-folder-error")}</Text>
                  </If>
                  <If when={openError() && recentPath() === path}>
                    <Text accessibilityLiveRegion="polite" class="text-destructive">{openError()}</Text>
                  </If>
                </View>
              );
            }}
          </Each>
        </View>
      </If>
    </View>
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

function Player(props: Pick<RecordingsPageProps, "session" | "settings" | "profileEpoch">) {
  const s = props.session;
  const t = s.t;
  const offsets = computed(() => props.settings?.gameOffsets?.());
  const profiles = computed<{ avatars: Record<string, GameProportions>; error?: string }>(() => {
    const epoch = props.profileEpoch?.();
    const avatars: Record<string, GameProportions> = {};
    if (epoch == null || !props.settings?.listGameAvatars) return { avatars };
    try {
      return { avatars: props.settings.listGameAvatars(epoch) };
    } catch (error) {
      return { avatars, error: error instanceof Error ? error.message : String(error) };
    }
  });
  const choices = computed(() => {
    const names = props.settings?.gameAvatarNames?.();
    return [
      { value: "@general", title: t("game-offsets-general") },
      ...Object.keys(profiles().avatars).sort().map((id) => ({
        value: id,
        title: formatAvatarDisplay(id, names?.[id]),
      })),
    ];
  });
  function comparison(initial: string, firstLabel: string) {
    const selection = linkedSignal<string>(() => {
      props.profileEpoch?.();
      return initial;
    });
    const items = computed(() => [{ value: "@off", title: t(firstLabel) }, ...choices()]);
    const preview = computed(() => {
      const base = offsets();
      const id = selection();
      if (!base || id === "@off") return undefined;
      const proportions = id === "@general" ? base : profiles().avatars[id];
      if (!proportions) return undefined;
      return {
        ...proportions, footAnchor: base.footAnchor, points: base.points, proportionsEnabled: true, pointsEnabled: true,
        bone: "Hip" as const, view: "live" as const, detail: false,
      };
    });
    return { selection, items, preview };
  }
  const a = comparison("@general", "game-offsets-original");
  const b = comparison("@off", "vrc_config-off");
  const camera = createViewportCamera();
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
  const wide = computed(() => windowSize().width >= (b.preview() ? 1100 : 840));
  const height = computed(() => Math.max(200, Math.min(420, windowSize().height * 0.44)));
  return (
    <View class="gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="min-w-0 flex-1 gap-1">
          <Text style={{ numberOfLines: 1, writingDirection: "ltr" }} class="font-medium">{fileName(replay().path)}</Text>
          <Text class="text-muted-foreground text-(length:--type-xs)">{t("motion-info", { count: replay().trackerCount, build: replay().build, platform: replay().platform })}</Text>
        </View>
        <Button testID="motion-back" size="sm" variant="ghost" label={t("motion-back")} disabled={s.busy()} onPress={() => s.send("close")} />
      </View>
      <If when={replay().incomplete}><Text class="text-destructive">{t("motion-incomplete")}</Text></If>
      <If when={replay().comparison}><Text class="text-muted-foreground">{t("motion-comparison")}</Text></If>
      <View class={wide() ? "flex-row gap-3" : "gap-3"}>
        <View class={wide() ? "min-w-0 flex-1 gap-2" : "gap-2"}>
          <If when={offsets()}>
            <View class="flex-row gap-2">
              <Each of={[a, b]}>
                {(slot, index) => {
                  const label = () => `${index() === 0 ? "A" : "B"} · ${t("game-offsets-proportions-enabled")}`;
                  return (
                    <View class="min-w-0 flex-1 gap-1">
                      <Text class="text-(length:--type-sm) font-semibold">{label()}</Text>
                      <Select testID={index() === 0 ? "motion-game-profile" : "motion-game-profile-b"} size="sm"
                        accessibilityLabel={label()} items={slot().items()} value={slot().selection()}
                        onChange={({ value }) => slot().selection.set(value ?? "@off")} />
                    </View>
                  );
                }}
              </Each>
            </View>
            <If when={profiles().error}>
              {(message) => <Text accessibilityLiveRegion="polite" class="text-destructive">{message()}</Text>}
            </If>
          </If>
          <View class="flex-row gap-2">
            <Viewport3D testID="motion-viewport" scene="skeleton" replay replaySide={b.preview() ? "a" : undefined}
              gamePoint={a.preview()} camera={camera} t={t} styleMode="mesh"
              style={{ height: height() }} class="min-w-0 flex-1 rounded-(--radius) overflow-hidden" />
            <If when={b.preview()}>
              <Viewport3D testID="motion-viewport-b" scene="skeleton" replay replaySide="b"
                gamePoint={b.preview()} camera={camera} t={t} styleMode="mesh"
                style={{ height: height() }} class="min-w-0 flex-1 rounded-(--radius) overflow-hidden" />
            </If>
          </View>
          <If when={a.preview() || b.preview()}>
            <View testID="motion-game-legend" class="flex-row flex-wrap items-center justify-center gap-x-3 gap-y-1 text-(length:--type-xs)">
              <View class="flex-row items-center gap-1.5">
                <View class="size-2.5 rounded-full border-2 border-foreground" />
                <Text>{t("game-offsets-original")}</Text>
              </View>
              <View class="flex-row items-center gap-1.5">
                <View class="h-1.5 w-4 rounded-full border border-viewport bg-game-chain" />
                <Text>{t("game-offsets-chain")}</Text>
              </View>
              <View class="flex-row items-center gap-1.5">
                <View class="size-2.5 rounded-full bg-foreground" />
                <Text>{t("game-offsets-points-enabled")}</Text>
              </View>
            </View>
          </If>
          <View style={{ direction: "ltr" }}>
            <MotionMarkers markers={s.markers()} position={position()} duration={duration()} t={t} clock={clock}
              busy={s.busy()} onSeek={(ms) => seek(ms, false)} />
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
                    onPress={() => seek(event().ms, false)}>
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
