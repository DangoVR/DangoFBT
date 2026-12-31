import { NativeI18n } from "dangofbt-native";
import { computed, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { ChecklistSidebarWidget, createChecklistCollapseState, readChecklist } from "../../pages/checklist";
import { MainLayout } from "../../pages/shell";
import { applyDangoFbtTheme } from "../../themes/presets";
import { createMotionSession, RecordingsPage } from "../../pages/shell/MotionSession";
import { createEngineStore, createRouter, type OverviewDelta, type RouteId, type DangoFbtNativeBridge } from "../../store";

let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
let revision = 1;

const startChecking = host.params.startChecking === true;
const themeId = host.params.theme === "hanami" ? "hanami" : "dango-dark";

const bridge: DangoFbtNativeBridge = {
  onOverview(listener) {
    deliverOverview = listener;
    listener({
      initial: true,
      revisions: { accepted: revision, applied: revision, durable: revision },
      checklistBits: 0,
      checklistChecking: startChecking,
      updatedTrackers: [],
      removedTrackers: [],
    });
    return () => { deliverOverview = null; };
  },
  onUiState(listener) {
    const locale = typeof host.params.locale === "string" ? host.params.locale : "en";
    const update = (nativeHandMissing: number) => {
      listener({ bvhRecording: false, themeId, locale, fastMode: false, nativeHandMissing });
    };
    update(0);
    host.on<number>("nativeHandMissing", update);
    return () => {};
  },
  async dispatchCommand() {
    return { kind: "Applied", acceptedRev: ++revision };
  },
  format: (locale, key, args) => host.params.locale ? NativeI18n.format(locale, key, args) : key,
  formatRich: (_locale, key) => [{ kind: "Text", text: key }],
};

function SidebarAutoCollapseFixture() {
  applyDangoFbtTheme(themeId);
  const store = createEngineStore(bridge);
  const router = createRouter("/", 1280);
  const motion = createMotionSession(
    store.t,
    (action) => action === "recent" ? { entries: [] } : { capture: { phase: "idle" }, replay: { phase: "closed" } },
    async () => null,
  );
  const driverEnabled = signal(!host.params.driverDisabled);
  const details = () => host.params.driverDisabled ? {
    enabledBits: 1 << 12,
    pendingBits: store.checklistBits(),
    publicAdapters: [],
    affectedTrackers: {},
    steamVr: { driverConnected: false, driverInstalled: true, driverBlockedBySafeMode: false, driverEnabled: driverEnabled() },
    standableInstalled: false,
  } : null;
  const report = computed(() => readChecklist({ store, router, details }));
  const checklistCollapse = createChecklistCollapseState(() => report().completion);

  let skeletonMountCount = 0;
  const skeletonMounts = signal(0);

  host.on<number>("checklistBits", (bits) => {
    revision += 1;
    deliverOverview?.({
      initial: false,
      revisions: { accepted: revision, applied: revision, durable: revision },
      checklistBits: bits,
      updatedTrackers: [],
      removedTrackers: [],
    });
  });

  host.on<{ bits: number; checking: boolean }>("checklistUpdate", ({ bits, checking }) => {
    revision += 1;
    deliverOverview?.({
      initial: false,
      revisions: { accepted: revision, applied: revision, durable: revision },
      checklistBits: bits,
      checklistChecking: checking,
      updatedTrackers: [],
      removedTrackers: [],
    });
  });

  host.on<RouteId>("navigate", (route) => {
    router.navigate(route);
  });

  return (
    <MainLayout
      store={store}
      router={router}
      motion={motion}
      skeletonSlot={() => {
        skeletonMountCount += 1;
        const count = skeletonMountCount;
        queueMicrotask(() => skeletonMounts.set(count));
        return <View testID="mock-3d-view" class="flex-1" />;
      }}
      checklistCollapsed={checklistCollapse.collapsed}
      onChecklistCollapsedChange={checklistCollapse.setCollapsed}
      checklistSlot={({ collapsed, onCollapsedChange }) => (
        <ChecklistSidebarWidget
          store={store}
          router={router}
          details={details}
          onEnableSteamVrDriver={async () => { driverEnabled.set(true); }}
          collapsed={collapsed()}
          onCollapsedChange={onCollapsedChange}
        />
      )}
    >
      <If
        when={router.route() === "/recordings"}
        else={(
          <View testID="fixture-content" class="flex-1">
            <Text testID="mock-3d-mounts">{`skeleton-mounts=${skeletonMounts()}`}</Text>
          </View>
        )}
      >
        <RecordingsPage session={motion} router={router} openDirectory={async (path) => {
          const { DesktopShellSession } = await import("dangofbt-desktop-nshm");
          using shell = new DesktopShellSession();
          await shell.revealRecordingDirectory(path);
        }} />
      </If>
    </MainLayout>
  );
}

mount(() => (
  <Window id="main" title="SidebarAutoCollapseFixture">
    <SidebarAutoCollapseFixture />
  </Window>
));
