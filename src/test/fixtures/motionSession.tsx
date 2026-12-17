import { NativeI18n } from "dangofbt-native";
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { createMotionSession, MotionDialog, MotionStrip } from "../../pages/shell/MotionSession";

function MotionFixture() {
  const capture = { phase: "idle", elapsedMs: 0, path: "", error: null };
  const replay = {
    phase: "closed", path: "", positionMs: 0, durationMs: 6400, speed: 1,
    incomplete: true, build: "0.1", platform: "linux", trackerCount: 2,
    events: [{ ms: 1250, label: "Mounting calibration" }],
    diagnostics: "Right foot", error: null as string | null,
  };
  let clipError: string | null = null;
  let first = true;
  const session = createMotionSession(
    (key, args) => NativeI18n.format("en", key, args),
    (action, path, value, end) => {
      switch (action) {
        case "record": capture.phase = "recording"; capture.path = path; break;
        case "stop": capture.phase = "saved"; capture.elapsedMs = 6400; break;
        case "open": replay.path = path; replay.phase = "loading"; break;
        case "seek": replay.positionMs = value; break;
        case "next": replay.positionMs += 10; break;
        case "excerpt":
          replay.phase = "saving";
          clipError = value !== 1250 || end !== 1260 ? "Wrong range" : first ? "Disk full" : null;
          first = false;
          break;
        case "status":
          if (replay.phase === "loading" || replay.phase === "saving") {
            replay.phase = "paused";
            replay.error = clipError;
          }
          break;
        case "close": replay.phase = "closed"; break;
      }
      return { capture: { ...capture }, replay: { ...replay } };
    },
    async () => "walk.dango",
    async () => "take.dango",
  );
  return (
    <View class="flex-1 bg-background text-foreground">
      <MotionStrip session={session} compactHome />
      <MotionDialog session={session} />
    </View>
  );
}

mount(() => <Window id="main" title="Motion"><MotionFixture /></Window>);
