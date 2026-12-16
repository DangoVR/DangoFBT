import { computed, signal, Text, View } from "nsh";
import { Button, Dialog } from "../ui";

export function DriverUpdateDialog(props: {
  t: (key: string) => string;
  check: () => Promise<string>;
}) {
  const warning = signal("");
  const error = signal("");
  const busy = signal(false);
  const check = async () => {
    if (busy()) return;
    busy.set(true);
    try {
      warning.set(await props.check());
      error.set("");
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
      warning.set("failed");
    } finally {
      busy.set(false);
    }
  };
  void check();
  const title = computed(() => props.t("settings-maintenance-driver-title"));
  const description = () => warning() === "running"
    ? props.t("settings-maintenance-driver-update_running")
    : warning() === "missing"
      ? props.t("settings-maintenance-driver-update_missing")
      : props.t("settings-maintenance-driver-update_failed");
  return (
    <Dialog
      testID="driver-update-dialog"
      role="alertdialog"
      animation="fade"
      open={Boolean(warning())}
      onOpenChange={({ open }) => { if (!open) warning.set(""); }}
      accessibilityLabel={title()}
      accessibilityDescription={description()}
      class="max-w-md"
    >
      <Text class="text-(length:--type-base) font-semibold text-popover-foreground">{title()}</Text>
      <Text class="text-(length:--type-sm) text-popover-foreground">{description()}</Text>
      <If when={Boolean(error())}>
        <Text class="text-(length:--type-sm) text-muted-foreground">{error()}</Text>
      </If>
      <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
        <Button testID="driver-update-close" variant="ghost" label={props.t("version_update-close")} onPress={() => warning.set("")} />
        <Button testID="driver-update-retry" label={props.t("firmware_tool-retry")} disabled={busy()} onPress={check} />
      </View>
    </Dialog>
  );
}
