import {
  cleanup,
  computed,
  effect,
  linkedSignal,
  Scroll,
  signal,
  Text,
  token,
  untracked,
  View,
  windowSize,
  type Signal,
  type TextStyle,
  type ViewRef,
} from "nsh";
import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  trackerGlowMotion,
  trackerGlowStyle,
  typeSmStyle,
  warningSmStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  DangoFbtPluginApi,
  DownloadedFirmwareFile,
  FirmwareCandidateSnapshot,
  FirmwareUpdateKind,
  LocalMatchResult,
  PluginDeviceMetadata,
  PluginFirmwarePanelContext,
  ReceiverManagementSnapshot,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
  UnifiedFirmwareJob,
} from "../host";
import {
  discardImage,
  firmwareFailureMessage,
  firmwareFileName,
  firmwareInfo,
  FirmwareReviewDialog,
  firmwareSize,
  FirmwareSummary,
  firmwareTargetId,
  firmwareTargetKey,
  sameFirmwareRoute,
  type FirmwareReviewItem,
} from "./FirmwareReviewDialog";

export type SlimeNrfFirmwareStagedItem = FirmwareReviewItem & { artifactUrl?: string };
export type SlimeNrfFirmwareSelectionMap = ReadonlyMap<string, SlimeNrfFirmwareStagedItem | null>;

export interface SlimeNrfFirmwareWorkspaceState {
  readonly kind: Signal<FirmwareUpdateKind>;
  readonly selection: Signal<SlimeNrfFirmwareSelectionMap>;
  readonly submitting: Signal<readonly FirmwareReviewItem[] | null>;
  readonly channel: Signal<RemoteFirmwareChannel>;
  readonly versions: Signal<readonly RemoteFirmwareVersion[] | null>;
  readonly version: Signal<RemoteFirmwareVersion | null>;
  readonly artifacts: Signal<readonly RemoteFirmwareArtifact[] | null>;
  readonly query: Signal<string>;
  readonly matching: Signal<boolean>;
}

export function createSlimeNrfFirmwareWorkspaceState(): SlimeNrfFirmwareWorkspaceState {
  return {
    kind: signal<FirmwareUpdateKind>("application"),
    selection: signal<SlimeNrfFirmwareSelectionMap>(new Map()),
    submitting: signal<readonly FirmwareReviewItem[] | null>(null),
    channel: signal<RemoteFirmwareChannel>("release"),
    versions: signal<readonly RemoteFirmwareVersion[] | null>(null),
    version: signal<RemoteFirmwareVersion | null>(null),
    artifacts: signal<readonly RemoteFirmwareArtifact[] | null>(null),
    query: signal(""),
    matching: signal(true),
  };
}

