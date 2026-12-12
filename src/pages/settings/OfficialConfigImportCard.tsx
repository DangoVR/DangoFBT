import { computed, Picker, signal, Text, View } from "nsh";
import type {
  DiscoveredOfficialConfig,
  EngineStore,
  OfficialConfigImporter,
  OfficialImportResult,
  OfficialImportSummary,
} from "../../store";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import { Badge, Button, Icon, Input, Switch } from "../../ui";
import { createAction, SettingsError, SettingsField, SettingsGroup } from "./SettingsControls";

export interface OfficialConfigImportCardProps {
  store: EngineStore;
  importer?: OfficialConfigImporter;
  /** Optional hook for headless tests to supply picked file contents directly. */
  pickConfigFile?: () => Promise<{ name: string; content: string } | null>;
  onImported?: (result: OfficialImportResult) => void;
}

const EYE_HEIGHT_RATIO = 0.936;

async function defaultPickOfficialConfigFile(t: EngineStore["t"]): Promise<{ name: string; content: string } | null> {
  const picked = await Picker.pickFiles({
    filters: [
      { name: "SlimeVR Configuration", extensions: [".yml", ".yaml", ".json"] },
    ],
    multiple: false,
  });
  const first = picked[0];
  if (!first) return null;
  if (first.status !== "read" || !first.file) {
    throw new Error(t("official-import-file_too_large"));
  }
  const content = await first.file.text();
  return { name: first.name || first.file.name || "vrconfig.yml", content };
}

function formatSummaryLine(
  t: EngineStore["t"],
  summary: OfficialImportSummary,
): string {
  const parts: string[] = [];
  if (summary.userHeightM !== null && Number.isFinite(summary.userHeightM)) {
    const standingCm = ((summary.userHeightM / EYE_HEIGHT_RATIO) * 100).toFixed(1);
    parts.push(
      t("official-import-summary-height", {
        heightCm: standingCm,
        bones: summary.customBoneCount,
      }),
    );
  } else if (summary.customBoneCount > 0) {
    parts.push(
      t("official-import-summary-bones_only", {
        bones: summary.customBoneCount,
      }),
    );
  }
  parts.push(
    t("official-import-summary-trackers", {
      assigned: summary.assignedTrackerCount,
      total: summary.totalTrackerCount,
    }),
  );
  const features: string[] = [];
  if (summary.vrcOscEnabled) features.push("VRChat OSC");
  if (summary.vmcEnabled) features.push("VMC");
  if (summary.continuousCalibrationEnabled) features.push(t("settings-sidebar-continuous_calibration"));
  if (features.length > 0) {
    parts.push(features.join(" · "));
  }
  return parts.join(" • ");
}

/**
 * Self-contained card for discovering and importing SlimeVR configurations
 * (`vrconfig.yml` `modelVersion >= 14` and `SlimeVR-Server-rewrite` `v22` JSON profiles/devices).
 */
