import { cleanup, computed, effect, linkedSignal, Scroll, signal, Text, untracked, View, windowSize, type JSX } from "nsh";
import { trackerGlowStyle } from "../../lib/trackerVelocity";
import type { DeviceMetadata, Translate } from "../../store/types";
import type {
  DeviceManagementController, DownloadedFirmwareFile, FirmwareCandidateSnapshot, FirmwareUpdateKind,
  LocalMatchResult, RemoteFirmwareArtifact, RemoteFirmwareChannel, RemoteFirmwareVersion,
} from "../../store/deviceManagement";
import { Badge, Button, Card, CardDescription, CardFooter, CardTitle, Checkbox, IconButton, Input, Select, Tabs, Tooltip } from "../../ui";
import { trackerGlowMotion } from "../../ui/styles";
import { receiverDisplayName } from "./deviceHelpers";
import type { FirmwareSelectionMap, FirmwareStagedItem, FirmwareWorkspaceState } from "./workspaceState";
import {
  firmwareFailureMessage, firmwareFileName, firmwareInfo, firmwareMethodLabel, FirmwareReviewDialog, firmwareSize,
  discardImage, FirmwareSummary, firmwareTargetId, firmwareTargetKey, sameFirmwareRoute, type FirmwareReviewItem,
} from "./FirmwareReviewDialog";

export interface WirelessOtaPanelProps {
  controller: DeviceManagementController;
  t: Translate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  labelForTracker: (id: string) => string;
  wirelessTrackers: ReadonlyMap<string, { serial: string | null; slot: number; online: boolean }>;
  refreshing: boolean;
  onRefreshReceiver: (serial: string) => void;
  onShowOpenDfu?: () => void;
  pickFirmwareFiles?: (multi: boolean) => Promise<readonly string[]>;
  initialTargetId?: string | null;
  onInitialTargetConsumed?: () => void;
  workspaceState: FirmwareWorkspaceState;
  metadata?: DeviceMetadata;
  velocityFor?: (persistentId: string) => number;
  renderWired?: () => JSX.Element;
  renderQueue?: () => JSX.Element;
  queueAtTop: boolean;
}

type Candidate = FirmwareCandidateSnapshot;
type ReceiverGroup = {
  serial: string;
  name: string;
  wiredOnly: boolean;
  receiver?: Candidate;
  trackers: Candidate[];
  pending: string[];
  offline: string[];
};
type TrackerSection = { version: string; buildDate: string; devices: Candidate[] };
type Download = DownloadedFirmwareFile & { artifactUrl: string };
type FileChoice = { path: string; download?: Download; artifact?: RemoteFirmwareArtifact };
type Action = "single" | "batch" | "versions" | "auto" | "file" | RemoteFirmwareArtifact;

function initialDevice(devices: readonly Candidate[], id: string) {
  const exact = devices.find(device => firmwareTargetId(device) === id);
  if (exact) return exact;
  const raw = devices.filter(device => {
    const key = firmwareTargetId(device);
    if (key.startsWith("hid:")) return key.slice(4).toLowerCase() === id.replace(/[:-]/g, "").toLowerCase();
    if (device.method === "espArduinoOta" && id.startsWith("udp:")) return id.slice(4).replace(/:\d+$/, "") === key;
    return "tracker" in device.target && "wifiUdp" in device.target.tracker && device.target.tracker.wifiUdp.host === id;
  });
  return raw.length === 1 ? raw[0] : undefined;
}

