import { appInfo, batch, cleanup, computed, effect, Notifications, signal, untracked } from "nsh";
import { Application, GlobalShortcut, isAvailable as isDesktopAvailable, Tray, type MenuItem, type WindowRef } from "nsh/desktop";
import roundedIcon from "../../assets/icons/icon-rounded.png";
import type { EngineStore, ResetKind } from "../store";
import type { Shortcut } from "../pages/settings";
import { AlertDialog } from "../ui";
import { MIN_COUNTDOWN_TICK_TO_END_MS } from "../lib/resetCountdown";
import { resetSoundTypeOf, type DangoFbtAudioController } from "./audio";
import {
  activityBlockerLabel,
  extractBlockingReasons,
  type AppUpdateActivityBlockers,
} from "./updates";

/** Converts SlimeVR keybind token strings (`["CTRL","ALT","SHIFT","Y"]`) into NSH's format (`"ctrl+alt+shift+y"`). */
export function formatNshShortcut(keys: readonly string[]): string | null {
  if (keys.length === 0) return null;
  const parts: string[] = [];
  for (const raw of keys) {
    const token = raw.trim().toUpperCase();
    if (!token) continue;
    switch (token) {
      case "CTRL":
      case "CONTROL": parts.push("ctrl"); break;
      case "ALT":
      case "OPTION": parts.push("alt"); break;
      case "SHIFT": parts.push("shift"); break;
      case "SUPER":
      case "META":
      case "CMD":
      case "COMMAND":
      case "WIN": parts.push("meta"); break;
      default: parts.push(token.toLowerCase()); break;
    }
  }
  return parts.length > 0 ? parts.join("+") : null;
}

export function countConnectedTrackers(store: EngineStore): number {
  let connected = 0;
  for (const key of store.trackerKeys()) {
    const tracker = store.tracker(key);
    if (tracker && tracker.status.kind !== "Disconnected") connected++;
  }
  return connected;
}

export function countTrackerAlerts(store: EngineStore): number {
  let alerts = 0;
  for (const key of store.trackerKeys()) {
    const tracker = store.tracker(key);
    if (tracker && tracker.status.kind === "Error") alerts++;
  }
  return alerts;
}

/**
 * Returns whether the desktop window surface is currently visible on screen
 * (false when minimized to taskbar/Dock, hidden to tray, or moved to background
 * after having entered foreground). Unfocused windows stay mounted so side-monitor
 * previews remain visible, and throttle their redraw rate via `isWindowForeground`.
 */
export function isWindowSurfaceVisible(
  state: { readonly visible: boolean; readonly minimized: boolean; readonly focused?: boolean } | null | undefined,
  appLifecycle: "active" | "inactive" | "background" = "active",
  sawForegroundLifecycle = true,
): boolean {
  if (state && (!state.visible || state.minimized)) return false;
  if (appLifecycle === "background" && sawForegroundLifecycle) return false;
  return true;
}

/**
 * Returns whether the desktop window is actively in the foreground (visible,
 * not minimized, focused, and active). When false while `isWindowSurfaceVisible`
 * is still true, viewports and tracker list updates stay live, capped at 30 FPS / 30 Hz.
 */
export function isWindowForeground(
  state: { readonly visible: boolean; readonly minimized: boolean; readonly focused?: boolean } | null | undefined,
  appLifecycle: "active" | "inactive" | "background" = "active",
  sawForegroundLifecycle = true,
): boolean {
  if (!isWindowSurfaceVisible(state, appLifecycle, sawForegroundLifecycle)) return false;
  if (state?.focused === false) return false;
  if (appLifecycle !== "active" && sawForegroundLifecycle) return false;
  return true;
}

export type ClosePromptMode = "choose" | "connected-warning";
export type ClosePromptAction = "cancel" | "minimize" | "quit";

export interface ClosePromptState {
  readonly mode: ClosePromptMode;
  readonly allowMinimize: boolean;
  readonly canRemember: boolean;
  readonly canDisableWarning: boolean;
  readonly connectedCount: number;
}