export function OfficialConfigImportCard(props: OfficialConfigImportCardProps) {
  const t = props.store.t;
  const discovery = createAction();
  const importerAction = createAction();

  const detected = signal<readonly DiscoveredOfficialConfig[]>([]);
  const scannedOnce = signal(false);
  const createNewProfile = signal(true);
  const profileName = signal("imported");
  const manualPath = signal("");
  const lastResult = signal<OfficialImportResult | null>(null);

  const resolveDiscover = () =>
    props.importer?.discoverOfficialConfigs ?? props.store.discoverOfficialConfigs;
  const resolveImportPath = () =>
    props.importer?.importOfficialConfigPath ?? props.store.importOfficialConfigPath;
  const resolveImportContent = () =>
    props.importer?.importOfficialConfigContent ?? props.store.importOfficialConfigContent;

  function refreshDetected() {
    const discover = resolveDiscover();
    if (!discover) {
      scannedOnce.set(true);
      return;
    }
    void discovery.run(async () => {
      const list = await discover();
      detected.set(list);
      scannedOnce.set(true);
    });
  }

  refreshDetected();

  const currentOptions = () => ({
    createNewProfile: createNewProfile(),
    profileName: createNewProfile() ? profileName().trim() || "imported" : null,
  });

  function importDetected(path: string) {
    const runPath = resolveImportPath();
    if (!runPath) return;
    void importerAction.run(async () => {
      lastResult.set(null);
      const res = await runPath(path, currentOptions());
      lastResult.set(res);
      props.onImported?.(res);
    });
  }

  function importManualPath() {
    const path = manualPath().trim();
    const runPath = resolveImportPath();
    if (!path || !runPath) return;
    void importerAction.run(async () => {
      lastResult.set(null);
      const res = await runPath(path, currentOptions());
      lastResult.set(res);
      manualPath.set("");
      props.onImported?.(res);
    });
  }

  const resolvePathPicker = () =>
    !props.pickConfigFile && getPlatformCapabilities().desktopFileDialogs
      ? props.importer?.pickOfficialConfigFile ?? props.store.pickOfficialConfigFile
      : undefined;

  function pickAndImportFile() {
    const runContent = resolveImportContent();
    const runPath = resolveImportPath();
    const pickPath = resolvePathPicker();
    if (pickPath ? !runPath : !runContent) return;
    void importerAction.run(async () => {
      lastResult.set(null);
      const options = currentOptions();
      let res: OfficialImportResult;
      if (pickPath && runPath) {
        const path = await pickPath(t("official-import-choose_file"));
        if (!path) return;
        res = await runPath(path, options);
      } else {
        const picked = props.pickConfigFile
          ? await props.pickConfigFile()
          : await defaultPickOfficialConfigFile(t);
        if (!picked || !runContent) return;
        res = await runContent(picked.name, picked.content, options);
      }
      lastResult.set(res);
      props.onImported?.(res);
    });
  }

  const busy = computed(() => discovery.pending() || importerAction.pending());

  return (
    <SettingsGroup
      title={t("official-import-title")}
      description={t("official-import-description")}
    >
      <SettingsField label={t("official-import-choose_file")}>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            size="sm"
            variant="ghost"
            icon="reset"
            label={t("official-import-rescan")}
            disabled={!resolveDiscover() || busy()}
            onPress={refreshDetected}
          />
          <Button
            size="sm"
            variant="secondary"
            icon="upload"
            label={t("official-import-choose_file")}
            busy={importerAction.pending()}
            testID="official-import-pick"
            disabled={(resolvePathPicker() ? !resolveImportPath() : !resolveImportContent()) || busy()}
            onPress={pickAndImportFile}
          />
        </View>
      </SettingsField>

      <SettingsField
        inlineControl
        label={t("official-import-mode-new_profile")}
        description={t("official-import-mode-new_profile_desc")}
      >
        <Switch
          accessibilityLabel={t("official-import-mode-new_profile")}
          checked={createNewProfile()}
          disabled={busy()}
          onChange={({ checked }) => createNewProfile.set(checked)}
        />
      </SettingsField>

      <If when={createNewProfile()}>
        <SettingsField label={t("official-import-profile_name")}>
          <Input
            size="sm"
            class="w-full sm:w-48"
            value={profileName()}
            placeholder={t("official-import-profile_name_placeholder")}
            accessibilityLabel={t("official-import-profile_name")}
            disabled={busy()}
            onChange={({ value }) => profileName.set(value)}
          />
        </SettingsField>
      </If>

      <View class="gap-2 border-t border-border/60 px-5 py-3.5">
        <Text class="text-(length:--type-xs) font-semibold uppercase text-muted-foreground">
          {t("official-import-detected_heading")}
        </Text>

        <If
          when={detected().length > 0}
          else={
            <Text class="text-(length:--type-xs) text-muted-foreground">
              {t(
                scannedOnce()
                  ? "official-import-detected_empty"
                  : "official-import-detected_scanning",
              )}
            </Text>
          }
        >
          <View class="gap-2">
            <Each of={detected()} key={(item) => item.path}>
              {(item) => (
                <View class="flex-row flex-wrap items-center justify-between gap-3 rounded-(--radius) border border-border bg-muted/50 p-3">
                  <View class="min-w-0 flex-1 gap-1">
                    <View class="min-w-0 flex-row flex-wrap items-center gap-2">
                      <Badge
                        label={
                          item().kind === "vrconfig-yml"
                            ? t("official-import-badge-classic", {
                                version: item().summary.modelVersion ?? 15,
                              })
                            : t("official-import-badge-v22")
                        }
                        status="ok"
                      />
                      <Text class="min-w-0 flex-1 truncate font-mono text-(length:--type-xs) text-muted-foreground">
                        {item().path}
                      </Text>
                    </View>
                    <Text class="text-(length:--type-xs) text-foreground">
                      {formatSummaryLine(t, item().summary)}
                    </Text>
                  </View>
                  <Button
                    size="sm"
                    variant="primary"
                    icon="download"
                    label={t("official-import-action")}
                    busy={importerAction.pending()}
                    disabled={!resolveImportPath() || busy()}
                    onPress={() => importDetected(item().path)}
                  />
                </View>
              )}
            </Each>
          </View>
        </If>
      </View>

      <View class="flex-row flex-wrap items-center gap-2 border-t border-border/60 px-5 py-3.5">
        <Input
          size="sm"
          class="min-w-48 flex-1 font-mono"
          value={manualPath()}
          placeholder={t("official-import-path_placeholder")}
          testID="official-import-path"
          accessibilityLabel={t("official-import-path_placeholder")}
          disabled={busy()}
          onChange={({ value }) => manualPath.set(value)}
        />
        <Button
          size="sm"
          variant="secondary"
          testID="official-import-path-action"
          label={t("official-import-import_path")}
          disabled={!resolveImportPath() || manualPath().trim().length === 0 || busy()}
          busy={importerAction.pending()}
          onPress={importManualPath}
        />
      </View>

      <If when={lastResult()}>
        {(res) => (
          <View testID="official-import-result" class="mx-5 mb-3.5 gap-1.5 rounded-(--radius) border border-ring bg-accent/40 p-3">
            <View class="flex-row items-center justify-between gap-2">
              <View class="min-w-0 flex-1 flex-row items-center gap-2">
                <Icon name="check" size={16} tone="success" />
                <Text class="min-w-0 flex-1 text-(length:--type-sm) font-semibold text-foreground">
                  {t("official-import-result-title", {
                    settingsProfile: res().activeSettingsProfile,
                    userProfile: res().activeUserProfile,
                  })}
                </Text>
              </View>
              <Button
                size="sm"
                variant="ghost"
                label={t("settings-config-hide")}
                onPress={() => lastResult.set(null)}
              />
            </View>
            <Text class="text-(length:--type-xs) text-muted-foreground">
              {formatSummaryLine(t, res().summary)}
            </Text>
          </View>
        )}
      </If>

      <If when={(importerAction.error() ?? discovery.error()) !== null}>
        <View class="px-5 pb-3.5">
          <SettingsError message={importerAction.error() ?? discovery.error()} />
        </View>
      </If>
    </SettingsGroup>
  );
}