function groupDevices(props: WirelessOtaPanelProps, kind: FirmwareUpdateKind) {
  const groups = new Map<string, ReceiverGroup>();
  const offline = new Set<string>();
  const paired = new Set<string>();
  const wifi: Candidate[] = [];
  const devices: Candidate[] = [];

  function groupFor(serial: string) {
    let group = groups.get(serial);
    if (!group) {
      group = { serial, name: serial, wiredOnly: false, trackers: [], pending: [], offline: [] };
      groups.set(serial, group);
    }
    return group;
  }

  for (const rx of props.controller.snapshot()?.receivers ?? []) {
    if (!rx.online) {
      offline.add(rx.serial);
      continue;
    }
    const group = groupFor(rx.serial);
    group.name = receiverDisplayName(rx, props.metadata);
    const support = rx.capabilities.firmwareUpdate;
    group.wiredOnly = typeof support === "object" && "wiredOnly" in support && support.wiredOnly.kind === "openDfu";
  }
  for (const device of props.controller.firmwareCandidates()) {
    if (device.kind !== kind) continue;
    const target = device.target;
    if (device.method === "espArduinoOta") {
      wifi.push(device);
    } else if (device.method !== "esbOta") {
      continue;
    } else if ("receiver" in target) {
      const serial = target.receiver.serial;
      if (offline.has(serial)) continue;
      groupFor(serial).receiver = device;
    } else if ("tracker" in target && "wireless" in target.tracker) {
      const { persistentId: id, receiverSerial: serial, slot } = target.tracker.wireless;
      if (offline.has(serial)) continue;
      const row = props.wirelessTrackers.get(id);
      if (row?.serial && row.serial !== serial) continue;
      if (row && row.slot >= 0 && row.slot !== slot) continue;
      paired.add(id);
      const group = groupFor(serial);
      if (row && !row.online) {
        group.offline.push(id);
        continue;
      }
      group.trackers.push(device);
    } else {
      continue;
    }
    devices.push(device);
  }
  for (const [id, row] of props.wirelessTrackers) {
    if (!row.serial || paired.has(id)) continue;
    const group = groups.get(row.serial);
    if (group) (row.online ? group.pending : group.offline).push(id);
  }
  // The queue must finish all tracker transfers before any receiver restarts.
  devices.sort((a, b) => Number("receiver" in a.target) - Number("receiver" in b.target));
  return { groups: [...groups.values()], wifi, devices };
}

function trackerSections(trackers: readonly Candidate[], metadata?: DeviceMetadata) {
  const sections = new Map<string, TrackerSection>();
  for (const device of trackers) {
    const { version, buildDate } = firmwareInfo(device, metadata);
    const key = `${version}:${buildDate}`;
    let section = sections.get(key);
    if (!section) {
      section = { version, buildDate, devices: [] };
      sections.set(key, section);
    }
    section.devices.push(device);
  }
  const versionOrder = (version: string) => version.replace(/\d+/g, part => part.padStart(8, "0"));
  return [...sections.values()].sort((a, b) =>
    b.buildDate.localeCompare(a.buildDate) || versionOrder(b.version).localeCompare(versionOrder(a.version)));
}

function matchesBoard(device: Candidate, match: LocalMatchResult) {
  if (!device.boardId || (device.boardId !== match.boardTarget && device.boardId !== match.boardId)) return false;
  return match.esbOtaKind === ("receiver" in device.target ? "receiver" : "tracker");
}

function boardSearchKey(name: string) {
  return name.toLowerCase().replace(/[^a-z0-9]/g, "");
}

function artifactMatchesDevice(file: RemoteFirmwareArtifact, device: Candidate) {
  const board = device.boardId;
  if (!board) return false;
  if (file.matchedBoardTargets?.length) return file.matchedBoardTargets.includes(board);
  const key = boardSearchKey(board.split("/")[0].replace(/_uf2$/i, ""));
  return !!key && boardSearchKey(file.name).includes(key);
}

function candidateVelocity(device: Candidate, velocityFor?: (persistentId: string) => number): number {
  if (!velocityFor || !("tracker" in device.target)) return 0;
  const tracker = device.target.tracker;
  if ("wireless" in tracker) return velocityFor(tracker.wireless.persistentId);
  if ("wifiUdp" in tracker) {
    const id = tracker.wifiUdp.deviceId;
    return id.startsWith("udp:")
      ? velocityFor(id)
      : Math.max(velocityFor(`udp:${id}`), velocityFor(`udp:${id}:0`), velocityFor(id));
  }
  return velocityFor(tracker.directSerial.identity);
}

