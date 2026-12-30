import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Sidebar } from "../../pages/shell/Sidebar";
import { VrModePage } from "../../pages/vr-mode/VrModePage";
import { createEngineStore, createRouter } from "../../store";
import { applyDangoFbtTheme } from "../../themes/presets";

function RecordingFixture() {
  applyDangoFbtTheme("dango-dark");
  const router = createRouter("/", 1280);
  const lastCommand = signal("");
  const picks = signal(0);
  let directory = "";
  let commands = 0;
  let failOnce = host.params.failOnce === true;
  let setRecording: (active: boolean) => void;
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState(listener) {
      setRecording = (bvhRecording) => listener({ bvhRecording, themeId: "dango-dark", locale: "en", fastMode: false });
      setRecording(false);
      return host.on<boolean>("recording", setRecording);
    },
    async dispatchCommand(command) {
      const path = command.kind === "StartBvhRecording" ? ` ${command.path}` : "";
      lastCommand.set(`${++commands} ${command.kind}${path}`);
      if (failOnce) {
        failOnce = false;
        throw new Error("Permission denied");
      }
      setRecording(command.kind === "StartBvhRecording");
      return { kind: "Applied", acceptedRev: commands };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  });
  host.on<string>("directory", (value) => { directory = value; });
  let picked: string | null = null;
  let competing = false;
  host.on<string>("pick", (path) => { picked = path; });
  host.on<boolean>("competing", (active) => { competing = active; });
  const chooseBvhPath = host.params.manual ? undefined : async () => {
    picks.set(picks() + 1);
    if (competing) setRecording(true);
    return picked;
  };
  const props = { store, router, chooseBvhPath, defaultBvhDirectory: () => directory };
  return (
    <View class="flex-1">
      <Text>{lastCommand()}</Text>
      <Text>{`picks ${picks()}`}</Text>
      <View class="flex-1 flex-row">
        <Sidebar {...props} checklistCollapsed={() => true} checklistSlot={<View />} />
        <VrModePage {...props} />
      </View>
    </View>
  );
}

mount(() => <Window id="main" title="BVH"><RecordingFixture /></Window>);