export interface SlimeNrfWirelessOtaPanelProps {
  host: DangoFbtPluginApi;
  ctx: PluginFirmwarePanelContext;
  pluginId?: string;
  workspaceState?: SlimeNrfFirmwareWorkspaceState;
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
type AmbiguousRemoteChoice = { device: Candidate; artifacts: readonly RemoteFirmwareArtifact[] };
type AmbiguousLocalChoice = { device: Candidate; files: readonly FileChoice[] };
type InventorySnapshot = {
  kind: FirmwareUpdateKind;
  groups: ReceiverGroup[];
  devices: Candidate[];
  frozenSerials: ReadonlySet<string>;
};
type Action = "single" | "batch" | "auto" | "file" | RemoteFirmwareArtifact;

const warningXsStyle = (): TextStyle => ({
  fontSize: token("type-xs"),
  color: token("warning-text"),
});

function initialDevice(devices: readonly Candidate[], id: string) {
  const exact = devices.find((device) => firmwareTargetId(device) === id);
  if (exact) return exact;
  const raw = devices.filter((device) => {
    const key = firmwareTargetId(device);
    return key.startsWith("hid:") && key.slice(4).toLowerCase() === id.replace(/[:-]/g, "").toLowerCase();
  });
  return raw.length === 1 ? raw[0] : undefined;
}

function resolveReceiverDisplayName(
  rx: ReceiverManagementSnapshot,
  host: DangoFbtPluginApi,
  metadata?: PluginDeviceMetadata,
): string {
  const meta = metadata ?? host.devices.deviceMetadata?.();
  const info = (rx.dongleId ? meta?.dongles[rx.dongleId] : undefined) ?? meta?.dongles[rx.serial];
  const fromMeta = info?.customName?.trim() || info?.model?.trim() || info?.board?.trim();
  if (fromMeta) return fromMeta;
  return host.devices.receiverDisplayName?.(rx.serial) || rx.serial;
}

function groupDevices(
  host: DangoFbtPluginApi,
  ctx: PluginFirmwarePanelContext,
  kind: FirmwareUpdateKind,
  metadata?: PluginDeviceMetadata,
) {
  const groups = new Map<string, ReceiverGroup>();
  const offline = new Set<string>();
  const paired = new Set<string>();
  const devices: Candidate[] = [];

  function groupFor(serial: string) {
    let group = groups.get(serial);
    if (!group) {
      group = { serial, name: serial, wiredOnly: false, trackers: [], pending: [], offline: [] };
      groups.set(serial, group);
    }
    return group;
  }

  for (const rx of host.devices.snapshot()?.receivers ?? []) {
    if (!rx.online) {
      offline.add(rx.serial);
      continue;
    }
    const group = groupFor(rx.serial);
    group.name = resolveReceiverDisplayName(rx, host, metadata);
    const support = rx.capabilities.firmwareUpdate;
    group.wiredOnly = typeof support === "object" && "wiredOnly" in support && support.wiredOnly.kind === "openDfu";
  }

  const wirelessTrackers = ctx.wirelessTrackers;
  for (const device of host.devices.firmware?.candidates() ?? []) {
    if (device.kind !== kind || device.method !== "esbOta") continue;
    const target = device.target;
    if ("receiver" in target) {
      const serial = target.receiver.serial;
      if (offline.has(serial)) continue;
      groupFor(serial).receiver = device;
    } else if ("tracker" in target && "wireless" in target.tracker) {
      const { persistentId: id, receiverSerial: serial, slot } = target.tracker.wireless;
      if (offline.has(serial)) continue;
      const row = wirelessTrackers.get(id);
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

  for (const [id, row] of wirelessTrackers) {
    if (!row.serial || paired.has(id)) continue;
    const group = groups.get(row.serial);
    if (group) (row.online ? group.pending : group.offline).push(id);
  }

  // The queue must finish all tracker transfers before any receiver restarts.
  devices.sort((a, b) => Number("receiver" in a.target) - Number("receiver" in b.target));
  return { groups: [...groups.values()], devices };
}

function trackerSections(trackers: readonly Candidate[], metadata?: PluginDeviceMetadata) {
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
  const versionOrder = (version: string) => version.replace(/\d+/g, (part) => part.padStart(8, "0"));
  return [...sections.values()].sort(
    (a, b) => b.buildDate.localeCompare(a.buildDate) || versionOrder(b.version).localeCompare(versionOrder(a.version)),
  );
}

function matchesBoard(device: Candidate, match: LocalMatchResult) {
  if (!device.boardId || (device.boardId !== match.boardTarget && device.boardId !== match.boardId)) return false;
  return match.esbOtaKind === ("receiver" in device.target ? "receiver" : "tracker");
}

function boardSearchKey(name: string) {
  return name.toLowerCase().replace(/[^a-z0-9]/g, "");
}

function isDataCollectArtifact(name: string) {
  return /datacollect/i.test(name);
}

function isJobActive(state: UnifiedFirmwareJob["state"]) {
  return state === "preparing" || state === "activating" || (typeof state === "object" && "transferring" in state);
}

function jobRadioSerial(job: UnifiedFirmwareJob): string | null {
  if (job.candidate.method !== "esbOta") return null;
  const target = job.candidate.target;
  if ("receiver" in target) return target.receiver.serial;
  if ("tracker" in target && "wireless" in target.tracker) return target.tracker.wireless.receiverSerial;
  return null;
}

function rebuildDevicesFromGroups(groups: readonly ReceiverGroup[]): Candidate[] {
  const devices: Candidate[] = [];
  for (const group of groups) {
    if (group.receiver) devices.push(group.receiver);
    for (const tracker of group.trackers) devices.push(tracker);
  }
  // The queue must finish all tracker transfers before any receiver restarts.
  devices.sort((a, b) => Number("receiver" in a.target) - Number("receiver" in b.target));
  return devices;
}

function hasDiscoveredTargets(group: ReceiverGroup | undefined): boolean {
  return Boolean(group && (group.receiver || group.trackers.length > 0));
}

function artifactMatchesDevice(file: RemoteFirmwareArtifact, device: Candidate) {
  const board = device.boardId;
  if (!board) return false;
  if (file.matchedBoardTargets?.length) return file.matchedBoardTargets.includes(board);
  const key = boardSearchKey(board.split("/")[0].replace(/_uf2$/i, ""));
  return !!key && boardSearchKey(file.name).includes(key);
}

function candidateVelocity(
  device: Candidate,
  velocityFor?: (persistentId: string) => number,
): number {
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

export function SlimeNrfWirelessOtaPanel(props: SlimeNrfWirelessOtaPanelProps) {
  const hostFirmware = props.host.devices.firmware;
  if (!hostFirmware) return null;
  const firmware = hostFirmware;
  const pluginId = props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID;

  const {
    Badge,
    Button,
    Card,
    CardDescription,
    CardFooter,
    CardTitle,
    Checkbox,
    Collapsible,
    IconButton,
    Input,
    Select,
    Tooltip,
  } = props.host.ui;

  const t: PluginTranslate = (key, args) => props.host.i18n.t(key, args);
  const wide = computed(() => windowSize().width >= 1024);
  const moreSourcesOpen = signal(false);
  const workspaceState = props.workspaceState ?? createSlimeNrfFirmwareWorkspaceState();
  const { kind, selection: selected, submitting, channel, versions, version, artifacts, query, matching } = workspaceState;
  const metadata = computed(() => props.ctx.metadata ?? props.host.devices.deviceMetadata?.());
  const velocityFor = () => props.ctx.velocityFor ?? props.host.devices.trackerVelocity;
  const activeRadioSerials = computed<ReadonlySet<string>>((previous) => {
    const next = new Set<string>();
    for (const job of firmware.jobs() ?? []) {
      if (!isJobActive(job.state)) continue;
      const serial = jobRadioSerial(job);
      if (serial) next.add(serial);
    }
    if (previous && previous.size === next.size) {
      let same = true;
      for (const serial of next) {
        if (!previous.has(serial)) {
          same = false;
          break;
        }
      }
      if (same) return previous;
    }
    return next;
  });
  const inventory = computed<InventorySnapshot>((previous) => {
    const currentKind = kind();
    const raw = groupDevices(props.host, props.ctx, currentKind, metadata());
    const activeSerials = activeRadioSerials();
    const refreshingNow = props.ctx.refreshing;
    if (!previous || previous.kind !== currentKind) {
      return {
        kind: currentKind,
        groups: raw.groups,
        devices: raw.devices,
        frozenSerials: activeSerials,
      };
    }
    const frozenSerials = new Set<string>(activeSerials);
    if (refreshingNow) {
      for (const serial of previous.frozenSerials) frozenSerials.add(serial);
    }
    if (!frozenSerials.size) {
      return { kind: currentKind, groups: raw.groups, devices: raw.devices, frozenSerials };
    }
    const previousBySerial = new Map(previous.groups.map((group) => [group.serial, group]));
    const rawBySerial = new Map(raw.groups.map((group) => [group.serial, group]));
    const groups: ReceiverGroup[] = [];
    const seen = new Set<string>();
    for (const prevGroup of previous.groups) {
      const liveGroup = rawBySerial.get(prevGroup.serial);
      if (frozenSerials.has(prevGroup.serial) && hasDiscoveredTargets(prevGroup)) {
        groups.push(prevGroup);
        seen.add(prevGroup.serial);
      } else if (liveGroup) {
        groups.push(liveGroup);
        seen.add(prevGroup.serial);
      }
    }
    for (const liveGroup of raw.groups) {
      if (seen.has(liveGroup.serial)) continue;
      const prevGroup = previousBySerial.get(liveGroup.serial);
      const preserved = frozenSerials.has(liveGroup.serial) && hasDiscoveredTargets(prevGroup) ? prevGroup : undefined;
      groups.push(preserved ?? liveGroup);
      seen.add(liveGroup.serial);
    }
    return {
      kind: currentKind,
      groups,
      devices: rebuildDevicesFromGroups(groups),
      frozenSerials,
    };
  });
  const alternateKind = computed<FirmwareUpdateKind>(() => (kind() === "application" ? "bootloader" : "application"));
  const alternateInventory = computed(() =>
    props.ctx.initialTargetId
      ? groupDevices(props.host, props.ctx, alternateKind(), metadata())
      : null,
  );
  const targets = computed(() => inventory().devices.filter((device) => selected().has(firmwareTargetKey(device))));
  const mixedBoards = computed(
    () => targets().some(
      (device) =>
        device.boardId !== targets()[0].boardId
        || ("receiver" in device.target) !== ("receiver" in targets()[0].target),
    ),
  );
  const ready = computed(() => targets().flatMap((device) => selected().get(firmwareTargetKey(device)) ?? []));
  const review = linkedSignal<readonly FirmwareReviewItem[] | null>(() => {
    selected();
    return null;
  });
  const problem = signal("");
  const warnings = signal<readonly string[]>([]);
  const action = signal<Action | null>(null);
  const loadingCatalog = signal(false);
  const busy = computed(() => (submitting() ? "submitting" : action()));
  const selectionLocked = computed(() => Boolean(busy()));
  const downloads = signal<readonly Download[]>([]);
  const localAmbiguous = signal<readonly AmbiguousLocalChoice[]>([]);
  let catalogToken = 0;
  let downloadTarget: Candidate | undefined;
  let pending: Set<Candidate> | null = null;
  let consumed: string | null = null;
  const targetRefs = new Map<string, ViewRef>();
  let pendingRevealKey: string | null = null;

  function revealTarget(key: string) {
    const node = targetRefs.get(key);
    if (node) {
      pendingRevealKey = null;
      node.reveal({ animated: false });
    } else {
      pendingRevealKey = key;
    }
  }

  function replaceSelection(next: SlimeNrfFirmwareSelectionMap) {
    for (const [key, item] of selected()) {
      if (item && item.imageRef !== next.get(key)?.imageRef && !submitting()?.includes(item)) {
        discardImage(firmware, item.imageRef, pluginId);
      }
    }
    selected.set(next);
  }

  function changeSelection(next: SlimeNrfFirmwareSelectionMap) {
    replaceSelection(next);
    downloads.set([]);
    localAmbiguous.set([]);
    warnings.set([]);
    problem.set("");
  }

  function switchKind(next: FirmwareUpdateKind) {
    if (next === kind() || busy()) return;
    changeSelection(new Map());
    kind.set(next);
    changeChannel(next === "application" ? "release" : "bootloaderRelease");
    matching.set(true);
  }

  effect(() => {
    const devices = inventory().devices;
    const id = props.ctx.initialTargetId;
    const altDevices = id ? alternateInventory()?.devices ?? [] : [];
    const isBusy = id ? !!busy() : false;
    untracked(() => {
      if (id !== consumed) consumed = null;
      const initial = id && !consumed ? initialDevice(devices, id) : undefined;
      const altInitial = !initial && id && !consumed ? initialDevice(altDevices, id) : undefined;
      if (altInitial && !isBusy) {
        switchKind(alternateKind());
        return;
      }
      const current = selected();
      if (!initial && !current.size) return;
      const online = new Map((initial ? [initial] : devices).map((device) => [firmwareTargetKey(device), device]));
      if (pending) {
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
      let next: Map<string, SlimeNrfFirmwareStagedItem | null> | undefined;
      for (const [key, item] of current) {
        const live = online.get(key);
        if (!live) (next ??= new Map(current)).delete(key);
        else if (item && !sameFirmwareRoute(item.candidate, live)) (next ??= new Map(current)).set(key, null);
      }
      if (initial && id) {
        consumed = id;
        const key = firmwareTargetKey(initial);
        changeSelection(new Map([[key, (next ?? current).get(key) ?? null]]));
        revealTarget(key);
        props.ctx.onInitialTargetConsumed?.();
      } else if (next) {
        changeSelection(next);
      }
    });
  });

  const channels = computed(() =>
    kind() === "bootloader"
      ? (["bootloaderRelease", "bootloaderCi"] as const)
      : (["release", "trackerCi", "receiverCi"] as const),
  );
  const manualImage = computed(() => kind() === "bootloader");
  const entries = computed(() => {
    const scope = targets().length ? targets() : inventory().devices;
    return (artifacts() ?? []).filter((file) => file.kind === kind()).map((file) => {
      const matches = scope.filter((device) => artifactMatchesDevice(file, device));
      const boards = file.matchedBoardTargets?.length
        ? file.matchedBoardTargets
        : [...new Set(matches.map((device) => device.boardId!))];
      return { file, boards, matches };
    });
  });
  const autoMatchPlan = computed(() => {
    if (kind() === "bootloader" || !targets().length) {
      return {
        artifacts: [] as RemoteFirmwareArtifact[],
        ambiguous: [] as AmbiguousRemoteChoice[],
      };
    }
    const entryList = entries();
    const preferredUrls = new Set<string>();
    const ambiguous: AmbiguousRemoteChoice[] = [];
    for (const device of targets()) {
      const matched = entryList.filter((entry) => entry.matches.includes(device)).map((entry) => entry.file);
      const standard = matched.filter((file) => !isDataCollectArtifact(file.name));
      const preferred = standard.length > 0 ? standard : matched;
      if (preferred.length === 1) {
        preferredUrls.add(preferred[0].url);
      } else if (preferred.length > 1 && !selected().get(firmwareTargetKey(device))) {
        ambiguous.push({ device, artifacts: preferred });
      }
    }
    const unique = new Map<string, RemoteFirmwareArtifact>();
    for (const entry of entryList) {
      if (preferredUrls.has(entry.file.url)) unique.set(entry.file.url, entry.file);
    }
    return { artifacts: [...unique.values()], ambiguous };
  });
  const automatic = computed(() => autoMatchPlan().artifacts);
  const visible = computed(() => {
    const term = query().trim().toLowerCase();
    return entries().filter((entry) => (!matching() || entry.matches.length) && entry.file.name.toLowerCase().includes(term));
  });

  let disposed = false;
  cleanup(() => {
    disposed = true;
    catalogToken += 1;
  });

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
      if (selected().get(firmwareTargetKey(item.candidate)) !== item) {
        discardImage(firmware, item.imageRef, pluginId);
      }
    }
    submitting.set(null);
  }

  function select(devices: readonly Candidate[], checked: boolean) {
    if (selectionLocked() || !devices.length) return;
    const single = kind() === "bootloader";
    const next = new Map(single ? undefined : selected());
    for (const device of devices) {
      const key = firmwareTargetKey(device);
      if (checked) next.set(key, selected().get(key) ?? null);
      else next.delete(key);
    }
    changeSelection(next);
  }

  function changeChannel(next: RemoteFirmwareChannel) {
    catalogToken += 1;
    loadingCatalog.set(false);
    channel.set(next);
    versions.set(null);
    version.set(null);
    artifacts.set(null);
    downloads.set([]);
    localAmbiguous.set([]);
    query.set("");
    problem.set("");
  }

  function failure(error: unknown) {
    return firmwareFailureMessage(error instanceof Error ? error.message : String(error), t) || t("devices-fw-prepare-error");
  }

  async function run(request: Action, work: (active: () => boolean) => Promise<void>, silentError = false) {
    if (busy()) return;
    const tokenSet = new Set(targets());
    pending = tokenSet;
    const active = () => !disposed && tokenSet === pending;
    action.set(request);
    if (!silentError) problem.set("");
    try {
      await work(active);
    } catch (error) {
      if (active() && !silentError) problem.set(failure(error));
    } finally {
      if (active()) {
        pending = null;
        action.set(null);
      }
    }
  }

  async function stageExplicitFile(device: Candidate, file: FileChoice, active: () => boolean) {
    const chosen = pending;
    if (!chosen?.has(device) || !active()) return;
    const imageRef = await firmware.stageLocal(device, file.path);
    if (!active() || !chosen.has(device)) {
      discardImage(firmware, imageRef, pluginId);
      return;
    }
    const remote = file.download;
    const key = firmwareTargetKey(device);
    replaceSelection(new Map(selected()).set(key, {
      candidate: device,
      imageRef,
      imageName: remote?.name ?? firmwareFileName(file.path),
      source: !remote ? "local" : channel() === "release" || channel() === "bootloaderRelease" ? "release" : "ci",
      provenance: remote?.provenance,
      sha256: remote?.sha256,
      artifactUrl: remote?.artifactUrl,
    }));
    localAmbiguous.update((rows) => rows.filter((row) => firmwareTargetKey(row.device) !== key));
  }

  async function prepare(files: readonly FileChoice[], match: boolean, active: () => boolean, notes: string[] = []) {
    const chosen = pending;
    if (!chosen?.size || !active()) return;
    warnings.set([]);
    localAmbiguous.set([]);
    const ambiguousLocal: AmbiguousLocalChoice[] = [];
    const used = new Set<string>();
    const byPath = new Map(files.map((file) => [file.path, file]));
    const paths = [...byPath.keys()];
    let results: readonly LocalMatchResult[] = [];
    if (match) {
      try {
        results = await firmware.matchLocalBatch(paths, kind());
      } catch (error) {
        if (!active() || paths.length === 1) throw error;
        const valid: LocalMatchResult[] = [];
        for (const path of paths) {
          if (!active()) return;
          try {
            valid.push(...await firmware.matchLocalBatch([path], kind()));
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
      const matches = match
        ? results.filter((result) => {
            if (!matchesBoard(device, result)) return false;
            const artifact = byPath.get(result.path)?.artifact;
            return !artifact || artifactMatchesDevice(artifact, device);
          })
        : files;
      if (!matches.length) continue;
      for (const item of matches) used.add(item.path);
      const key = firmwareTargetKey(device);
      const file = byPath.get(matches[0].path);
      if (matches.length !== 1 || !file) {
        notes.push(t("devices-fw-ambiguous", { device: props.ctx.labelFor(device) }));
        const choices = matches.flatMap((item) => {
          const matchedFile = byPath.get(item.path);
          return matchedFile ? [matchedFile] : [];
        });
        if (choices.length > 1) ambiguousLocal.push({ device, files: choices });
        continue;
      }
      try {
        await stageExplicitFile(device, file, active);
        if (!active()) return;
      } catch (error) {
        if (!active()) return;
        if (chosen.has(device)) notes.push(`${props.ctx.labelFor(device)}: ${failure(error)}`);
      }
    }
    for (const file of files) {
      if (!used.has(file.path)) notes.push(t("devices-fw-skipped", { name: file.download?.name ?? firmwareFileName(file.path) }));
    }
    localAmbiguous.set(ambiguousLocal);
    warnings.set(notes);
  }

  function local(multi: boolean) {
    const pick = props.ctx.pickFirmwareFiles;
    if (!pick || !targets().length || (multi ? kind() === "bootloader" : mixedBoards())) return;
    void run(multi ? "batch" : "single", async (active) => {
      const paths = await pick(multi);
      if (!active() || !paths.length) return;
      downloads.set([]);
      await prepare(paths.map((path) => ({ path })), multi, active);
    });
  }

  async function loadFiles(next: RemoteFirmwareVersion, active: () => boolean) {
    version.set(next);
    downloads.set([]);
    artifacts.set(null);
    const list = await firmware.listRemoteArtifacts(next);
    if (active()) artifacts.set(list);
  }

  async function runCatalog(work: (active: () => boolean) => Promise<void>, silentError = false) {
    const token = ++catalogToken;
    const active = () => !disposed && token === catalogToken;
    loadingCatalog.set(true);
    if (!silentError) problem.set("");
    try {
      await work(active);
    } catch (error) {
      if (active() && !silentError) problem.set(failure(error));
    } finally {
      if (active()) loadingCatalog.set(false);
    }
  }

  function checkVersions(silentError = false) {
    const currentChannel = channel();
    changeChannel(currentChannel);
    void runCatalog(async (active) => {
      const list = await firmware.listRemoteVersions(currentChannel);
      if (!active()) return;
      versions.set(list);
      if (list.length) await loadFiles(list[0], active);
    }, silentError);
  }

  const hasOtherWirelessCandidates = computed(() =>
    (firmware.candidates() ?? []).some((device) => device.method === "espArduinoOta"),
  );
  const hideForOtherWireless = computed(() =>
    !inventory().groups.length
    && kind() === "application"
    && !props.ctx.refreshing
    && !problem()
    && !review()
    && hasOtherWirelessCandidates(),
  );

  let autoCheckedRelease = false;
  effect(() => {
    if (autoCheckedRelease || hideForOtherWireless() || versions() !== null || loadingCatalog() || channel() !== "release") return;
    autoCheckedRelease = true;
    queueMicrotask(() => {
      if (!disposed) checkVersions(true);
    });
  });

  function download(file?: RemoteFirmwareArtifact) {
    const requested = file ? [file] : automatic();
    if (!requested.length || !targets().length) return;
    void run(file ?? "auto", async (active) => {
      const choices: FileChoice[] = [];
      const notes: string[] = [];
      warnings.set([]);
      for (const artifact of requested) {
        let result: readonly DownloadedFirmwareFile[];
        try {
          result = await firmware.downloadRemote(artifact);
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
        const files = result.map((entry) => ({ ...entry, artifactUrl: artifact.url }));
        if (manualImage()) {
          if (!file && files.length === 1 && files[0].name === artifact.name) {
            await prepare([{ path: files[0].path, download: files[0] }], false, active);
            return;
          }
          downloadTarget = targets()[0];
          downloads.set(files);
          return;
        }
        for (const item of files) {
          choices.push({ path: item.path, download: item, artifact: file && !file.matchedBoardTargets?.length ? undefined : artifact });
        }
      }
      if (choices.length) await prepare(choices, true, active, notes);
      else problem.set(notes.join("\n"));
    });
  }

  function downloadForDevice(device: Candidate, artifact: RemoteFirmwareArtifact) {
    if (!targets().some((item) => firmwareTargetKey(item) === firmwareTargetKey(device))) return;
    void run(artifact, async (active) => {
      warnings.set([]);
      const result = await firmware.downloadRemote(artifact);
      if (!active()) return;
      if (!result.length) {
        problem.set(`${artifact.name}: ${t("devices-fw-prepare-error")}`);
        return;
      }
      const files = result.map((entry) => ({ ...entry, artifactUrl: artifact.url }));
      if (files.length === 1) {
        await stageExplicitFile(device, { path: files[0].path, download: files[0], artifact }, active);
      } else {
        downloadTarget = device;
        downloads.set(files);
      }
    });
  }

  function TargetCard(row: { device: Candidate; omitVersionDate?: boolean }) {
    const key = computed(() => firmwareTargetKey(row.device));
    const checked = computed(() => selected().has(key()));
    const glow = computed(() => trackerGlowStyle(candidateVelocity(row.device, velocityFor())));
    let cardNode: ViewRef | undefined;
    let registeredKey: string | undefined;
    function syncTargetRef(nextKey: string, node: ViewRef | undefined) {
      if (registeredKey && registeredKey !== nextKey && targetRefs.get(registeredKey) === cardNode) {
        targetRefs.delete(registeredKey);
      }
      registeredKey = nextKey;
      if (node) {
        targetRefs.set(nextKey, node);
        if (pendingRevealKey === nextKey) {
          pendingRevealKey = null;
          node.reveal({ animated: false });
        }
      }
    }
    effect(() => {
      const currentKey = key();
      untracked(() => {
        if (cardNode) syncTargetRef(currentKey, cardNode);
      });
    });
    cleanup(() => {
      if (registeredKey && cardNode && targetRefs.get(registeredKey) === cardNode) {
        targetRefs.delete(registeredKey);
      }
    });
    return (
      <Checkbox
        ref={(node) => {
          cardNode = node;
          syncTargetRef(key(), node);
        }}
        testID={`fw-target-${firmwareTargetId(row.device)}`}
        class={`min-w-0 self-stretch rounded-md border p-2.5 pointer-coarse:min-h-12 ${checked()
          ? "border-primary bg-primary/10" : "border-border bg-background/60"} ${trackerGlowMotion}`}
        style={glow()}
        accessibilityLabel={`${props.ctx.labelFor(row.device)}, ${firmwareInfo(row.device, metadata()).version || t("firmware-update-unknown_version")}`}
        checked={checked()}
        disabled={selectionLocked()}
        onChange={({ checked: nextChecked }) => select([row.device], nextChecked)}
      >
        <View class="min-w-0 flex-1 gap-1">
          <Text class="font-semibold text-foreground">{props.ctx.labelFor(row.device)}</Text>
          <FirmwareSummary candidate={row.device} metadata={metadata()} ui={props.host.ui} t={t} omitVersionDate={row.omitVersionDate} />
          <If when={selected().get(key()) === null}>
            <Text style={warningXsStyle()}>{t("devices-fw-missing")}</Text>
          </If>
          <If when={selected().get(key())}>
            {(item) => (
              <Badge
                status="ok"
                class="max-w-full"
                textClass="min-w-0 shrink"
                label={t("devices-fw-matched", { name: item().imageName })}
              />
            )}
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
          {(device) => <TargetCard device={device()} omitVersionDate={grid.omitVersionDate} />}
        </Each>
      </View>
    );
  }

  function TrackerStrip(strip: { ids: readonly string[]; offline?: boolean }) {
    return (
      <If when={strip.ids.length}>
        <View class="gap-1.5">
          <CardDescription class="font-medium">
            {t(strip.offline ? "devices-fw-offline" : props.ctx.refreshing ? "devices-fw-reading" : "devices-fw-unavailable")} ({strip.ids.length})
          </CardDescription>
          <View class="flex-row flex-wrap gap-1.5">
            <Each of={strip.ids} key={(id) => id}>
              {(id) => (
                <Badge
                  status={strip.offline ? "sleeping" : undefined}
                  class="max-w-full"
                  textClass="text-muted-foreground"
                  label={props.ctx.labelForTracker(id())}
                />
              )}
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
    const selectedTrackers = computed(
      () => row.group.trackers.reduce((n, device) => n + Number(selected().has(firmwareTargetKey(device))), 0),
    );
    const receiverSelected = computed(() => row.group.receiver && selected().has(firmwareTargetKey(row.group.receiver)));
    const refreshLabel = computed(() => `${t("device-firmware-refresh")} · ${serial}`);
    const sections = computed(() => trackerSections(row.group.trackers, metadata()));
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
              {props.ctx.refreshing ? t("devices-fw-reading") : t("devices-fw-online-selected", { online: online(), selected: selectedTrackers() })}
              {receiverSelected() ? ` · ${t("devices-fw-receiver-selected")}` : ""}
            </CardDescription>
          </View>
          <View class="max-w-full flex-row flex-wrap items-center gap-1">
            <If when={kind() === "application" && row.group.trackers.length}>
              <Button
                testID={`fw-select-all-${serial}`}
                size="sm"
                class="pointer-coarse:min-h-12"
                label={t("devices-fw-select-all")}
                accessibilityLabel={`${t("devices-fw-select-all")} · ${serial}`}
                disabled={selectionLocked() || selectedTrackers() === row.group.trackers.length}
                onPress={() => select(row.group.trackers, true)}
              />
            </If>
            <Button
              testID={`fw-clear-${serial}`}
              size="sm"
              variant="ghost"
              class="pointer-coarse:min-h-12"
              label={t("devices-fw-clear-selection")}
              accessibilityLabel={`${t("devices-fw-clear-selection")} · ${serial}`}
              disabled={selectionLocked() || (!selectedTrackers() && !receiverSelected())}
              onPress={() => {
                const { receiver, trackers } = row.group;
                select(receiver ? [...trackers, receiver] : trackers, false);
              }}
            />
            <IconButton
              testID={`fw-refresh-${serial}`}
              size="sm"
              class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
              icon="refresh-cw"
              accessibilityLabel={refreshLabel()}
              tooltip={<Tooltip label={refreshLabel()} />}
              busy={props.ctx.refreshing}
              onPress={() => props.ctx.onRefreshReceiver(serial)}
            />
          </View>
        </View>
        <If when={row.group.receiver}>{(device) => <TargetCard device={device()} />}</If>
        <If when={!row.group.receiver && row.group.wiredOnly}>
          <View class="flex-row flex-wrap items-center gap-2 rounded-md bg-muted p-2">
            <CardDescription class="min-w-40 flex-1">{t("devices-fw-wired-only")}</CardDescription>
            <If when={props.ctx.onShowOpenDfu}>
              <Button
                testID={inventory().groups.find((group) => group.wiredOnly)?.serial === serial ? "fw-show-opendfu" : `fw-show-opendfu-${serial}`}
                size="sm"
                class="pointer-coarse:min-h-12"
                label={t("devices-fw-switch-wired")}
                onPress={() => props.ctx.onShowOpenDfu?.()}
              />
            </If>
          </View>
        </If>
        <Each of={sections()} key={(section) => `${section.version}:${section.buildDate}`}>
          {(section) => (
            <View class="gap-2">
              <Text role="header" class="font-semibold tabular-nums text-foreground" style={typeSmStyle()}>
                {section().version || t("firmware-update-unknown_version")}
                {section().buildDate ? ` · ${section().buildDate}` : ""} ({section().devices.length})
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
    <If when={!hideForOtherWireless()}>
      <View class={`grid items-start gap-4 ${wide() ? "grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]" : "grid-cols-1"}`}>
      <View testID="fw-wireless" class="min-w-0 gap-3">
        <CardTitle>{t("devices-fw-step-select-devices")}</CardTitle>
        <If when={kind() === "bootloader"}>
          <View class="gap-2 rounded-lg border border-border bg-secondary/40 p-3">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Badge class="self-center" status="warning" label={t("devices-fw-caution")} />
              <Button
                testID="fw-kind-application"
                size="sm"
                variant="secondary"
                class="pointer-coarse:min-h-12"
                disabled={!!busy()}
                label={t("devices-fw-bootloader-back")}
                onPress={() => switchKind("application")}
              />
            </View>
            <CardDescription>{t("devices-fw-boot-caution")}</CardDescription>
          </View>
        </If>
        <If when={!inventory().groups.length}>
          <CardDescription>{t(props.ctx.refreshing ? "devices-fw-reading" : "devices-fw-wireless-empty")}</CardDescription>
        </If>
        <Each of={inventory().groups} key={(group) => group.serial}>
          {(group) => <ReceiverCard group={group()} />}
        </Each>
      </View>
      <Card testID="fw-source" class="min-w-0 gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <CardTitle>{t("devices-fw-step-choose-firmware")}</CardTitle>
          <If when={version()}>
            {(v) => <Badge class="self-center" status="info" label={t("devices-fw-latest-release", { version: v().name })} />}
          </If>
        </View>
        <If when={problem()}><Text testID="fw-wireless-error" role="alert" class="text-destructive">{problem()}</Text></If>
        <If when={warnings().length}>
          <Text testID="fw-wireless-warnings" style={warningSmStyle()}>{warnings().join("\n")}</Text>
        </If>
        <If when={!targets().length}>
          <CardDescription>{t("devices-fw-select-first")}</CardDescription>
        </If>
        <If when={automatic().length > 0}>
          <If when={manualImage()}><CardDescription>{automatic()[0]?.name}</CardDescription></If>
          <Button
            testID="fw-auto-download"
            variant="primary"
            class="pointer-coarse:min-h-12"
            icon="download"
            label={t("devices-fw-auto-download")}
            accessibilityLabel={manualImage() ? `${t("devices-fw-auto-download")}: ${automatic()[0]?.name}` : t("devices-fw-auto-download")}
            disabled={loadingCatalog() || !!busy()}
            busy={busy() === "auto"}
            onPress={() => download()}
          />
        </If>
        <If when={versions() === null && loadingCatalog()}>
          <CardDescription>{t("devices-fw-wired-release-loading")}</CardDescription>
        </If>
        <Each of={autoMatchPlan().ambiguous} key={(entry) => firmwareTargetKey(entry.device)}>
          {(entry) => (
            <View
              testID={`fw-ambiguous-${firmwareTargetId(entry().device)}`}
              class="gap-2 rounded-md border border-border bg-background/60 p-2.5"
            >
              <Text style={warningSmStyle()}>
                {t("devices-fw-ambiguous", { device: props.ctx.labelFor(entry().device) })}
              </Text>
              <View class="gap-1.5">
                <Each of={entry().artifacts} key={(file) => file.url}>
                  {(file) => (
                    <View class="min-w-0 flex-row flex-wrap items-center gap-2">
                      <Text class="min-w-32 flex-1 font-medium text-foreground" style={typeSmStyle()}>
                        {file().name}
                      </Text>
                      <Button
                        testID={`fw-choose-remote-${file().name}`}
                        size="sm"
                        icon="download"
                        class="ml-auto pointer-coarse:min-h-12"
                        label={t("devices-fw-download-use")}
                        accessibilityLabel={`${t("devices-fw-download-use")}: ${file().name}`}
                        disabled={loadingCatalog() || !!busy()}
                        busy={busy() === file()}
                        onPress={() => downloadForDevice(entry().device, file())}
                      />
                    </View>
                  )}
                </Each>
              </View>
            </View>
          )}
        </Each>
        <Each of={localAmbiguous()} key={(entry) => firmwareTargetKey(entry.device)}>
          {(entry) => (
            <View
              testID={`fw-local-ambiguous-${firmwareTargetId(entry().device)}`}
              class="gap-2 rounded-md border border-border bg-background/60 p-2.5"
            >
              <Text style={warningSmStyle()}>
                {t("devices-fw-ambiguous", { device: props.ctx.labelFor(entry().device) })}
              </Text>
              <View class="gap-1.5">
                <Each of={entry().files} key={(file) => file.path}>
                  {(file) => (
                    <View class="min-w-0 flex-row flex-wrap items-center gap-2">
                      <Text class="min-w-32 flex-1 font-medium text-foreground" style={typeSmStyle()}>
                        {file().download?.name ?? firmwareFileName(file().path)}
                      </Text>
                      <Button
                        testID={`fw-choose-local-${file().download?.name ?? firmwareFileName(file().path)}`}
                        size="sm"
                        class="ml-auto pointer-coarse:min-h-12"
                        label={t("devices-fw-use-file")}
                        accessibilityLabel={`${t("devices-fw-use-file")}: ${file().download?.name ?? firmwareFileName(file().path)}`}
                        disabled={!!busy()}
                        busy={busy() === "file"}
                        onPress={() => {
                          void run("file", (active) => stageExplicitFile(entry().device, file(), active));
                        }}
                      />
                    </View>
                  )}
                </Each>
              </View>
            </View>
          )}
        </Each>
        <Each of={downloads()} key={(file) => file.path}>
          {(file) => (
            <View class="gap-1">
              <Text class="font-medium" style={typeSmStyle()}>{file().name}</Text>
              <Button
                testID={`fw-use-${file().name}`}
                class="self-start pointer-coarse:min-h-12"
                label={t("devices-fw-use-file")}
                accessibilityLabel={`${t("devices-fw-use-file")}: ${file().name}`}
                disabled={!!busy() || targets().length !== 1}
                onPress={() => {
                  void run("file", (active) => prepare([{ path: file().path, download: file() }], false, active));
                }}
              />
            </View>
          )}
        </Each>
        <Collapsible
          open={moreSourcesOpen()}
          onOpenChange={(event) => moreSourcesOpen.set(event.open)}
          label={t("devices-fw-more-sources")}
          class="border-t border-border pt-2"
        >
          <View testID="fw-wireless-more-sources-content" class="gap-3">
            <If when={props.ctx.pickFirmwareFiles}>
              <View class="flex-row flex-wrap gap-2">
                <Button
                  testID="fw-local-single"
                  icon="folder"
                  class="pointer-coarse:min-h-12"
                  label={t("devices-fw-local-single")}
                  disabled={!!busy() || !targets().length || mixedBoards()}
                  busy={busy() === "single"}
                  onPress={() => local(false)}
                />
                <If when={kind() === "application"}>
                  <Button
                    testID="fw-local-batch"
                    class="pointer-coarse:min-h-12"
                    label={t("devices-fw-local-batch")}
                    disabled={!!busy() || !targets().length}
                    busy={busy() === "batch"}
                    onPress={() => local(true)}
                  />
                </If>
                <If when={mixedBoards()}><CardDescription>{t("devices-fw-mixed")}</CardDescription></If>
              </View>
            </If>
            <View class="gap-2 border-t border-border pt-3">
              <Text class="font-medium" style={typeSmStyle()}>{t("devices-fw-channel")}</Text>
              <View class="flex-row flex-wrap items-center gap-2">
                <Select
                  testID="fw-channel"
                  class="min-w-40 flex-1"
                  accessibilityLabel={t("devices-fw-channel")}
                  value={channel()}
                  disabled={loadingCatalog() || !!busy()}
                  items={channels().map((value) => ({ value, title: t(`devices-fw-channel-${value}`) }))}
                  onChange={({ value }) => {
                    const next = channels().find((option) => option === value);
                    if (next && next !== channel()) changeChannel(next);
                  }}
                />
                <Button
                  testID="fw-versions-check"
                  class="pointer-coarse:min-h-12"
                  label={t("devices-fw-check")}
                  disabled={loadingCatalog() || !!busy()}
                  busy={loadingCatalog()}
                  onPress={() => checkVersions(false)}
                />
              </View>
              <If when={versions()?.length === 0}><CardDescription>{t("devices-fw-no-versions")}</CardDescription></If>
              <If when={version()}>
                <CardDescription>{t("devices-fw-version")}</CardDescription>
                <Select
                  testID="fw-version"
                  accessibilityLabel={t("devices-fw-version")}
                  value={String(version()?.id)}
                  disabled={loadingCatalog() || !!busy()}
                  items={(versions() ?? []).map((item, index) => ({
                    value: String(item.id),
                    title: [item.name, item.publishedAt?.slice(0, 10), index === 0 && t("firmware_tool-select_source-latest")]
                      .filter(Boolean)
                      .join(" · "),
                  }))}
                  onChange={({ value }) => {
                    const next = versions()?.find((item) => String(item.id) === value);
                    if (next) void runCatalog((active) => loadFiles(next, active));
                  }}
                />
              </If>
              <If when={artifacts()}>
                <Input
                  testID="fw-search"
                  class="pointer-coarse:min-h-12"
                  value={query()}
                  accessibilityLabel={t("devices-fw-search")}
                  placeholder={t("devices-fw-search")}
                  autoCapitalize="none"
                  onChange={(event) => query.set(event.value)}
                />
                <Checkbox
                  testID="fw-matching"
                  class="pointer-coarse:min-h-12"
                  label={t("devices-fw-matching-boards")}
                  checked={matching()}
                  onChange={({ checked }) => matching.set(checked)}
                />
                <If when={visible().length > 0} else={<CardDescription>{t("devices-fw-no-files")}</CardDescription>}>
                  <Scroll testID="fw-artifact" class="max-h-80" contentClass="gap-2 p-1">
                    <Each of={visible()} key={(entry) => entry.file.url}>
                      {(entry, index) => {
                        const matched = computed(
                          () => entry().matches.length > 0
                            && entry().matches.every((device) => selected().get(firmwareTargetKey(device))?.artifactUrl === entry().file.url),
                        );
                        const label = () => t(matched() ? "devices-fw-matched-label" : manualImage() ? "devices-fw-download" : "devices-fw-download-use");
                        return (
                          <View class="min-w-0 flex-row flex-wrap items-center gap-2 rounded-md border border-border bg-background/60 p-2.5">
                            <View class="min-w-40 flex-1 gap-1">
                              <Text class="font-medium text-foreground" style={typeSmStyle()}>{entry().file.name}</Text>
                              <CardDescription>
                                {entry().boards.join(", ") || t("devices-fw-unknown-board")} · {firmwareSize(entry().file.size)}
                              </CardDescription>
                            </View>
                            <Button
                              testID={index() === 0 ? "fw-download" : `fw-download-${index()}`}
                              size="sm"
                              icon={matched() ? "check" : "download"}
                              class="ml-auto pointer-coarse:min-h-12"
                              label={label()}
                              accessibilityLabel={`${label()}: ${entry().file.name}`}
                              disabled={loadingCatalog() || !!busy() || !targets().length || matched()}
                              busy={busy() === entry().file}
                              onPress={() => download(entry().file)}
                            />
                          </View>
                        );
                      }}
                    </Each>
                  </Scroll>
                </If>
              </If>
            </View>
            <If when={kind() === "application"}>
              <View class="border-t border-border pt-3">
                <Button
                  testID="fw-kind-bootloader"
                  size="sm"
                  variant="warning"
                  class="self-start pointer-coarse:min-h-12"
                  disabled={!!busy()}
                  label={t("devices-fw-bootloader-mode")}
                  onPress={() => switchKind("bootloader")}
                />
              </View>
            </If>
          </View>
        </Collapsible>
        <CardFooter class="justify-between">
          <CardDescription testID="fw-ready" class="tabular-nums">
            {t("devices-fw-ready", { ready: ready().length, selected: targets().length })}
          </CardDescription>
          <Button
            testID="fw-wireless-review"
            class="pointer-coarse:min-h-12"
            variant="primary"
            label={t("devices-fw-review")}
            disabled={!!busy() || !ready().length || ready().length !== targets().length}
            onPress={() => review.set(ready())}
          />
        </CardFooter>
      </Card>
      <If when={review()}>
        {(items) => (
          <FirmwareReviewDialog
            items={items()}
            firmware={firmware}
            pluginId={pluginId}
            ui={props.host.ui}
            t={t}
            labelFor={props.ctx.labelFor}
            metadata={metadata()}
            onSubmitting={submissionChanged}
            onEnqueued={(ids) => props.ctx.recordEnqueueBatch(ids)}
            onClose={finishReview}
          />
        )}
      </If>
      </View>
    </If>
  );
}
