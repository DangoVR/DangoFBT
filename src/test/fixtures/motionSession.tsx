import { NativeI18n } from "dangofbt-native";
import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "../../ui";
import { createRouter } from "../../store";
import { createMotionSession, MotionStrip, RecordingsPage } from "../../pages/shell/MotionSession";

function MotionFixture() {
  const capture = { phase: "idle", elapsedMs: 0, path: "", error: null };
  const replay = {
    phase: "closed", path: "", positionMs: 0, durationMs: 6400, speed: 1,
    incomplete: true, build: "0.1", platform: "linux", trackerCount: 2,
    events: [{ ms: 1250, label: "Mounting calibration" }],
    diagnostics: "Right foot", error: null as string | null,
  };
  const router = createRouter();
  const general = {
    armPercent: 100, legPercent: 100, torsoPercent: 100, shoulderPercent: 100, hipPercent: 100,
    elbowShiftCm: 0, kneeShiftCm: 0, ankleHeightCm: 0, ankleShiftCm: 0, chestShiftCm: 0,
    hipAnchor: "legs" as const, ankleMode: "skeleton" as const,
    chestAnchor: "upper" as const, chestRotationPercent: 0,
  };
  const settings = {
    gameOffsets: () => ({
      ...general, enabled: false, proportionsEnabled: true, pointsEnabled: true, footAnchor: "ankle" as const,
      points: Array.from({ length: 8 }, (_, i) => ({ up: i === 3 ? 2 : 0, forward: 0 })),
    }),
    listGameAvatars: () => ({
      avtr_walk: { ...general, legPercent: 106 },
      avtr_reach: {
        ...general, armPercent: 104, hipAnchor: 35, chestAnchor: "center" as const, chestRotationPercent: 65,
        points: Array.from({ length: 8 }, (_, i) => ({ up: 0, forward: i === 1 ? -3 : 0 })),
      },
    }),
    gameAvatarNames: () => ({
      avtr_walk: "Walking Cat",
    }),
  };
  const missing = "/media/removed/walk.dangofbt_rec";
  const folderTarget = signal("");
  async function openDirectory(path: string) {
    folderTarget.set(path);
    if (path === missing) throw new Error("Directory missing");
  }
  const recordedAtMs = new Date(2026, 0, 23, 8, 5, 9).getTime();
  let entries = host.params.withRecents ? [
    { path: missing, durationMs: 10000, recordedAtMs: recordedAtMs + 60_000 },
    { path: "D:\\captures\\walk.dangofbt_rec", durationMs: 6400, recordedAtMs },
  ] : [];
  const operations = [
    { ms: 1250, label: "Reset(MountingPose)", kind: "reset-mounting" },
    { ms: 4100, label: "smoothingStrength = 0.65" },
    { ms: 4110, label: "Reset(Yaw)", kind: "reset-yaw" },
    { ms: 4120, label: "smoothingStrength = 0.70" },
    { ms: 4130, label: "smoothingStrength = 0.75" },
    { ms: 4140, label: "smoothingStrength = 0.80" },
    { ms: 4150, label: "Reset(Full)", kind: "reset-full" },
    { ms: 6400, label: "SetPauseTracking" },
  ];
  let clipError: string | null = null;
  let first = true;
  const session = createMotionSession(
    (key, args) => NativeI18n.format("en", key, args),
    (action, path, value, end) => {
      switch (action) {
        case "recent": return { entries };
        case "forget":
          entries = entries.filter((entry) => entry.path !== path);
          return { entries };
        case "record": capture.phase = "recording"; capture.path = path; break;
        case "stop":
          capture.phase = "saved";
          capture.elapsedMs = 6400;
          entries = [{ path: capture.path, durationMs: capture.elapsedMs, recordedAtMs }, ...entries];
          break;
        case "open": replay.path = path; replay.positionMs = 0; replay.phase = "loading"; replay.error = null; break;
        case "markers": return replay.path === "walk.dangofbt_rec" ? operations : [];
        case "play":
          if (replay.positionMs >= replay.durationMs) replay.positionMs = 0;
          replay.phase = "playing";
          break;
        case "pause": replay.phase = "paused"; break;
        case "speed": replay.speed = value; break;
        case "seek": replay.phase = "paused"; replay.positionMs = value; break;
        case "prev": replay.phase = "paused"; replay.positionMs = Math.max(0, replay.positionMs - 10); break;
        case "next": replay.phase = "paused"; replay.positionMs = Math.min(replay.durationMs, replay.positionMs + 10); break;
        case "excerpt":
          replay.phase = "saving";
          clipError = value !== 1250 || end !== 1260 ? "Wrong range" : first ? "Disk full" : null;
          first = false;
          break;
        case "status":
          if (replay.phase === "loading" && replay.path === missing) {
            replay.phase = "error";
            replay.error = "File not found";
          } else if (replay.phase === "loading" || replay.phase === "saving") {
            replay.phase = "paused";
            replay.error = clipError;
          }
          break;
        case "close": replay.phase = "closed"; replay.path = ""; replay.error = null; break;
      }
      return { capture: { ...capture }, replay: { ...replay } };
    },
    async () => "walk.dangofbt_rec",
    async () => "take.dangofbt_rec",
  );
  return (
    <View class="flex-1 bg-background text-foreground">
      <If when={router.route() === "/recordings"} else={(
        <View>
          <Button testID="nav-/recordings" label={session.t("navbar-recordings")} onPress={() => router.navigate("/recordings")} />
          <MotionStrip session={session} router={router} />
        </View>
      )}>
        <RecordingsPage session={session} router={router} dateFormat={() => "DD.MM.YYYY"} openDirectory={openDirectory}
          settings={settings} profileEpoch={() => 7} />
      </If>
      <If when={folderTarget()}><Text>{folderTarget()}</Text></If>
    </View>
  );
}

mount(() => <Window id="main" title="Motion"><MotionFixture /></Window>);
