import { batch, cleanup, computed, Scroll, signal, Text, View } from "nsh";
import { Badge, Button, Card, CardDescription, CardTitle, Input, Progress, Select, Switch } from "../../ui";
import { FirmwareProgress, firmwareTransportLabel } from "./FirmwareProgress";
import { firmwareTargetKey, type FirmwareArtifact, type FirmwareBuildProgress, type FirmwareToolBackend, type TransferProgress } from "./firmwareBackend";

export interface FirmwareToolPageProps {
  backend?: FirmwareToolBackend;
}

const steps = [
  { id: "configure", title: "Configure" }, { id: "build", title: "Build" },
  { id: "target", title: "Choose device" }, { id: "flash", title: "Flash" },
] as const;
type WizardStep = (typeof steps)[number]["id"];
const buildLabels: Record<FirmwareBuildProgress["stage"], string> = {
  queued: "Build queued", compiling: "Compiling firmware", packaging: "Packaging artifacts",
};

/** Build a board-specific image and transfer it to a compatible device using the native host. */
export function FirmwareToolPage(props: FirmwareToolPageProps) {
  const step = signal<WizardStep>("configure");
  const sourceId = signal<string | null>(null);
  const boardId = signal<string | null>(null);
  const imuId = signal<string | null>(null);
  const targetId = signal<string | null>(null);
  const wifiEnabled = signal(false);
  const wifiSsid = signal("");
  const wifiPassword = signal("");
  const artifact = signal<FirmwareArtifact | null>(null);
  const buildProgress = signal<FirmwareBuildProgress>({ stage: "queued" });
  const flashProgress = signal<TransferProgress>({ stage: "queued" });
  const flashLabel = signal("");
  const busy = signal(false);
  const failure = signal<string | null>(null);
  let mounted = true;
  cleanup(() => { mounted = false; });

  const catalog = () => props.backend?.catalog();
  const sources = computed(() => {
    const current = catalog();
    return current?.status === "ready" ? current.sources : [];
  });
  const catalogError = () => {
    const current = catalog();
    return current?.status === "error" ? current.message : null;
  };
  const source = computed(() => sources().find((entry) => entry.id === sourceId()));
  const board = computed(() => source()?.boards.find((entry) => entry.id === boardId()));
  const imu = computed(() => board()?.imus.find((entry) => entry.id === imuId()));
  const sourceItems = computed(() => sources().map((entry) => ({ value: entry.id, title: entry.label })));
  const boardItems = computed(() => source()?.boards.map((entry) => ({ value: entry.id, title: entry.label })) ?? []);
  const imuItems = computed(() => board()?.imus.map((entry) => ({ value: entry.id, title: entry.label })) ?? []);
  const canBuild = () => !!source() && !!board() && (board()!.imus.length === 0 || !!imu());
  const targets = computed(() => {
    const built = artifact();
    return built ? (props.backend?.targets(built.boardId) ?? []).filter((entry) =>
      entry.boardId === built.boardId || (entry.method === "serial" && entry.boardId === null)) : [];
  });
  const targetItems = computed(() => targets().map((entry) => ({ value: firmwareTargetKey(entry), title: `${entry.label} · ${firmwareTransportLabel(entry)}` })));
  const target = computed(() => targets().find((entry) => firmwareTargetKey(entry) === targetId()));
  const wantsWifi = () => target()?.method === "serial" && wifiEnabled();
  const canFlash = () => !!artifact() && !!target() && (!wantsWifi() || wifiSsid().trim().length > 0);
  const stepIndex = computed(() => steps.findIndex((entry) => entry.id === step()));

  function chooseSource(id: string | null) {
    const next = sources().find((entry) => entry.id === id);
    if (!next || id === sourceId()) return;
    batch(() => {
      sourceId.set(next.id);
      const onlyBoard = next.boards.length === 1 ? next.boards[0] : undefined;
      boardId.set(onlyBoard?.id ?? null);
      imuId.set(onlyBoard?.defaultImuId ?? (onlyBoard?.imus.length === 1 ? onlyBoard.imus[0].id : null));
    });
  }

  function chooseBoard(id: string | null) {
    const next = source()?.boards.find((entry) => entry.id === id);
    if (!next || id === boardId()) return;
    batch(() => {
      boardId.set(next.id);
      imuId.set(next.defaultImuId ?? (next.imus.length === 1 ? next.imus[0].id : null));
    });
  }

  async function refreshCatalog() {
    const backend = props.backend;
    if (!backend || busy()) return;
    busy.set(true);
    failure.set(null);
    try {
      await backend.refreshCatalog();
    } catch (cause) {
      if (mounted) failure.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      if (mounted) busy.set(false);
    }
  }

  async function build() {
    const backend = props.backend;
    const chosenSource = source();
    const chosenBoard = board();
    if (!backend || !chosenSource || !chosenBoard || !canBuild() || busy()) return;
    batch(() => {
      busy.set(true);
      artifact.set(null);
      failure.set(null);
      step.set("build");
      buildProgress.set({ stage: "queued" });
    });
    let acceptingProgress = true;
    try {
      const result = await backend.build({ sourceId: chosenSource.id, boardId: chosenBoard.id, imuId: imu()?.id ?? null }, (progress) => {
        if (mounted && acceptingProgress) buildProgress.set(progress);
      });
      if (!mounted) return;
      if (result.boardId !== chosenBoard.id) throw new Error("The build service returned an image for a different board.");
      batch(() => { artifact.set(result); targetId.set(null); step.set("target"); });
    } catch (cause) {
      if (mounted) failure.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      acceptingProgress = false;
      if (mounted) busy.set(false);
    }
  }

  async function flash() {
    const backend = props.backend;
    const built = artifact();
    const device = target();
    if (!backend || !built || !device || !canFlash() || busy()) return;
    const wifi = wantsWifi() ? { ssid: wifiSsid(), password: wifiPassword() } : undefined;
    batch(() => {
      busy.set(true);
      failure.set(null);
      flashLabel.set(device.label);
      flashProgress.set({ stage: "queued" });
      step.set("flash");
    });
    let acceptingProgress = true;
    try {
      await backend.flash({ artifactId: built.id, target: device, wifi }, (progress) => {
        if (mounted && acceptingProgress) flashProgress.set(progress);
      });
      if (!mounted) return;
      if (flashProgress().stage !== "failed") {
        batch(() => { flashProgress.set({ stage: "complete" }); wifiPassword.set(""); });
      }
    } catch (cause) {
      if (mounted) flashProgress.set({ stage: "failed", error: cause instanceof Error ? cause.message : String(cause) });
    } finally {
      acceptingProgress = false;
      if (mounted) busy.set(false);
    }
  }

  function resetWizard() {
    batch(() => {
      artifact.set(null);
      targetId.set(null);
      wifiEnabled.set(false);
      wifiSsid.set("");
      wifiPassword.set("");
      failure.set(null);
      step.set("configure");
    });
  }

  return (
    <Scroll testID="firmware-tool-page" class="min-h-0 flex-1" contentClass="gap-4 pb-4">
      <Text class="text-sm text-muted-foreground">Build firmware for your tracker’s board and IMU, then flash it over a supported connection.</Text>
      <If when={props.backend} else={<Text class="text-sm text-muted-foreground">Firmware building and flashing are unavailable on this host.</Text>}>
        <View class="flex-row flex-wrap items-center gap-2">
          <Each of={steps} key={(entry) => entry.id}>
            {(entry, index) => (
              <Badge label={`${index() + 1}. ${entry().title}${index() === stepIndex() ? " (current)" : ""}`}
                status={index() < stepIndex() || (entry().id === "flash" && flashProgress().stage === "complete" && step() === "flash") ? "ok" : index() === stepIndex() ? "info" : undefined} />
            )}
          </Each>
        </View>
        <If when={step() === "configure"}>
          <Card class="gap-3">
            <CardTitle>Board and IMU</CardTitle>
            <If when={catalog()?.status === "loading"}><CardDescription>Loading firmware sources…</CardDescription></If>
            <If when={catalogError()}>
              <Text class="text-sm text-destructive">{catalogError()}</Text>
              <Button variant="secondary" class="self-start" label="Reload firmware sources" loading={busy()} onPress={refreshCatalog} />
            </If>
            <If when={catalog()?.status === "ready"}>
              <If when={sources().length === 0}><CardDescription>No firmware sources are available.</CardDescription></If>
              <Text class="text-sm text-foreground">Firmware source</Text>
              <Select accessibilityLabel="Firmware source" value={sourceId()} items={sourceItems()} placeholder="Choose a firmware source"
                disabled={sourceItems().length === 0} onChange={({ value }) => chooseSource(value)} />
              <Text class="text-sm text-foreground">Board</Text>
              <Select accessibilityLabel="Board" value={boardId()} items={boardItems()} placeholder="Choose your board"
                disabled={boardItems().length === 0} onChange={({ value }) => chooseBoard(value)} />
              <If when={imuItems().length > 0}>
                <Text class="text-sm text-foreground">IMU</Text>
                <Select accessibilityLabel="IMU" value={imuId()} items={imuItems()} placeholder="Choose an IMU"
                  onChange={({ value }) => imuId.set(value)} />
              </If>
              <Button class="self-start" label="Build firmware" disabled={!canBuild()} onPress={build} />
            </If>
          </Card>
        </If>
        <If when={step() === "build"}>
          <Card class="gap-3">
            <CardTitle>Build firmware</CardTitle>
            <If when={busy()} else={(
              <View class="flex-row flex-wrap gap-2">
                <Button variant="ghost" label="Back to configuration" onPress={() => step.set("configure")} />
                <Button label="Retry build" disabled={!canBuild()} onPress={build} />
              </View>
            )}>
              <Progress value={buildProgress().percent} accessibilityLabel={buildLabels[buildProgress().stage]}>
                <Text class="text-sm text-muted-foreground">{buildLabels[buildProgress().stage]}</Text>
              </Progress>
            </If>
          </Card>
        </If>
        <If when={step() === "target"}>
          <Card class="gap-3">
            <CardTitle>Choose a device</CardTitle>
            <CardDescription>Built image: {artifact()?.label}</CardDescription>
            <If when={targets().length === 0}>
              <CardDescription>No compatible target found. Connect your board by USB or power on an eligible OTA tracker.</CardDescription>
            </If>
            <Select accessibilityLabel="Flash target" items={targetItems()} value={targetId()} placeholder="Choose a device"
              disabled={targetItems().length === 0 || busy()} onChange={({ value }) => targetId.set(value)} />
            <If when={target()?.method === "serial"}>
              <If when={board()?.requiresBootButton}>
                <Text class="text-sm text-warning-text">Put the board into bootloader mode using its boot button before flashing.</Text>
              </If>
              <If when={target()?.boardId === null}>
                <Text class="text-sm text-warning-text">The board type cannot be detected over this port. Check that the connected board matches the image.</Text>
              </If>
              <Switch label="Set up Wi-Fi after flashing" checked={wifiEnabled()} onChange={({ checked }) => {
                batch(() => { wifiEnabled.set(checked); if (!checked) wifiPassword.set(""); });
              }} />
              <If when={wifiEnabled()}>
                <Text class="text-sm text-muted-foreground">Credentials are sent to the tracker over USB, not to the build service.</Text>
                <Text class="text-sm text-foreground">Network name (SSID)</Text>
                <Input accessibilityLabel="Network name (SSID)" value={wifiSsid()} autoCapitalize="none" autoCorrect={false}
                  onChange={({ value }) => wifiSsid.set(value)} />
                <Text class="text-sm text-foreground">Wi-Fi password</Text>
                <Input accessibilityLabel="Wi-Fi password" value={wifiPassword()} masked autoComplete="off"
                  onChange={({ value }) => wifiPassword.set(value)} />
              </If>
            </If>
            <Text class="text-sm text-muted-foreground">Keep the device powered and connected during flashing.</Text>
            <View class="flex-row flex-wrap gap-2">
              <Button variant="ghost" label="Change configuration" onPress={resetWizard} />
              <Button label={target()?.method === "ota" ? "Flash over Wi-Fi" : "Flash over USB"} disabled={!canFlash()} onPress={flash} />
            </View>
          </Card>
        </If>
        <If when={step() === "flash"}>
          <Card class="gap-3">
            <CardTitle>{flashLabel()}</CardTitle>
            <FirmwareProgress targetLabel={flashLabel()} progress={flashProgress()} />
            <If when={!busy() && flashProgress().stage === "failed"}>
              <View class="flex-row flex-wrap gap-2">
                <Button variant="secondary" label="Choose device" onPress={() => step.set("target")} />
                <Button label="Retry flash" disabled={!canFlash()} onPress={flash} />
              </View>
            </If>
            <If when={!busy() && flashProgress().stage === "complete"}>
              <Button class="self-start" label="Build another image" onPress={resetWizard} />
            </If>
          </Card>
        </If>
        <If when={failure()}><Text class="text-sm text-destructive">{failure()}</Text></If>
      </If>
    </Scroll>
  );
}