export interface DesktopIntegrationOptions {
  store: EngineStore;
  audio: DangoFbtAudioController;
  getWindow: () => WindowRef | null;
  minimizeToTray: () => boolean;
  trayBehaviorConfigured?: () => boolean;
  closeBehavior?: () => "ask" | "minimize" | "quit";
  closeWithSteamVr?: () => boolean;
  /** Runs after SteamVR exits and before `closeWithSteamVr` shuts down the app (e.g. deferred driver registration). */
  beforeSteamVrClose?: () => Promise<void>;
  onChooseMinimizeToTray?: (minimizeToTray: boolean) => void | Promise<void>;
  onDisableConnectedTrackersWarning?: () => void | Promise<void>;
  connectedTrackersWarning: () => boolean;
  shortcuts: () => readonly Shortcut[];
  shortcutRecording: () => boolean;
  mountingKind?: () => "MountingStep" | "MountingPose";
  onShortcutStatus?: (status: Record<string, "registered" | "failed">) => void;
  resetDelaysMs: () => { full: number; yaw: number; mounting: number };
  beforeQuit?: () => Promise<void>;
  quitApp?: () => void;
  /** Whether `Application.restart()` actually relaunches this build (defaults to `!appInfo().development`). */
  canRestart?: () => boolean;
  /** Returns true while an in-app update is installing or handing off to an external installer. */
  isAppUpdateBusy?: () => boolean;
  /** Reads live activity blockers (flashing, recording, calibration) before restarting. */
  readActivityBlockers?: () => Promise<AppUpdateActivityBlockers | null>;
  /** Override for `Application.restart()` in tests. */
  restartApp?: () => void;
  /** Override for the connected-trackers restart confirmation prompt in tests. */
  confirmConnectedRestart?: (connectedCount: number) => Promise<boolean>;
}

export interface DesktopIntegrationHandle {
  handleWindowCloseRequest(): void;
  closePrompt(): ClosePromptState | null;
  closePromptRemember(): boolean;
  setClosePromptRemember(remember: boolean): void;
  closePromptDisableWarning(): boolean;
  setClosePromptDisableWarning(disable: boolean): void;
  resolveClosePrompt(action: ClosePromptAction): void;
  triggerReset(reset: ResetKind, overrideDelayMs?: number): Promise<void>;
  triggerTogglePause(): Promise<void>;
  /** Shuts down the server at most once and always calls `Application.quit()` after a committed update handoff. */
  quitForCommittedUpdate(): Promise<void>;
  /**
   * Gracefully restarts the app (checking active blockers, connected trackers,
   * and update handoffs, then shutting down the server once before calling
   * `Application.restart()`). Returns `false` if cancelled or already busy.
   */
  restartApp(): Promise<boolean>;
  dispose(): void;
}

/**
 * Coordinates desktop OS tray, close-with-connected-trackers confirmation,
 * reset/pause audio cues, and global shortcuts.
 */
