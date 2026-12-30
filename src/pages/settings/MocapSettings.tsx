import { signal, View } from "nsh";
import { createBvhRecording } from "../../components/BvhRecording";
import type { Translate } from "../../store";
import { Button, Input } from "../../ui";
import {
  createAction,
  createSettingsForm,
  SettingResetButton,
  SettingSwitch,
  SettingsError,
  SettingsField,
  SettingsGroup,
  SettingsStatusPill,
  type SettingsForm,
  type SettingsFormProps,
} from "./SettingsControls";

export function MocapModeSwitch(props: { form: SettingsForm; t: Translate }) {
  return (
    <SettingSwitch
      form={props.form} name="mocapMode" defaultValue={false}
      label={props.t("settings-general-fk_settings-self_localization-title")}
      description={props.t("settings-general-fk_settings-self_localization-description")}
    />
  );
}

export function MocapSettings(props: SettingsFormProps & { chooseBvhPath?: () => Promise<string | null> }) {
  const { store } = props;
  const t = store.t;
  const form = createSettingsForm(props);
  const draft = signal<string | null>(null);
  const directory = () => draft() ?? form.value("bvhDirectory") ?? "";
  const action = createAction();
  const recording = createBvhRecording({
    store,
    defaultBvhDirectory: directory,
    chooseBvhPath: props.chooseBvhPath,
    run: action.run,
    busy: action.pending,
    error: action.error,
    clearError: action.clearError,
  });

  function commitDirectory() {
    const next = draft();
    if (next !== null) form.set("bvhDirectory", next.trim(), () => draft.set(null));
  }

  function clearDirectory() {
    draft.set(null);
    form.set("bvhDirectory", "");
  }

  function browseDirectory() {
    const pick = props.settings?.pickBvhDirectory;
    const save = props.settings?.set;
    if (!pick || !save) return;
    void form.run(async () => {
      const path = (await pick())?.trim();
      if (path === undefined) return;
      if (path !== form.value("bvhDirectory")) await save("bvhDirectory", path, store.profileEpoch());
      draft.set(null);
    });
  }

  return (
    <>
      <SettingsGroup title={t("settings-mocap-position_group")}>
        <MocapModeSwitch form={form} t={t} />
        <View class="items-start px-3 pb-3 sm:items-end sm:px-4">
          <Button
            testID="settings-recenter-mocap"
            icon="crosshair"
            size="sm"
            label={t("preview-recenter_mocap")}
            disabled={form.pending()}
            onPress={() => { void form.run(store.recenterMocap); }}
          />
        </View>
      </SettingsGroup>
      <SettingsGroup title={t("settings-mocap-bvh_group")}>
        <SettingsField
          label={t("settings-interface-behavior-bvh_directory")}
          description={t("settings-interface-behavior-bvh_directory-description")}
          resetControl={(
            <SettingResetButton
              modified={Boolean(directory())}
              disabled={form.disabled("bvhDirectory")}
              label={form.resetLabel()}
              onReset={clearDirectory}
            />
          )}
          below={(
            <View class="flex-row flex-wrap items-center gap-2 pt-1">
              <Input
                testID="behavior-bvh-directory-input"
                class="min-w-48 flex-1"
                value={directory()}
                placeholder={t("settings-interface-behavior-bvh_directory-placeholder")}
                accessibilityLabel={t("settings-interface-behavior-bvh_directory-label")}
                autoCapitalize="none"
                autoCorrect={false}
                returnKeyType="done"
                disabled={form.disabled("bvhDirectory")}
                onChange={({ value }) => draft.set(value)}
                onSubmit={commitDirectory}
                onBlur={commitDirectory}
              />
              <If when={props.settings?.pickBvhDirectory !== undefined}>
                <Button
                  testID="behavior-bvh-directory-browse"
                  size="sm"
                  label={t("settings-interface-behavior-bvh_directory-browse")}
                  disabled={form.disabled("bvhDirectory")}
                  onPress={browseDirectory}
                />
              </If>
              <If when={Boolean(directory())}>
                <Button
                  testID="behavior-bvh-directory-clear"
                  variant="ghost"
                  size="sm"
                  label={t("settings-interface-behavior-bvh_directory-clear")}
                  disabled={form.disabled("bvhDirectory")}
                  onPress={clearDirectory}
                />
              </If>
            </View>
          )}
        >
          <View class="flex-row flex-wrap items-center gap-2">
            <If when={store.bvhRecording()}>
              <SettingsStatusPill label={t("bvh-recording")} tone="destructive" />
            </If>
            <Button
              testID="settings-bvh"
              variant={store.bvhRecording() ? "destructive" : "primary"}
              icon={store.bvhRecording() ? undefined : "record"}
              label={t(store.bvhRecording() ? "bvh-stop_recording" : "bvh-start_recording")}
              busy={action.pending()}
              onPress={() => {
                commitDirectory();
                recording.pressRecord();
              }}
            />
          </View>
        </SettingsField>
      </SettingsGroup>
      <SettingsError message={form.error()} />
      <SettingsError message={recording.error()} />
      {recording.dialog()}
    </>
  );
}
