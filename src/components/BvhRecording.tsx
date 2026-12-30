import { platform, signal, Text, View, type JSX } from "nsh";
import type { EngineStore } from "../store";
import { Button, Dialog, Input } from "../ui";

interface BvhRecordingOptions {
  store: EngineStore;
  defaultBvhDirectory?: string | (() => string | undefined);
  chooseBvhPath?: () => Promise<string | null>;
  run: (command: () => Promise<unknown>) => Promise<unknown>;
  busy: () => boolean;
  error: () => string | null;
  clearError: () => void;
  large?: boolean;
}

export function createBvhRecording(options: BvhRecordingOptions) {
  const { store, run, busy } = options;
  const pathDialog = signal(false);
  const bvhPath = signal("");

  async function start(path: string | null) {
    if (path && !store.bvhRecording()) await store.toggleBvhRecording(path);
  }

  function pressRecord() {
    if (busy()) return;
    if (store.bvhRecording()) {
      void run(() => store.toggleBvhRecording());
      return;
    }
    const { defaultBvhDirectory, chooseBvhPath } = options;
    const directory = (typeof defaultBvhDirectory === "function" ? defaultBvhDirectory() : defaultBvhDirectory)?.trim();
    if (directory) {
      const separator = platform.os === "windows" ? "\\" : "/";
      const path = directory.endsWith("/") || directory.endsWith("\\") ? directory : directory + separator;
      void run(() => start(path));
    } else if (chooseBvhPath) {
      void run(async () => start(await chooseBvhPath()));
    } else {
      options.clearError();
      pathDialog.set(true);
    }
  }

  function submit() {
    const path = bvhPath().trim();
    if (!path || busy()) return;
    void run(async () => {
      await start(path);
      pathDialog.set(false);
    });
  }

  function error() {
    const message = options.error() ?? (pathDialog() ? null : store.bvhError?.());
    if (message?.endsWith("failed to open BVH output file") || message?.startsWith("Failed to start BVH recording at ")) {
      return store.t("bvh-open_error");
    }
    return message ?? null;
  }

  function dialog(): JSX.Element {
    const target = options.large ? "min-h-12 min-w-12" : undefined;
    const size = options.large ? "lg" : "md";
    return (
      <Dialog open={pathDialog()} onOpenChange={({ open }) => pathDialog.set(open)} accessibilityLabel={store.t("bvh-save_title")}>
        <Text role="header" class="font-semibold">{store.t("bvh-save_title")}</Text>
        <Input
          testID="bvh-path" class={target}
          accessibilityLabel={store.t("bvh-save_path")}
          placeholder={store.t("bvh-save_path")}
          value={bvhPath()}
          autoCapitalize="none"
          autoCorrect={false}
          onChange={({ value }) => bvhPath.set(value)}
          onSubmit={submit}
        />
        <If when={error()}>{(message) => <Text class="text-destructive" accessibilityLiveRegion="polite">{message()}</Text>}</If>
        <View class="flex-row flex-wrap justify-end gap-2">
          <Button
            testID="bvh-path-cancel" variant="ghost" size={size} class={target}
            label={store.t("reset-reset_all_warning-cancel")}
            onPress={() => pathDialog.set(false)}
          />
          <Button
            testID="bvh-path-start" variant="primary" size={size} class={target}
            label={store.t("bvh-start_recording")} busy={busy()}
            disabled={!bvhPath().trim()}
            onPress={submit}
          />
        </View>
      </Dialog>
    );
  }

  return { pressRecord, error: () => pathDialog() ? null : error(), dialog };
}