export function setupDesktopIntegrations(options: DesktopIntegrationOptions): DesktopIntegrationHandle {
  const { store, audio } = options;
  let promptOpen = false;
  let quitting = false;
  let restartInFlight = false;
  let beforeQuitDone = false;
  let beforeQuitInFlight: Promise<void> | null = null;
  let disposed = false;
  let lastBadge = 0;
  const activeTimers = new Set<ReturnType<typeof setTimeout>>();
  const desktopDisposers: (() => void)[] = [];
  const closePromptState = signal<ClosePromptState | null>(null);
  const closePromptRemember = signal(false);
  const closePromptDisableWarning = signal(false);
  let resolvePendingPrompt: ((result: { action: ClosePromptAction; remember: boolean; disableWarning: boolean }) => void) | null = null;

  function openClosePrompt(state: ClosePromptState): Promise<{ action: ClosePromptAction; remember: boolean; disableWarning: boolean }> {
    return new Promise((resolve) => {
      resolvePendingPrompt = resolve;
      batch(() => {
        closePromptRemember.set(false);
        closePromptDisableWarning.set(false);
        closePromptState.set(state);
      });
    });
  }

  function setClosePromptRemember(remember: boolean) {
    const current = untracked(() => closePromptState());
    if (!current || !current.canRemember) return;
    closePromptRemember.set(remember);
  }

  function setClosePromptDisableWarning(disable: boolean) {
    const current = untracked(() => closePromptState());
    if (!current || !current.canDisableWarning) return;
    closePromptDisableWarning.set(disable);
  }

  function resolveClosePrompt(action: ClosePromptAction) {
    const current = untracked(() => closePromptState());
    const remembered = untracked(() => closePromptRemember());
    const disableWarning = untracked(() => closePromptDisableWarning());
    const resolver = resolvePendingPrompt;
    resolvePendingPrompt = null;
    batch(() => {
      closePromptState.set(null);
      closePromptRemember.set(false);
      closePromptDisableWarning.set(false);
    });
    if (resolver) {
      resolver({
        action,
        remember: Boolean(current?.canRemember && remembered),
        disableWarning: Boolean(current?.canDisableWarning && disableWarning),
      });
    }
  }

  function schedule(fn: () => void, ms: number) {
    const handle = setTimeout(() => {
      activeTimers.delete(handle);
      if (!disposed) fn();
    }, ms);
    activeTimers.add(handle);
    return handle;
  }

  async function triggerReset(reset: ResetKind, overrideDelayMs?: number): Promise<void> {
    const soundType = resetSoundTypeOf(reset);
    const configured = options.resetDelaysMs();
    const defaultDelay = soundType === "full" ? configured.full
      : soundType === "yaw" ? configured.yaw
      : soundType === "mounting" ? configured.mounting
      : 0;
    const delayMs = Math.max(0, overrideDelayMs ?? defaultDelay);
    if (delayMs > 0) {
      if (soundType) {
        audio.playResetInit(soundType);
        for (let sec = 1; delayMs - sec * 1000 >= MIN_COUNTDOWN_TICK_TO_END_MS; sec++) {
          schedule(() => audio.playResetTick(soundType, sec), sec * 1000);
        }
      }
      await new Promise<void>((resolve) => schedule(resolve, delayMs));
      if (disposed) return;
    }
    await store.requestReset(reset);
  }

  async function triggerTogglePause(): Promise<void> {
    const next = !store.trackingPaused();
    await store.setPauseTracking(next);
    audio.playTrackingPause(next);
  }

  function showMainWindow() {
    const win = options.getWindow();
    if (!win) return;
    win.show();
    win.focus();
  }

  function hideMainWindow() {
    if (resolvePendingPrompt) {
      resolveClosePrompt("cancel");
    }
    options.getWindow()?.hide();
  }

  async function runBeforeQuitOnce(): Promise<void> {
    if (beforeQuitDone) return;
    if (!beforeQuitInFlight) {
      beforeQuitInFlight = Promise.resolve()
        .then(() => options.beforeQuit?.())
        .then(() => {
          beforeQuitDone = true;
        })
        .finally(() => {
          beforeQuitInFlight = null;
        });
    }
    await beforeQuitInFlight;
  }

  const exitApplication = () => {
    if (options.quitApp) options.quitApp();
    else Application.quit();
  };

  async function performQuit() {
    if (quitting) return;
    quitting = true;
    try {
      await runBeforeQuitOnce();
    } catch (cause) {
      const detail = cause instanceof Error ? cause.message : String(cause);
      showMainWindow();
      try {
        await AlertDialog.show({
          title: store.t("exit_warning-title"),
          description: detail,
          actions: [{ id: "quit", label: store.t("exit_warning-confirm"), role: "destructive" }],
          closeOnEscape: true,
        });
      } catch {
        // Ignore dialog failures in headless tests without UI windows.
      }
    } finally {
      exitApplication();
    }
  }

  async function quitForCommittedUpdate(): Promise<void> {
    if (quitting) return;
    quitting = true;
    try {
      await runBeforeQuitOnce();
    } catch {
      // Committed updater handoff is already armed; exit regardless so the helper can finish.
    } finally {
      exitApplication();
    }
  }

  function restartSupported(): boolean {
    if (options.canRestart) return options.canRestart();
    return isDesktopAvailable && !appInfo().development;
  }

  async function readAndCheckRestartBlockers(): Promise<AppUpdateActivityBlockers | null> {
    if (options.isAppUpdateBusy?.()) {
      throw new Error(store.t("settings-plugins-restart-blocked_update"));
    }
    const raw = (await options.readActivityBlockers?.()) ?? null;
    if (options.isAppUpdateBusy?.()) {
      throw new Error(store.t("settings-plugins-restart-blocked_update"));
    }
    if (!raw) return null;
    const reasons = extractBlockingReasons(raw, { allowDeferredSteamVr: true });
    if (reasons.length > 0) {
      const reason = reasons.map((kind) => activityBlockerLabel(store.t, kind)).join(", ");
      throw new Error(store.t("settings-about-updates-blocked", { reason }));
    }
    return raw;
  }

  async function restartApp(): Promise<boolean> {
    if (quitting || promptOpen || restartInFlight) return false;
    if (!restartSupported()) {
      throw new Error(store.t("settings-plugins-runtime-dev_restart_hint"));
    }
    restartInFlight = true;
    try {
      const freshBlockers = await readAndCheckRestartBlockers();
      if (quitting) return false;

      const connected = freshBlockers?.connectedTrackers ?? countConnectedTrackers(store);
      if (options.connectedTrackersWarning() && connected > 0) {
        promptOpen = true;
        showMainWindow();
        let confirmed = false;
        try {
          if (options.confirmConnectedRestart) {
            confirmed = await options.confirmConnectedRestart(connected);
          } else {
            const choice = await AlertDialog.show({
              title: store.t("exit_warning-title"),
              description: store.t("exit_warning-description", { count: connected }),
              actions: [
                { id: "cancel", label: store.t("exit_warning-cancel"), role: "cancel" },
                { id: "restart", label: store.t("settings-plugins-runtime-restart"), role: "destructive" },
              ],
              closeOnEscape: true,
            });
            confirmed = choice.action === "restart";
          }
        } finally {
          promptOpen = false;
        }
        if (!confirmed || quitting) return false;
        // Re-check blockers and update activity after confirmation returns.
        await readAndCheckRestartBlockers();
      }

      if (quitting || options.isAppUpdateBusy?.()) {
        if (options.isAppUpdateBusy?.()) {
          throw new Error(store.t("settings-plugins-restart-blocked_update"));
        }
        return false;
      }
      quitting = true;
      try {
        await runBeforeQuitOnce();
      } catch (cause) {
        quitting = false;
        throw cause;
      }
      if (options.restartApp) options.restartApp();
      else Application.restart();
      return true;
    } finally {
      restartInFlight = false;
    }
  }

  async function confirmQuit(allowMinimize: boolean, fromQuitRequest = false) {
    if (promptOpen || quitting) {
      if (fromQuitRequest && !quitting) {
        Application.cancelQuitRequest();
      }
      return;
    }
    const connected = countConnectedTrackers(store);
    if (!options.connectedTrackersWarning() || connected === 0) {
      await performQuit();
      return;
    }
    promptOpen = true;
    showMainWindow();
    let approved = false;
    try {
      const allowMin = allowMinimize && isDesktopAvailable;
      const choice = await openClosePrompt({
        mode: "connected-warning",
        allowMinimize: allowMin,
        canRemember: false,
        canDisableWarning: Boolean(options.onDisableConnectedTrackersWarning),
        connectedCount: connected,
      });
      if (choice.action === "quit") {
        approved = true;
        if (choice.disableWarning) {
          await options.onDisableConnectedTrackersWarning?.();
        }
        await performQuit();
      } else if (choice.action === "minimize") {
        hideMainWindow();
      }
    } finally {
      promptOpen = false;
      if (fromQuitRequest && !approved) {
        Application.cancelQuitRequest();
      }
    }
  }

  function effectiveCloseBehavior(): "ask" | "minimize" | "quit" {
    if (options.closeBehavior) return options.closeBehavior();
    if (options.trayBehaviorConfigured && !options.trayBehaviorConfigured()) return "ask";
    return options.minimizeToTray() ? "minimize" : "quit";
  }

  async function promptCloseChoice() {
    if (promptOpen || quitting) return;
    promptOpen = true;
    showMainWindow();
    try {
      const connectedCount = options.connectedTrackersWarning() ? countConnectedTrackers(store) : 0;
      const choice = await openClosePrompt({
        mode: "choose",
        allowMinimize: true,
        canRemember: Boolean(options.onChooseMinimizeToTray),
        canDisableWarning: false,
        connectedCount,
      });
      if (choice.action === "minimize") {
        if (choice.remember) {
          await options.onChooseMinimizeToTray?.(true);
        }
        hideMainWindow();
      } else if (choice.action === "quit") {
        if (choice.remember) {
          await options.onChooseMinimizeToTray?.(false);
        }
        await performQuit();
      }
    } finally {
      promptOpen = false;
    }
  }

  function handleWindowCloseRequest() {
    if (!isDesktopAvailable || quitting) return;
    const behavior = effectiveCloseBehavior();
    if (promptOpen) {
      if (behavior === "minimize") {
        hideMainWindow();
      } else {
        showMainWindow();
      }
      return;
    }
    if (behavior === "ask") {
      void promptCloseChoice();
      return;
    }
    if (behavior === "minimize") {
      hideMainWindow();
      return;
    }
    void confirmQuit(true);
  }

  function dispatchShortcutAction(shortcut: Shortcut) {
    switch (shortcut.id) {
      case "FULL_RESET":
        void triggerReset({ kind: "Full" }, shortcut.delayMs).catch(() => {});
        break;
      case "YAW_RESET":
        void triggerReset({ kind: "Yaw" }, shortcut.delayMs).catch(() => {});
        break;
      case "MOUNTING_RESET":
        void triggerReset({ kind: options.mountingKind?.() ?? "MountingPose" }, shortcut.delayMs).catch(() => {});
        break;
      case "FEET_MOUNTING_RESET":
        void triggerReset({ kind: "MountingPose", parts: ["LeftFoot", "RightFoot"] }, shortcut.delayMs).catch(() => {});
        break;
      case "PAUSE_TRACKING":
        void triggerTogglePause().catch(() => {});
        break;
    }
  }

  if (isDesktopAvailable) {
    desktopDisposers.push(
      Application.on("reopen", () => showMainWindow()),
      Application.on("secondInstance", () => showMainWindow()),
      Application.on("quit", () => {
        if (quitting) return;
        quitting = true;
        return runBeforeQuitOnce();
      }),
      Application.on("quitRequest", () => {
        void confirmQuit(options.minimizeToTray(), true);
      }),
    );

    effect(() => {
      const interceptSystem = Boolean(options.connectedTrackersWarning() && countConnectedTrackers(store) > 0);
      Application.setQuitRequestOptions?.({ system: interceptSystem });
    });

    let lastSteamVrExitSeq = untracked(() => store.steamvrExitSeq?.() ?? 0);
    let steamVrExitClosing = false;
    effect(() => {
      const enabled = options.closeWithSteamVr?.() === true;
      const seq = store.steamvrExitSeq?.() ?? 0;
      if (!enabled) {
        lastSteamVrExitSeq = seq;
        return;
      }
      if (seq > lastSteamVrExitSeq) {
        lastSteamVrExitSeq = seq;
        if (quitting || steamVrExitClosing) return;
        steamVrExitClosing = true;
        void untracked(async () => {
          try {
            if (options.beforeSteamVrClose) {
              try {
                await options.beforeSteamVrClose();
              } catch {
                // Best-effort deferred SteamVR reconciliation must not block automatic shutdown.
              }
            }
            if (!disposed) {
              await performQuit();
            }
          } finally {
            steamVrExitClosing = false;
          }
        });
      }
    });

    effect(() => {
      const count = countTrackerAlerts(store);
      if (count === lastBadge) return;
      lastBadge = count;
      void Notifications.setBadge(count).catch(() => {});
    });

    // Always register the desktop tray icon (matching upstream Electron), while
    // `minimizeToTray` governs whether closing the window hides to tray vs quits.
    effect(() => {
      const minimizeToTray = effectiveCloseBehavior() === "minimize";
      const paused = store.trackingPaused();
      // Read locale reactively so tray menu labels refresh immediately on locale switch.
      store.locale();
      Application.setQuitMode(minimizeToTray ? "explicit" : "lastWindowClosed");
      const menu: MenuItem[] = [
        { label: store.t("tray_menu-show"), onSelect: showMainWindow },
        { label: store.t("tray_menu-hide"), onSelect: hideMainWindow },
        { type: "separator" },
        { label: store.t("reset-full"), onSelect: () => { void triggerReset({ kind: "Full" }).catch(() => {}); } },
        { label: store.t("reset-yaw"), onSelect: () => { void triggerReset({ kind: "Yaw" }).catch(() => {}); } },
        { label: store.t("reset-mounting"), onSelect: () => { void triggerReset({ kind: options.mountingKind?.() ?? "MountingPose" }).catch(() => {}); } },
        {
          label: store.t(paused ? "tracking-paused" : "tracking-unpaused"),
          checked: paused,
          onSelect: () => { void triggerTogglePause().catch(() => {}); },
        },
        { type: "separator" },
        { label: store.t("tray_menu-quit"), destructive: true, onSelect: () => { void confirmQuit(false); } },
      ];
      Tray.set({
        icon: roundedIcon,
        tooltip: store.t("tray-tooltip"),
        menu,
        onClick: showMainWindow,
      });
    });

    // Register global shortcuts only when bindings or recording state actually change.
    const shortcutSignature = computed(() =>
      options.shortcuts()
        .map((shortcut) => `${shortcut.id}:${formatNshShortcut(shortcut.keys) ?? ""}`)
        .join("|"),
    );
    effect(() => {
      const recording = options.shortcutRecording();
      const signature = shortcutSignature();
      GlobalShortcut.unregisterAll();
      if (recording || !signature) {
        options.onShortcutStatus?.({});
        return;
      }
      const nextStatus: Record<string, "registered" | "failed"> = {};
      for (const entry of signature.split("|")) {
        const sep = entry.indexOf(":");
        const id = sep >= 0 ? entry.slice(0, sep) : "";
        const chord = sep >= 0 ? entry.slice(sep + 1) : "";
        if (!id || !chord) continue;
        void GlobalShortcut.register(chord, () => {
          const latest = untracked(() => options.shortcuts().find((shortcut) => shortcut.id === id));
          if (latest) dispatchShortcutAction(latest);
        })
          .then((ok) => {
            nextStatus[id] = ok === false ? "failed" : "registered";
            options.onShortcutStatus?.({ ...nextStatus });
          })
          .catch(() => {
            nextStatus[id] = "failed";
            options.onShortcutStatus?.({ ...nextStatus });
          });
      }
    });
  }

  const dispose = () => {
    if (disposed) return;
    disposed = true;
    resolveClosePrompt("cancel");
    for (const stop of desktopDisposers.splice(0)) stop();
    for (const timer of activeTimers) clearTimeout(timer);
    activeTimers.clear();
    if (isDesktopAvailable) {
      Tray.set(null);
      GlobalShortcut.unregisterAll();
      if (lastBadge > 0) {
        lastBadge = 0;
        void Notifications.setBadge(0).catch(() => {});
      }
    }
    audio.dispose();
  };
  cleanup(dispose);

  return {
    handleWindowCloseRequest,
    closePrompt: () => closePromptState(),
    closePromptRemember: () => closePromptRemember(),
    setClosePromptRemember,
    closePromptDisableWarning: () => closePromptDisableWarning(),
    setClosePromptDisableWarning,
    resolveClosePrompt,
    triggerReset,
    triggerTogglePause,
    quitForCommittedUpdate,
    restartApp,
    dispose,
  };
}

/** Reads or updates OS login auto-start via NSH `Application`, tolerating dev-mode unavailability. */
export async function syncStartOnBoot(enabled: boolean): Promise<void> {
  if (!isDesktopAvailable) return;
  try {
    await Application.setLaunchAtLogin(enabled);
  } catch (error) {
    const code = typeof error === "object" && error !== null && "code" in error ? String(error.code) : "";
    if (code === "ERR_FEATURE_UNAVAILABLE_ON_PLATFORM") return;
    throw error;
  }
}

export async function readStartOnBoot(): Promise<boolean | null> {
  if (!isDesktopAvailable) return null;
  try {
    return await Application.launchAtLogin();
  } catch {
    return null;
  }
}