export function WirelessOtaPanel(props: WirelessOtaPanelProps) {
  const t: Translate = (key, args) => props.t(key, args);
  const wide = computed(() => windowSize().width >= 1024);
  const compact = signal(false);
  const { kind, selection: selected, channel, versions, version, artifacts, query, matching } = props.workspaceState;
  const inventory = computed(() => groupDevices(props, kind()));
  const targets = computed(() => inventory().devices.filter(device => selected().has(firmwareTargetKey(device))));
  const { submitting } = props.workspaceState;
  const wifiSelected = computed(() => targets().some(device => device.method === "espArduinoOta"));
  const mixedBoards = computed(() => targets().some(device => device.boardId !== targets()[0].boardId
    || ("receiver" in device.target) !== ("receiver" in targets()[0].target)));
  const ready = computed(() => targets().flatMap(device => selected().get(firmwareTargetKey(device)) ?? []));
  const review = linkedSignal<readonly FirmwareReviewItem[] | null>(() => { selected(); return null; });
  const problem = signal("");
  const warnings = signal<readonly string[]>([]);
  const action = signal<Action | null>(null);
  const busy = computed(() => submitting() ? "submitting" : action());
  const selectionLocked = computed(() => !!busy() && busy() !== "versions");
  const downloads = signal<readonly Download[]>([]);
  let downloadTarget: Candidate | undefined;
  let pending: Set<Candidate> | null = null;
  let consumed: string | null = null;

  function replaceSelection(next: FirmwareSelectionMap) {
    for (const [key, item] of selected()) {
      if (item && item.imageRef !== next.get(key)?.imageRef && !submitting()?.includes(item)) {
        discardImage(props.controller, item.imageRef);
      }
    }
    selected.set(next);
  }

  function changeSelection(next: FirmwareSelectionMap) {
    replaceSelection(next);
    downloads.set([]);
    warnings.set([]);
    if (action() !== "versions") problem.set("");
  }

  effect(() => {
    const devices = inventory().devices;
    const id = props.initialTargetId;
    untracked(() => {
      if (id !== consumed) consumed = null;
      const initial = id && !consumed ? initialDevice(devices, id) : undefined;
      const current = selected();
      if (!initial && !current.size) return;
      const online = new Map((initial ? [initial] : devices).map(device => [firmwareTargetKey(device), device]));
      if (pending && action() !== "versions") {
        for (const device of pending) {
          const live = online.get(firmwareTargetKey(device));
          if (!live || !sameFirmwareRoute(live, device)) pending.delete(device);
        }
        if (!pending.size) {
          pending = null;
          action.set(null);
        }
      }
      if (downloadTarget && downloads().length) {
        const live = online.get(firmwareTargetKey(downloadTarget));
        if (!live || !sameFirmwareRoute(live, downloadTarget)) downloads.set([]);
      }
      let next: Map<string, FirmwareStagedItem | null> | undefined;
      for (const [key, item] of current) {
        const live = online.get(key);
        if (!live) (next ??= new Map(current)).delete(key);
        else if (item && !sameFirmwareRoute(item.candidate, live)) (next ??= new Map(current)).set(key, null);
      }
      if (initial && id) {
        consumed = id;
        const key = firmwareTargetKey(initial);
        changeSelection(new Map([[key, (next ?? current).get(key) ?? null]]));
        props.onInitialTargetConsumed?.();
      } else if (next) changeSelection(next);
    });
  });
  const channels = computed(() => kind() === "bootloader"
    ? ["bootloaderRelease", "bootloaderCi"] as const : ["release", "trackerCi", "receiverCi"] as const);
  const manualImage = computed(() => kind() === "bootloader" || wifiSelected());
  const entries = computed(() => {
    const scope = targets().length ? targets() : inventory().devices;
    return (artifacts() ?? []).filter(file => file.kind === kind()).map(file => {
      const matches = scope.filter(device => artifactMatchesDevice(file, device));
      const boards = file.matchedBoardTargets?.length ? file.matchedBoardTargets
        : [...new Set(matches.map(device => device.boardId!))];
      return { file, boards, matches };
    });
  });
  const automatic = computed(() => {
    if (kind() === "bootloader" || !targets().length) return [];
    const unique = new Map<string, RemoteFirmwareArtifact>();
    for (const entry of entries()) if (entry.matches.length) unique.set(entry.file.url, entry.file);
    const files = [...unique.values()];
    if (wifiSelected() && (files.length !== 1 || !files[0].matchedBoardTargets?.length || !/\.bin$/i.test(files[0].name))) return [];
    return files;
  });
  const visible = computed(() => {
    const term = query().trim().toLowerCase();
    return entries().filter(entry => (!matching() || entry.matches.length) && entry.file.name.toLowerCase().includes(term));
  });
  let disposed = false;
  cleanup(() => { disposed = true; });

  function finishReview(accepted: boolean) {
    const items = accepted ? submitting() : review();
    if (!items) return;
    const next = new Map(selected());
    for (const item of items) {
      const key = firmwareTargetKey(item.candidate);
      if (next.get(key) === item) next.set(key, null);
    }
    changeSelection(next);
    submitting.set(null);
  }

  function submissionChanged(started: boolean) {
    if (started) {
      submitting.set(review());
      return;
    }
    for (const item of submitting() ?? []) {
      if (selected().get(firmwareTargetKey(item.candidate)) !== item) discardImage(props.controller, item.imageRef);
    }
    submitting.set(null);
  }

  function select(devices: readonly Candidate[], checked: boolean) {
    if (selectionLocked() || !devices.length) return;
    const single = kind() === "bootloader" || devices[0].method === "espArduinoOta" || wifiSelected();
    const next = new Map(single ? undefined : selected());
    for (const device of devices) {
      const key = firmwareTargetKey(device);
      if (checked) next.set(key, selected().get(key) ?? null);
      else next.delete(key);
    }
    changeSelection(next);
  }

  function changeChannel(next: RemoteFirmwareChannel) {
    channel.set(next);
    versions.set(null);
    version.set(null);
    artifacts.set(null);
    downloads.set([]);
    query.set("");
    problem.set("");
  }

  function failure(error: unknown) {
    return firmwareFailureMessage(error instanceof Error ? error.message : String(error), t) || t("devices-fw-prepare-error");
  }

  async function run(request: Action, work: (active: () => boolean) => Promise<void>) {
    if (busy()) return;
    const token = new Set(request === "versions" ? [] : targets());
    pending = token;
    const active = () => !disposed && token === pending;
    action.set(request);
    problem.set("");
    try {
      await work(active);
    } catch (error) {
      if (active()) problem.set(failure(error));
    } finally {
      if (active()) {
        pending = null;
        action.set(null);
      }
    }
  }

  async function prepare(files: readonly FileChoice[], match: boolean, active: () => boolean, notes: string[] = []) {
    const chosen = pending;
    if (!chosen?.size || !active()) return;
    warnings.set([]);
    const used = new Set<string>();
    const byPath = new Map(files.map(file => [file.path, file]));
    const paths = [...byPath.keys()];
    let results: readonly LocalMatchResult[] = [];
    if (match) {
      try {
        results = await props.controller.matchLocalFirmwareBatch(paths, kind());
      } catch (error) {
        if (!active() || paths.length === 1) throw error;
        const valid: LocalMatchResult[] = [];
        for (const path of paths) {
          if (!active()) return;
          try {
            valid.push(...await props.controller.matchLocalFirmwareBatch([path], kind()));
          } catch (cause) {
            if (!active()) return;
            used.add(path);
            notes.push(`${firmwareFileName(path)}: ${failure(cause)}`);
          }
        }
        results = valid;
      }
    }
    if (!active()) return;
    for (const device of chosen) {
      const matches = match ? results.filter(result => {
        if (!matchesBoard(device, result)) return false;
        const artifact = byPath.get(result.path)?.artifact;
        return !artifact || artifactMatchesDevice(artifact, device);
      }) : files;
      if (!matches.length) continue;
      for (const item of matches) used.add(item.path);
      const key = firmwareTargetKey(device);
      const file = byPath.get(matches[0].path);
      if (matches.length !== 1 || !file) {
        notes.push(t("devices-fw-ambiguous", { device: props.labelFor(device) }));
        continue;
      }
      try {
        const imageRef = await props.controller.stageLocalFirmware(device, file.path);
        if (!active() || !chosen.has(device)) {
          discardImage(props.controller, imageRef);
          if (!active()) return;
          continue;
        }
        const remote = file.download;
        replaceSelection(new Map(selected()).set(key, {
          candidate: device, imageRef, imageName: remote?.name ?? firmwareFileName(file.path),
          source: !remote ? "local" : channel() === "release" || channel() === "bootloaderRelease" ? "release" : "ci",
          provenance: remote?.provenance, sha256: remote?.sha256, artifactUrl: remote?.artifactUrl,
        }));
      } catch (error) {
        if (!active()) return;
        if (chosen.has(device)) notes.push(`${props.labelFor(device)}: ${failure(error)}`);
      }
    }
    for (const file of files) {
      if (!used.has(file.path)) notes.push(t("devices-fw-skipped", { name: file.download?.name ?? firmwareFileName(file.path) }));
    }
    warnings.set(notes);
  }

  function local(multi: boolean) {
    const pick = props.pickFirmwareFiles;
    if (!pick || !targets().length || (multi ? kind() === "bootloader" || wifiSelected() : mixedBoards())) return;
    void run(multi ? "batch" : "single", async active => {
      const paths = await pick(multi);
      if (!active() || !paths.length) return;
      if (wifiSelected() && !/\.bin$/i.test(paths[0])) {
        problem.set(t("devices-fw-wifi-bin"));
        return;
      }
      downloads.set([]);
      await prepare(paths.map(path => ({ path })), multi, active);
    });
  }

  async function loadFiles(next: RemoteFirmwareVersion, active: () => boolean) {
    version.set(next);
    downloads.set([]);
    artifacts.set(null);
    const list = await props.controller.listRemoteArtifacts(next);
    if (active()) artifacts.set(list);
  }

  function checkVersions() {
    void run("versions", async active => {
      changeChannel(channel());
      const list = await props.controller.listRemoteVersions(channel());
      if (!active()) return;
      versions.set(list);
      if (list.length) await loadFiles(list[0], active);
    });
  }

  function download(file?: RemoteFirmwareArtifact) {
    const requested = file ? [file] : automatic();
    if (!requested.length || !targets().length) return;
    void run(file ?? "auto", async active => {
      const choices: FileChoice[] = [];
      const notes: string[] = [];
      warnings.set([]);
      for (const artifact of requested) {
        let result: readonly DownloadedFirmwareFile[];
        try {
          result = await props.controller.downloadRemoteFirmware(artifact);
        } catch (error) {
          if (!active()) return;
          if (requested.length === 1) throw error;
          notes.push(`${artifact.name}: ${failure(error)}`);
          continue;
        }
        if (!active()) return;
        if (!result.length) {
          notes.push(`${artifact.name}: ${t("devices-fw-prepare-error")}`);
          continue;
        }
        const files = result.map(file => ({ ...file, artifactUrl: artifact.url }));
        if (manualImage()) {
          if (!file && files.length === 1 && files[0].name === artifact.name) {
            await prepare([{ path: files[0].path, download: files[0] }], false, active);
            return;
          }
          const images = wifiSelected() ? files.filter(item => item.name.toLowerCase().endsWith(".bin")) : files;
          downloadTarget = targets()[0];
          downloads.set(images);
          if (!images.length) problem.set(t("devices-fw-wifi-bin"));
          return;
        }
        for (const download of files) {
          choices.push({ path: download.path, download, artifact: file && !file.matchedBoardTargets?.length ? undefined : artifact });
        }
      }
      if (choices.length) await prepare(choices, true, active, notes);
      else problem.set(notes.join("\n"));
    });
  }

  function TargetCard(row: { device: Candidate; omitVersionDate?: boolean }) {
    const key = computed(() => firmwareTargetKey(row.device));
    const checked = computed(() => selected().has(key()));
    const glow = computed(() => trackerGlowStyle(candidateVelocity(row.device, props.velocityFor)));
    return (
      <Checkbox testID={`fw-target-${firmwareTargetId(row.device)}`}
        class={`min-w-0 self-stretch rounded-md border p-2.5 pointer-coarse:min-h-12 ${checked()
          ? "border-primary bg-primary/10" : "border-border bg-background/60"} ${trackerGlowMotion}`}
        style={glow()}
        accessibilityLabel={`${props.labelFor(row.device)}, ${firmwareInfo(row.device, props.metadata).version || t("firmware-update-unknown_version")}`}
        checked={checked()} disabled={selectionLocked()} onChange={({ checked }) => select([row.device], checked)}>
        <View class="min-w-0 flex-1 gap-1">
          <Text class="font-semibold text-foreground">{props.labelFor(row.device)}</Text>
          <FirmwareSummary candidate={row.device} metadata={props.metadata} t={props.t} omitVersionDate={row.omitVersionDate} />
          <If when={selected().get(key()) === null}>
            <Text class="text-(length:--type-xs) text-warning-text">{t("devices-fw-missing")}</Text>
          </If>
          <If when={selected().get(key())}>
            {item => <Badge status="ok" class="max-w-full bg-success/10" textClass="min-w-0 shrink"
              label={t("devices-fw-matched", { name: item().imageName })} />}
          </If>
          <If when={"receiver" in row.device.target}>
            <CardDescription>{t("devices-fw-order")}</CardDescription>
          </If>
        </View>
      </Checkbox>
    );
  }

  function TrackerGrid(grid: { devices: readonly Candidate[]; omitVersionDate?: boolean }) {
    return (
      <View class="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <Each of={grid.devices} key={firmwareTargetKey}>
          {device => <TargetCard device={device()} omitVersionDate={grid.omitVersionDate} />}
        </Each>
      </View>
    );
  }

  function TrackerStrip(strip: { ids: readonly string[]; offline?: boolean }) {
    return (
      <If when={strip.ids.length}>
        <View class="gap-1.5">
          <CardDescription class="font-medium">
            {t(strip.offline ? "devices-fw-offline" : props.refreshing ? "devices-fw-reading" : "devices-fw-unavailable")} ({strip.ids.length})
          </CardDescription>
          <View class="flex-row flex-wrap gap-1.5">
            <Each of={strip.ids} key={id => id}>
              {id => <Badge status={strip.offline ? "sleeping" : undefined} class="max-w-full"
                textClass="text-muted-foreground" label={props.labelForTracker(id())} />}
            </Each>
          </View>
        </View>
      </If>
    );
  }

  function ReceiverCard(row: { group: ReceiverGroup }) {
    const serial = row.group.serial;
    const online = () => row.group.trackers.length + row.group.pending.length;
    const totalTrackers = () => online() + row.group.offline.length;
    const selectedTrackers = computed(() => row.group.trackers.reduce((n, device) => n + Number(selected().has(firmwareTargetKey(device))), 0));
    const receiverSelected = computed(() => row.group.receiver && selected().has(firmwareTargetKey(row.group.receiver)));
    const refreshLabel = computed(() => `${t("device-firmware-refresh")} · ${serial}`);
    const sections = computed(() => trackerSections(row.group.trackers, props.metadata));
    return (
      <Card testID={`fw-group-${serial}`} class="min-w-0 gap-3 rounded-lg bg-card/60 p-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="min-w-44 flex-1 gap-1">
            <CardTitle>
              {row.group.name !== serial ? row.group.name : t("devices-fw-receiver-group", { serial, count: totalTrackers() })}
            </CardTitle>
            <If when={row.group.name !== serial}>
              <CardDescription>{serial} · {t("devices-fw-group-trackers", { count: totalTrackers() })}</CardDescription>
            </If>
            <CardDescription class="tabular-nums">
              {props.refreshing ? t("devices-fw-reading") : t("devices-fw-online-selected", { online: online(), selected: selectedTrackers() })}
              {receiverSelected() ? ` · ${t("devices-fw-receiver-selected")}` : ""}
            </CardDescription>
          </View>
          <View class="max-w-full flex-row flex-wrap items-center gap-1">
            <If when={kind() === "application" && row.group.trackers.length}>
              <Button testID={`fw-select-all-${serial}`} size="sm" class="pointer-coarse:min-h-12" label={t("devices-fw-select-all")}
                accessibilityLabel={`${t("devices-fw-select-all")} · ${serial}`} disabled={selectionLocked() || selectedTrackers() === row.group.trackers.length}
                onPress={() => select(row.group.trackers, true)} />
            </If>
            <Button testID={`fw-clear-${serial}`} size="sm" variant="ghost" class="pointer-coarse:min-h-12"
              label={t("devices-fw-clear-selection")} accessibilityLabel={`${t("devices-fw-clear-selection")} · ${serial}`}
              disabled={selectionLocked() || (!selectedTrackers() && !receiverSelected())} onPress={() => {
                const { receiver, trackers } = row.group;
                select(receiver ? [...trackers, receiver] : trackers, false);
              }} />
            <IconButton testID={`fw-refresh-${serial}`} size="sm" class="pointer-coarse:min-h-12 pointer-coarse:min-w-12" icon="refresh-cw"
              accessibilityLabel={refreshLabel()} tooltip={<Tooltip label={refreshLabel()} />} busy={props.refreshing}
              onPress={() => props.onRefreshReceiver(serial)} />
          </View>
        </View>
        <If when={row.group.receiver}>{device => <TargetCard device={device()} />}</If>
        <If when={!row.group.receiver && row.group.wiredOnly}>
          <View class="flex-row flex-wrap items-center gap-2 rounded-md bg-muted p-2">
            <CardDescription class="min-w-40 flex-1">{t("devices-fw-wired-only")}</CardDescription>
            <If when={props.onShowOpenDfu}>
              <Button testID={inventory().groups.find(group => group.wiredOnly)?.serial === serial ? "fw-show-opendfu" : `fw-show-opendfu-${serial}`}
                size="sm" class="pointer-coarse:min-h-12" label={t("devices-fw-opendfu-open")} onPress={() => props.onShowOpenDfu?.()} />
            </If>
          </View>
        </If>
        <Each of={sections()} key={section => `${section.version}:${section.buildDate}`}>
          {section => (
            <View class="gap-2">
              <Text role="header" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {section().version || t("firmware-update-unknown_version")}{section().buildDate ? ` · ${section().buildDate}` : ""} ({section().devices.length})
              </Text>
              <TrackerGrid devices={section().devices} omitVersionDate />
            </View>
          )}
        </Each>
        <TrackerStrip ids={row.group.pending} />
        <TrackerStrip ids={row.group.offline} offline />
      </Card>
    );
  }

  return (
    <View class={`grid items-start gap-4 ${wide() ? "grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]" : "grid-cols-1"}`}>
      <If when={props.queueAtTop && !wide()}>{props.renderQueue?.()}</If>
      <View class="min-w-0 gap-4">
        <View testID="fw-wireless" class="gap-3" onLayout={({ bounds }) => compact.set(bounds.size.width < 440)}>
          <CardTitle>{t("devices-fw-wireless")}</CardTitle>
          <Tabs<FirmwareUpdateKind> orientation={compact() ? "vertical" : "horizontal"} value={kind()} options={[
            { value: "application", label: t("devices-fw-application"), disabled: !!busy(), testID: "fw-kind-application" },
            { value: "bootloader", label: t("devices-fw-bootloader"), disabled: !!busy(), testID: "fw-kind-bootloader" },
          ]} onChange={({ value }) => {
            if (value === kind() || busy()) return;
            changeSelection(new Map());
            kind.set(value);
            changeChannel(value === "application" ? "release" : "bootloaderRelease");
            matching.set(true);
          }} />
          <If when={kind() === "bootloader"}>
            <View class="gap-1">
              <Badge status="warning" label={t("devices-fw-caution")} textClass="text-warning-text" />
              <CardDescription>{t("devices-fw-boot-caution")}</CardDescription>
            </View>
          </If>
          <If when={!inventory().groups.length && !inventory().wifi.length}>
            <CardDescription>{t(props.refreshing ? "devices-fw-reading" : "devices-fw-wireless-empty")}</CardDescription>
          </If>
          <Each of={inventory().groups} key={group => group.serial}>
            {group => <ReceiverCard group={group()} />}
          </Each>
          <If when={inventory().wifi.length}>
            <Card testID="fw-wifi" class="min-w-0 gap-3 rounded-lg bg-card/60 p-3">
              <View class="gap-1">
                <CardTitle>{firmwareMethodLabel("espArduinoOta", t)}</CardTitle>
                <CardDescription>{t("devices-fw-wifi-single")}</CardDescription>
              </View>
              <TrackerGrid devices={inventory().wifi} />
            </Card>
          </If>
        </View>
        {props.renderWired?.()}
      </View>
      <View class="min-w-0 gap-4">
        <If when={props.queueAtTop && wide()}>{props.renderQueue?.()}</If>
        <Card testID="fw-source" class="gap-3">
          <CardTitle>{t("firmware_tool-select_source-firmware")}</CardTitle>
          <If when={problem()}><Text testID="fw-wireless-error" class="text-destructive">{problem()}</Text></If>
          <If when={warnings().length}>
            <Text testID="fw-wireless-warnings" class="text-(length:--type-sm) text-warning-text">{warnings().join("\n")}</Text>
          </If>
          <If when={props.pickFirmwareFiles}>
            <View class="flex-row flex-wrap gap-2 border-t border-border pt-3">
              <Button testID="fw-local-single" icon="folder" class="pointer-coarse:min-h-12" label={t("devices-fw-local-single")}
                disabled={!!busy() || !targets().length || mixedBoards()} busy={busy() === "single"} onPress={() => local(false)} />
              <If when={kind() === "application" && !wifiSelected()}>
                <Button testID="fw-local-batch" class="pointer-coarse:min-h-12" label={t("devices-fw-local-batch")}
                  disabled={!!busy() || !targets().length} busy={busy() === "batch"} onPress={() => local(true)} />
              </If>
              <If when={mixedBoards()}><CardDescription>{t("devices-fw-mixed")}</CardDescription></If>
            </View>
          </If>
          <View class="gap-2 border-t border-border pt-3">
            <Text class="font-medium text-(length:--type-sm)">{t("devices-fw-channel")}</Text>
            <View class="flex-row flex-wrap items-center gap-2">
              <Select testID="fw-channel" class="min-w-40 flex-1" accessibilityLabel={t("devices-fw-channel")} value={channel()} disabled={!!busy()}
                items={channels().map(value => ({ value, title: t(`devices-fw-channel-${value}`) }))}
                onChange={({ value }) => {
                  const next = channels().find(option => option === value);
                  if (next && next !== channel()) changeChannel(next);
                }} />
              <Button testID="fw-versions-check" class="pointer-coarse:min-h-12" label={t("devices-fw-check")} disabled={!!busy()}
                busy={busy() === "versions"} onPress={checkVersions} />
            </View>
            <If when={versions()?.length === 0}><CardDescription>{t("devices-fw-no-versions")}</CardDescription></If>
            <If when={version()}>
              <CardDescription>{t("devices-fw-version")}</CardDescription>
              <Select testID="fw-version" accessibilityLabel={t("devices-fw-version")} value={String(version()?.id)} disabled={!!busy()}
                items={(versions() ?? []).map((item, index) => ({
                  value: String(item.id),
                  title: [item.name, item.publishedAt?.slice(0, 10), index === 0 && t("firmware_tool-select_source-latest")].filter(Boolean).join(" · "),
                }))}
                onChange={({ value }) => {
                  const next = versions()?.find(item => String(item.id) === value);
                  if (next) void run("versions", active => loadFiles(next, active));
                }} />
            </If>
            <If when={artifacts()}>
              <If when={!targets().length}><CardDescription>{t("devices-fw-select-first")}</CardDescription></If>
              <If when={automatic().length > 0}>
                <If when={manualImage()}><CardDescription>{automatic()[0]?.name}</CardDescription></If>
                <Button testID="fw-auto-download" class="pointer-coarse:min-h-12" icon="download" label={t("devices-fw-auto-download")}
                  accessibilityLabel={manualImage() ? `${t("devices-fw-auto-download")}: ${automatic()[0]?.name}` : t("devices-fw-auto-download")}
                  disabled={!!busy()} busy={busy() === "auto"} onPress={() => download()} />
              </If>
              <Input testID="fw-search" class="pointer-coarse:min-h-12" value={query()} accessibilityLabel={t("devices-fw-search")}
                placeholder={t("devices-fw-search")} autoCapitalize="none" onChange={event => query.set(event.value)} />
              <Checkbox testID="fw-matching" class="pointer-coarse:min-h-12" label={t("devices-fw-matching-boards")} checked={matching()}
                onChange={({ checked }) => matching.set(checked)} />
              <If when={visible().length > 0} else={<CardDescription>{t("devices-fw-no-files")}</CardDescription>}>
                <Scroll testID="fw-artifact" class="max-h-80" contentClass="gap-2 p-1">
                  <Each of={visible()} key={entry => entry.file.url}>
                    {(entry, index) => {
                      const matched = computed(() => entry().matches.length > 0 && entry().matches.every(device =>
                        selected().get(firmwareTargetKey(device))?.artifactUrl === entry().file.url));
                      const label = () => t(matched() ? "devices-fw-matched-label" : manualImage() ? "devices-fw-download" : "devices-fw-download-use");
                      return (
                        <View class="min-w-0 flex-row flex-wrap items-center gap-2 rounded-md border border-border bg-background/60 p-2.5">
                          <View class="min-w-40 flex-1 gap-1">
                            <Text class="text-(length:--type-sm) font-medium text-foreground">{entry().file.name}</Text>
                            <CardDescription>{entry().boards.join(", ") || t("devices-fw-unknown-board")} · {firmwareSize(entry().file.size)}</CardDescription>
                          </View>
                          <Button testID={index() === 0 ? "fw-download" : `fw-download-${index()}`} size="sm"
                            icon={matched() ? "check" : "download"} class="ml-auto pointer-coarse:min-h-12" label={label()}
                            accessibilityLabel={`${label()}: ${entry().file.name}`} disabled={!!busy() || !targets().length || matched()}
                            busy={busy() === entry().file} onPress={() => download(entry().file)} />
                        </View>
                      );
                    }}
                  </Each>
                </Scroll>
              </If>
            </If>
            <Each of={downloads()} key={file => file.path}>
              {(file) => (
                <View class="gap-1">
                  <Text class="text-(length:--type-sm) font-medium">{file().name}</Text>
                  <Button testID={`fw-use-${file().name}`} class="self-start pointer-coarse:min-h-12" label={t("devices-fw-use-file")}
                    accessibilityLabel={`${t("devices-fw-use-file")}: ${file().name}`} disabled={!!busy() || targets().length !== 1}
                    onPress={() => { void run("file", active => prepare([{ path: file().path, download: file() }], false, active)); }} />
                </View>
              )}
            </Each>
          </View>
          <CardFooter class="justify-between">
            <CardDescription testID="fw-ready" class="tabular-nums">{t("devices-fw-ready", { ready: ready().length, selected: targets().length })}</CardDescription>
            <Button testID="fw-wireless-review" class="pointer-coarse:min-h-12" variant="primary" label={t("devices-fw-review")}
              disabled={!!busy() || !ready().length || ready().length !== targets().length} onPress={() => review.set(ready())} />
          </CardFooter>
        </Card>
        <If when={!props.queueAtTop}>{props.renderQueue?.()}</If>
      </View>
      <If when={review()}>{(items) => (
        <FirmwareReviewDialog items={items()} controller={props.controller} t={props.t} labelFor={props.labelFor} metadata={props.metadata}
          onSubmitting={submissionChanged} onClose={finishReview} />
      )}</If>
    </View>
  );
}
