import { cleanup, host, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { ManualMountingPage, type ManualMountingUpdate } from "../../pages/calibration/ManualMountingPage";
import { TrackerDetailPage, type TrackerDetailSnapshot, type TrackerDetailSource } from "../../pages/tracker/TrackerDetailPage";
import { createEngineStore, createRouter, type TrackerSummary } from "../../store";

function ManualFixture() {
  const wizard = signal(false);
  const router = createRouter("/tracker/1/1");
  let foot: TrackerSummary = {
    key: { slot: 1, generation: 1 }, rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "sensor", sensorIndex: 0 } },
    status: { kind: "Active", status: "Ok" }, assignedBone: "RightFoot", tps: 60, mountingYawDeg: 90,
  };
  const store = createEngineStore({
    onOverview(listener) {
      listener({ initial: true, profileEpoch: 7, updatedTrackers: [foot], removedTrackers: [] });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() { throw new Error("Unexpected global command"); },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });
  cleanup(store.dispose);
  const mounting = {
    mountingYawDeg: () => foot.mountingYawDeg,
    onSetMountingYaw({ tracker, epoch, yawDeg, fixed }: ManualMountingUpdate) {
      foot = { ...foot, key: tracker, rowRevision: foot.rowRevision + 1, mountingYawDeg: yawDeg, mountingFixed: fixed };
      store.applyDelta({ initial: false, profileEpoch: epoch, updatedTrackers: [foot], removedTrackers: [] });
    },
  };
  host.on("pose", (data) => {
    const pose = data as Pick<TrackerSummary, "rawRotationDeg" | "rotationDeg" | "positionM">;
    foot = { ...foot, ...pose, rowRevision: foot.rowRevision + 1 };
    store.applyDelta({ initial: false, profileEpoch: 7, updatedTrackers: [foot], removedTrackers: [] });
  });
  host.on("setYaw", (data) => {
    const next = data as { mountingYawDeg: number | null; mountingFixed?: boolean };
    foot = {
      ...foot,
      mountingYawDeg: next.mountingYawDeg ?? undefined,
      mountingFixed: next.mountingFixed ?? foot.mountingFixed,
      rowRevision: foot.rowRevision + 1,
    };
    store.applyDelta({ initial: false, profileEpoch: 7, updatedTrackers: [foot], removedTrackers: [] });
  });
  host.on("wizard", () => wizard.set(true));
  const source: TrackerDetailSource<never> = {
    onDetails: (_, publish) => host.on("details", (data) => publish(data as TrackerDetailSnapshot)),
  };
  return (
    <View class="flex-1 bg-background">
      <If when={wizard()} else={
        <TrackerDetailPage store={store} router={router} trackerKey={foot.key} source={source} mounting={mounting} charts={() => <View />} />
      }>
        <ManualMountingPage store={store} router={router} mountingYawDeg={mounting.mountingYawDeg} onSetMountingYaw={mounting.onSetMountingYaw} />
      </If>
    </View>
  );
}

mount(() => <Window id="main" title="Manual mounting"><ManualFixture /></Window>);
