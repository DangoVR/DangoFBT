import { computed, linkedSignal, signal, View, windowSize, type JSX } from "nsh";
import type { AppRouter, EngineStore } from "../../store";
import { Navbar } from "./Navbar";
import { MotionStrip, type MotionSession } from "./MotionSession";
import { clampSidebarWidth, Sidebar, SIDEBAR_DEFAULT_WIDTH, SidebarResizeHandle, type SidebarProps } from "./Sidebar";
import { TopBar, type TopBarProps } from "./TopBar";

export interface MainLayoutProps extends Pick<
    SidebarProps,
    "sidebarLayout" | "skeletonSlot" | "checklistSlot" | "checklistCollapsed" | "onChecklistCollapsedChange"
    | "userHeightMeters" | "hasStandingHeight" | "skeletonMesh" | "skeletonPreviewVisible"
    | "skeletonPreviewHeightVisible" | "onResetCamera" | "onToggleSkeletonMesh" | "onToggleSkeletonPreview"
    | "chooseBvhPath" | "defaultBvhDirectory"
  >,
  Pick<TopBarProps, "onWizardHome" | "onLocaleChange" | "localIp" | "settingsProfiles" | "userProfiles" | "updateBanner" | "buildInfo" | "updateIsSwitch" | "availableUpdateVersion" | "onOpenUpdatePrompt" | "announcements" | "dateFormat" | "serialBackground" | "onDisconnectSerial" | "developerMode"> {
  store: EngineStore;
  router: AppRouter;
  motion?: MotionSession;
  /** Whether the desktop Home right sidebar is visible (defaults to true). */
  sidebarVisible?: boolean;
  /** Controlled desktop Home right sidebar width in pixels. */
  sidebarWidth?: number;
  /** Persists a newly committed desktop Home right sidebar width. */
  onSidebarWidthChange?: (width: number) => void;
  /** Optional slim global VR compare bar rendered at the bottom of the shell. */
  bodyCheckBar?: JSX.Element;
  /** The current route owns its scrolling; resizes don't remount the page. */
  children?: JSX.Element;
}

export function MainLayout(props: MainLayoutProps) {
  const compact = () => props.router.breakpoints().compactShell;
  const wizard = () => props.router.route().startsWith("/onboarding") && !props.router.alonePage();
  const showSidebar = () => !compact() && !wizard() && props.router.route() === "/" && props.sidebarVisible !== false;
  const layoutWidth = signal(windowSize().width);
  const localSidebarWidth = linkedSignal(() => props.sidebarWidth ?? SIDEBAR_DEFAULT_WIDTH);
  const dragWidth = signal<number | null>(null);
  let sidebarOnLeft = false;
  const clampCurrentWidth = (requested: number) => clampSidebarWidth(requested, layoutWidth());
  const effectiveSidebarWidth = computed(() =>
    clampCurrentWidth(dragWidth() ?? localSidebarWidth()),
  );

  function commitSidebarWidth(width: number) {
    const clamped = clampCurrentWidth(width);
    dragWidth.set(null);
    localSidebarWidth.set(clamped);
    props.onSidebarWidthChange?.(clamped);
  }

  return (
    <View
      testID="main-layout"
      class={`min-h-0 flex-1 ${compact() || wizard() ? "bg-background" : "bg-muted"} text-(length:--type-sm) text-foreground pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)] ${wizard() ? "pb-[env(safe-area-inset-bottom)]" : ""}`}
      onLayout={({ bounds }) => {
        layoutWidth.set(bounds.size.width);
        props.router.setWidth(bounds.size.width);
      }}
    >
      <TopBar
        store={props.store}
        router={props.router}
        compact={compact()}
        wizardMode={wizard()}
        onWizardHome={props.onWizardHome}
        onLocaleChange={props.onLocaleChange}
        localIp={props.localIp}
        settingsProfiles={props.settingsProfiles}
        userProfiles={props.userProfiles}
        updateBanner={props.updateBanner}
        buildInfo={props.buildInfo}
        updateIsSwitch={props.updateIsSwitch}
        availableUpdateVersion={props.availableUpdateVersion}
        onOpenUpdatePrompt={props.onOpenUpdatePrompt}
        announcements={props.announcements}
        dateFormat={props.dateFormat}
        serialBackground={props.serialBackground}
        onDisconnectSerial={props.onDisconnectSerial}
        developerMode={props.developerMode}
      />
      <If when={props.router.route() === "/recordings" ? undefined : props.motion}>
        {(session) => <MotionStrip session={session()} router={props.router} />}
      </If>
      <View class={compact() || wizard() ? "min-h-0 flex-1" : "min-h-0 flex-1 flex-row gap-2 p-2"}>
        <If when={!compact() && !wizard()}>
          <Navbar router={props.router} t={props.store.t} recordings={!!props.motion} />
        </If>
        <View class="min-h-0 min-w-0 flex-1 flex-row">
          <View
            class={compact() || wizard()
              ? "min-h-0 min-w-0 flex-1 bg-background"
              : "min-h-0 min-w-0 flex-1 overflow-hidden rounded-(--radius) border border-border bg-background"}
            onLayout={({ bounds }) => {
              sidebarOnLeft = bounds.origin.x > 0;
            }}
          >
            {props.children}
          </View>
          <If when={showSidebar()}>
            <SidebarResizeHandle
              t={props.store.t}
              getStartWidth={() => effectiveSidebarWidth()}
              clampWidth={clampCurrentWidth}
              widthDelta={(dx) => (sidebarOnLeft ? dx : -dx)}
              onDrag={(width) => dragWidth.set(width)}
              onCommit={commitSidebarWidth}
              onCancel={() => dragWidth.set(null)}
              onReset={() => commitSidebarWidth(SIDEBAR_DEFAULT_WIDTH)}
            />
            <Sidebar
              width={effectiveSidebarWidth()}
              sidebarLayout={props.sidebarLayout}
              store={props.store}
              router={props.router}
              skeletonSlot={props.skeletonSlot}
              checklistSlot={props.checklistSlot}
              checklistCollapsed={props.checklistCollapsed}
              onChecklistCollapsedChange={props.onChecklistCollapsedChange}
              userHeightMeters={props.userHeightMeters}
              hasStandingHeight={props.hasStandingHeight}
              skeletonMesh={props.skeletonMesh}
              skeletonPreviewVisible={props.skeletonPreviewVisible}
              skeletonPreviewHeightVisible={props.skeletonPreviewHeightVisible}
              onResetCamera={props.onResetCamera}
              onToggleSkeletonMesh={props.onToggleSkeletonMesh}
              onToggleSkeletonPreview={props.onToggleSkeletonPreview}
              chooseBvhPath={props.chooseBvhPath}
              defaultBvhDirectory={props.defaultBvhDirectory}
            />
          </If>
        </View>
      </View>
      {props.bodyCheckBar}
      <If when={compact() && !wizard()}>
        <Navbar router={props.router} t={props.store.t} recordings={!!props.motion} compact />
      </If>
    </View>
  );
}
