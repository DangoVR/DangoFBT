import { computed, signal, Text, View } from "nsh";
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
}

export function DriverUpdateDialog(props: DriverUpdateDialogProps) {
  const warning = signal<DriverWarning>("");
  const error = signal("");
  const busy = signal(false);

  const check = async () => {
    if (busy()) return;
    busy.set(true);
    try {
      warning.set(parseDriverWarning(await props.check()));
      error.set("");
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
      warning.set("failed");
    } finally {
      busy.set(false);
    }
  };

  const ignore = async () => {
    const onIgnore = props.ignore;
    if (!onIgnore || busy()) return;
    busy.set(true);
    try {
      await onIgnore();
      error.set("");
      warning.set("");
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      busy.set(false);
    }
  };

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
