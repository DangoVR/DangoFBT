import { cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { Button, Dialog } from "../ui";

type DriverWarning = "" | "running" | "missing" | "failed";

interface WarningView {
  descriptionKey: string;
  canIgnore: boolean;
}

const WARNING_VIEWS: Record<Exclude<DriverWarning, "">, WarningView> = {
  running: {
    descriptionKey: "settings-maintenance-driver-update_running",
    canIgnore: false,
  },
  missing: {
    descriptionKey: "settings-maintenance-driver-update_missing",
    canIgnore: true,
  },
  failed: {
    descriptionKey: "settings-maintenance-driver-update_failed",
    canIgnore: true,
  },
};

function parseDriverWarning(raw: string): DriverWarning {
  if (raw === "" || raw === "running" || raw === "missing" || raw === "failed") {
    return raw;
  }
  return "failed";
}

export interface DriverUpdateDialogProps {
  t: (key: string) => string;
  check: () => Promise<string>;
  ignore?: () => Promise<unknown>;
  /** Increments when SteamVR exits so a deferred driver update retries automatically. */
  steamvrExitSeq?: () => number;
  /** Registers a callback awaited before `closeWithSteamVr` quits so deferred driver updates finish first. */
  onRegisterExitReconcile?: (reconcile: (() => Promise<void>) | null) => void;
}

export function DriverUpdateDialog(props: DriverUpdateDialogProps) {
  const warning = signal<DriverWarning>("");
  const error = signal("");
  const busy = signal(false);
  let disposed = false;
  let deferredForSteamVr = false;
  let pendingExitRetry = false;
  let lastObservedExitSeq: number | null = null;
  let inFlightCheck: Promise<void> | null = null;

  const check = (): Promise<void> => {
    if (disposed) return Promise.resolve();
    if (inFlightCheck) return inFlightCheck;
    busy.set(true);
    const run = (async () => {
      try {
        const parsed = parseDriverWarning(await props.check());
        if (disposed) return;
        deferredForSteamVr = parsed === "running";
        warning.set(parsed);
        error.set("");
      } catch (cause) {
        if (disposed) return;
        deferredForSteamVr = false;
        error.set(cause instanceof Error ? cause.message : String(cause));
        warning.set("failed");
      } finally {
        inFlightCheck = null;
        busy.set(false);
        if (!disposed && pendingExitRetry && deferredForSteamVr) {
          pendingExitRetry = false;
          queueMicrotask(() => {
            if (!disposed && deferredForSteamVr && !untracked(() => busy())) {
              void check();
            }
          });
        }
      }
    })();
    inFlightCheck = run;
    return run;
  };

  const reconcileOnSteamVrExit = async (): Promise<void> => {
    if (disposed) return;
    if (inFlightCheck) {
      await inFlightCheck;
    }
    if (disposed || !deferredForSteamVr) return;
    await check();
  };

  props.onRegisterExitReconcile?.(reconcileOnSteamVrExit);
  cleanup(() => {
    disposed = true;
    props.onRegisterExitReconcile?.(null);
  });

  const ignore = async () => {
    const onIgnore = props.ignore;
    if (disposed || !onIgnore || busy()) return;
    busy.set(true);
    try {
      await onIgnore();
      if (disposed) return;
      deferredForSteamVr = false;
      pendingExitRetry = false;
      error.set("");
      warning.set("");
    } catch (cause) {
      if (disposed) return;
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      busy.set(false);
    }
  };

  effect(() => {
    const seq = props.steamvrExitSeq?.() ?? 0;
    if (lastObservedExitSeq === null) {
      lastObservedExitSeq = seq;
      return;
    }
    if (seq === lastObservedExitSeq) return;
    lastObservedExitSeq = seq;
    if (disposed || !deferredForSteamVr) return;
    if (untracked(() => busy())) {
      pendingExitRetry = true;
      return;
    }
    queueMicrotask(() => {
      if (!disposed && deferredForSteamVr && !untracked(() => busy())) {
        void check();
      }
    });
  });

  void check();

  const view = computed(() => {
    const current = warning();
    return current ? WARNING_VIEWS[current] : null;
  });
  const title = computed(() => props.t("settings-maintenance-driver-update_failed_title"));
  const description = computed(() => {
    const current = view();
    return current ? props.t(current.descriptionKey) : "";
  });
  const showIgnoreHint = computed(() => Boolean(view()?.canIgnore));
  const ignoreHint = computed(() => (
    showIgnoreHint() ? props.t("settings-maintenance-driver-update_ignore_hint") : ""
  ));
  const showIgnoreAction = computed(() => Boolean(props.ignore && showIgnoreHint()));
  const accessibleDescription = computed(() => (
    ignoreHint() ? `${description()} ${ignoreHint()}` : description()
  ));

  return (
    <Dialog
      testID="driver-update-dialog"
      role="alertdialog"
      animation="fade"
      open={Boolean(warning())}
      onOpenChange={({ open }) => { if (!open && !busy()) warning.set(""); }}
      accessibilityLabel={title()}
      accessibilityDescription={accessibleDescription()}
      class="max-w-lg"
    >
      <Text class="text-(length:--type-base) font-semibold text-popover-foreground">{title()}</Text>
      <Text class="text-(length:--type-sm) text-popover-foreground">{description()}</Text>
      <If when={showIgnoreHint()}>
        <Text class="text-(length:--type-sm) text-muted-foreground">{ignoreHint()}</Text>
      </If>
      <If when={Boolean(error())}>
        <Text class="text-(length:--type-xs) text-destructive" accessibilityLiveRegion="polite">{error()}</Text>
      </If>
      <View class="flex-row flex-wrap items-center justify-between gap-2 pt-1">
        <If when={showIgnoreAction()}>
          <Button
            testID="driver-update-ignore"
            variant="ghost"
            label={props.t("settings-maintenance-driver-update_ignore")}
            disabled={busy()}
            onPress={ignore}
          />
        </If>
        <View class="ml-auto flex-row flex-wrap items-center justify-end gap-2">
          <Button
            testID="driver-update-close"
            variant="ghost"
            label={props.t("version_update-close")}
            disabled={busy()}
            onPress={() => warning.set("")}
          />
          <Button
            testID="driver-update-retry"
            variant="primary"
            label={props.t("firmware_tool-retry")}
            disabled={busy()}
            onPress={check}
          />
        </View>
      </View>
    </Dialog>
  );
}
