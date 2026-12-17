import { View, type JSX } from "nsh";
import type { AppRouter, EngineStore } from "../../store";
import { Navbar } from "./Navbar";
import { createMotionSession, MotionDialog, MotionStrip, type MotionFiles } from "./MotionSession";
import { Sidebar, type SidebarProps } from "./Sidebar";
import { TopBar, type TopBarProps } from "./TopBar";

export interface MainLayoutProps extends MotionFiles, Pick<
    SidebarProps,
    "skeletonSlot" | "checklistSlot" | "checklistCollapsed" | "onChecklistCollapsedChange"
    | "userHeightMeters" | "skeletonMesh" | "skeletonPreviewVisible"
    | "onResetCamera" | "onToggleSkeletonMesh" | "onToggleSkeletonPreview" | "chooseBvhPath"
    | "defaultBvhDirectory"
  >,
  Pick<TopBarProps, "onWizardHome" | "onLocaleChange" | "localIp" | "settingsProfiles" | "userProfiles" | "updateBanner"> {
  store: EngineStore;
  router: AppRouter;
  /** The current route owns its scrolling; resizes don't remount the page. */
  children?: JSX.Element;
}

export function MainLayout(props: MainLayoutProps) {
  const compact = () => props.router.breakpoints().compactShell;
  const wizard = () => props.router.route().startsWith("/onboarding") && !props.router.alonePage();
  const motion = props.motionSession && props.pickMotionPath
    ? createMotionSession(props.store.t, props.motionSession, props.pickMotionPath)
    : undefined;

  return (
    <View
      testID="main-layout"
      class={`min-h-0 flex-1 ${compact() || wizard() ? "bg-background" : "bg-muted"} text-(length:--type-sm) text-foreground pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)] ${wizard() ? "pb-[env(safe-area-inset-bottom)]" : ""}`}
      onLayout={({ bounds }) => props.router.setWidth(bounds.size.width)}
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
      />
      <If when={motion}>
        {(session) => <MotionStrip session={session()} compactHome={compact() && props.router.route() === "/"} />}
      </If>
      <View class={compact() || wizard() ? "min-h-0 flex-1" : "min-h-0 flex-1 flex-row gap-2 p-2"}>
        <If when={!compact() && !wizard()}>
          <Navbar router={props.router} t={props.store.t} />
        </If>
        <View class={compact() || wizard()
          ? "min-h-0 min-w-0 flex-1 bg-background"
          : "min-h-0 min-w-0 flex-1 overflow-hidden rounded-(--radius) border border-border bg-background"}>
          {props.children}
        </View>
        <If when={!compact() && !wizard() && props.router.route() === "/"}>
          <Sidebar
            store={props.store}
            router={props.router}
            skeletonSlot={props.skeletonSlot}
            checklistSlot={props.checklistSlot}
            checklistCollapsed={props.checklistCollapsed}
            onChecklistCollapsedChange={props.onChecklistCollapsedChange}
            userHeightMeters={props.userHeightMeters}
            skeletonMesh={props.skeletonMesh}
            skeletonPreviewVisible={props.skeletonPreviewVisible}
            onResetCamera={props.onResetCamera}
            onToggleSkeletonMesh={props.onToggleSkeletonMesh}
            onToggleSkeletonPreview={props.onToggleSkeletonPreview}
            chooseBvhPath={props.chooseBvhPath}
            onMotionSession={motion?.show}
            defaultBvhDirectory={props.defaultBvhDirectory}
          />
        </If>
      </View>
      <If when={compact() && !wizard()}>
        <Navbar router={props.router} t={props.store.t} compact />
      </If>
      <If when={motion}>
        {(session) => <MotionDialog session={session()} />}
      </If>
    </View>
  );
}
