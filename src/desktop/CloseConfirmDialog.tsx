import { Text, View } from "nsh";
import { Button, Checkbox, Dialog } from "../ui";
import type { ClosePromptAction, ClosePromptState } from "./trayAndLifecycle";

export interface CloseConfirmDialogProps {
  t: (key: string, params?: Record<string, string | number>) => string;
  prompt: () => ClosePromptState | null;
  remember: () => boolean;
  onRememberChange: (remember: boolean) => void;
  disableWarning: () => boolean;
  onDisableWarningChange: (disable: boolean) => void;
  onResolve: (action: ClosePromptAction) => void;
}

/** Desktop close/quit confirmation modal with mode-specific preference checkboxes. */
export function CloseConfirmDialog(props: CloseConfirmDialogProps) {
  const title = () => {
    const active = props.prompt();
    if (active?.mode === "connected-warning") return props.t("exit_warning-title");
    return props.t("tray_first_close-title");
  };

  const description = () => {
    const active = props.prompt();
    if (active?.mode === "connected-warning") {
      return props.t("exit_warning-description", { count: active.connectedCount });
    }
    return props.t("tray_first_close-description");
  };

  const minimizeLabel = () => {
    const active = props.prompt();
    if (active?.mode === "connected-warning") return props.t("exit_warning-minimize");
    return props.t("tray_first_close-minimize");
  };

  const quitLabel = () => {
    const active = props.prompt();
    if (active?.mode === "connected-warning") return props.t("exit_warning-confirm");
    return props.t("tray_first_close-quit");
  };

  const inlineConnectedWarning = () => {
    const active = props.prompt();
    if (active?.mode !== "choose" || active.connectedCount <= 0) return null;
    return props.t("exit_warning-description", { count: active.connectedCount });
  };

  return (
    <Dialog
      testID="close-confirm-dialog"
      role="alertdialog"
      animation="fade"
      open={props.prompt() !== null}
      onOpenChange={({ open }) => {
        if (!open && props.prompt() !== null) props.onResolve("cancel");
      }}
      accessibilityLabel={title()}
      accessibilityDescription={description()}
      class="max-w-md"
    >
      <Text class="text-(length:--type-base) font-semibold text-popover-foreground">{title()}</Text>
      <Text class="text-(length:--type-sm) text-muted-foreground">{description()}</Text>
      <If when={inlineConnectedWarning() !== null}>
        <Text testID="close-confirm-connected-warning" class="text-(length:--type-sm) text-muted-foreground">
          {inlineConnectedWarning()}
        </Text>
      </If>
      <If when={Boolean(props.prompt()?.canRemember)}>
        <Checkbox
          testID="close-confirm-remember"
          checked={props.remember()}
          onChange={({ checked }) => props.onRememberChange(checked)}
          label={props.t("tray_first_close-remember")}
        />
      </If>
      <If when={Boolean(props.prompt()?.canDisableWarning)}>
        <Checkbox
          testID="close-confirm-disable-warning"
          checked={props.disableWarning()}
          onChange={({ checked }) => props.onDisableWarningChange(checked)}
          label={props.t("exit_warning-disable")}
        />
      </If>
      <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
        <Button
          testID="close-confirm-cancel"
          variant="ghost"
          label={props.t("exit_warning-cancel")}
          onPress={() => props.onResolve("cancel")}
        />
        <If when={Boolean(props.prompt()?.allowMinimize)}>
          <Button
            testID="close-confirm-minimize"
            variant="secondary"
            label={minimizeLabel()}
            onPress={() => props.onResolve("minimize")}
          />
        </If>
        <Button
          testID="close-confirm-quit"
          variant="destructive"
          label={quitLabel()}
          onPress={() => props.onResolve("quit")}
        />
      </View>
    </Dialog>
  );
}
