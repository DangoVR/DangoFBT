import { View, type JSX } from "nsh";
import type { AppRouter, EngineStore } from "../../store";
import { Navbar } from "./Navbar";
import { Sidebar, type SidebarProps } from "./Sidebar";
import { TopBar, type TopBarProps } from "./TopBar";

export interface MainLayoutProps extends Pick<
    SidebarProps,
    "skeletonSlot" | "checklistSlot" | "userHeightMeters" | "skeletonMesh" | "skeletonPreviewVisible"
    | "onResetCamera" | "onToggleSkeletonMesh" | "onToggleSkeletonPreview" | "chooseBvhPath"
    | "defaultBvhDirectory"
  >,
  Pick<TopBarProps, "localIp" | "settingsProfiles" | "userProfiles" | "updateBanner"> {
  store: EngineStore;
  router: AppRouter;
  /** The current route owns its scrolling; resizes don't remount the page. */
  children?: JSX.Element;
}

export function MainLayout(props: MainLayoutProps) {
  const compact = () => props.router.breakpoints().compactShell;

  return (
    <View
      testID="main-layout"
      class="min-h-0 flex-1 bg-muted font-sans text-(length:--type-sm) text-foreground pt-[env(safe-area-inset-top)]"
      onLayout={({ bounds }) => props.router.setWidth(bounds.size.width)}
    >
      <TopBar
        store={props.store}
        router={props.router}
        compact={compact()}
        localIp={props.localIp}
        settingsProfiles={props.settingsProfiles}
        userProfiles={props.userProfiles}
        updateBanner={props.updateBanner}
      />
      <View class={compact() ? "min-h-0 flex-1" : "min-h-0 flex-1 flex-row gap-2 py-2 pr-2"}>
        <If when={!compact()}>
          <Navbar router={props.router} t={props.store.t} />
        </If>
        <View class={compact()
          ? "min-h-0 min-w-0 flex-1 bg-background"
          : "min-h-0 min-w-0 flex-1 overflow-hidden rounded-(--radius) bg-background"}>
          {props.children}
        </View>
        <If when={!compact() && props.router.route() === "/"}>
          <Sidebar
            store={props.store}
            router={props.router}
            skeletonSlot={props.skeletonSlot}
            checklistSlot={props.checklistSlot}
            userHeightMeters={props.userHeightMeters}
            skeletonMesh={props.skeletonMesh}
            skeletonPreviewVisible={props.skeletonPreviewVisible}
            onResetCamera={props.onResetCamera}
            onToggleSkeletonMesh={props.onToggleSkeletonMesh}
            onToggleSkeletonPreview={props.onToggleSkeletonPreview}
            chooseBvhPath={props.chooseBvhPath}
            defaultBvhDirectory={props.defaultBvhDirectory}
          />
        </If>
      </View>
      <If when={compact()}>
        <Navbar router={props.router} t={props.store.t} compact />
      </If>
    </View>
  );
}
