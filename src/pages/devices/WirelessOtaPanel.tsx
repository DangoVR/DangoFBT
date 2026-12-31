import { cleanup, computed, effect, linkedSignal, signal, Text, untracked, View, type ViewRef } from "nsh";
import { trackerGlowStyle } from "../../lib/trackerVelocity";
import type {
  DeviceManagementController,
  FirmwareCandidateSnapshot,
  TrackerManagementSnapshot,
} from "../../store/deviceManagement";
import type { DeviceMetadata, Translate } from "../../store/types";
import { Badge, Button, Card, CardDescription, CardFooter, CardTitle, Checkbox } from "../../ui";
import { trackerGlowMotion } from "../../ui/styles";
import {
  discardImage,
  firmwareFailureMessage,
  firmwareFileName,
  firmwareInfo,
  firmwareMethodLabel,
  FirmwareReviewDialog,
  FirmwareSummary,
  firmwareTargetId,
  firmwareTargetKey,
  sameFirmwareRoute,
  type FirmwareReviewItem,
} from "./FirmwareReviewDialog";

export interface WirelessOtaPanelProps {
  controller: DeviceManagementController;
  t: Translate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  pickFirmwareFiles?: (multi: boolean) => Promise<readonly string[]>;
  initialTargetId?: string | null;
  onInitialTargetConsumed?: () => void;
  metadata?: DeviceMetadata;
  velocityFor?: (persistentId: string) => number;
}

type Candidate = FirmwareCandidateSnapshot;
type WifiSelection = ReadonlyMap<string, FirmwareReviewItem | null>;

function normalizeWifiDeviceId(id: string): string {
  return id.startsWith("udp:") ? id.slice(4).replace(/:\d+$/, "") : id;
}

function matchesWifiSnapshotTracker(candidate: Candidate, tracker: TrackerManagementSnapshot): boolean {
  if (!("tracker" in candidate.target) || !("wifiUdp" in candidate.target.tracker)) return false;
  const wifi = candidate.target.tracker.wifiUdp;
  const candidateId = firmwareTargetId(candidate);
  const candidateNorm = normalizeWifiDeviceId(candidateId);
  if (tracker.persistentId === candidateId) return true;
  if (tracker.persistentId.startsWith("udp:") && normalizeWifiDeviceId(tracker.persistentId) === candidateNorm) {
    return true;
  }
  if (tracker.target && "wifiUdp" in tracker.target) {
    const targetWifi = tracker.target.wifiUdp;
    if (
      targetWifi.deviceId === wifi.deviceId
      || normalizeWifiDeviceId(targetWifi.deviceId) === candidateNorm
    ) {
      return true;
    }
    if (wifi.host && targetWifi.host === wifi.host) return true;
  }
  const link = tracker.capabilities?.link;
  if (link && typeof link === "object" && "wifiUdp" in link && wifi.host && link.wifiUdp.host === wifi.host) {
    return true;
  }
  return false;
}

function isLiveWifiCandidate(
  candidate: Candidate,
  trackers: readonly TrackerManagementSnapshot[] | undefined,
  requestedId?: string,
): boolean {
  if (!trackers?.length) return false;
  const eligible = (row: TrackerManagementSnapshot) =>
    row.online && row.capabilities?.firmwareUpdate?.espArduinoOta === "available";
  const exact = requestedId
    ? trackers.find((row) => row.persistentId === requestedId && matchesWifiSnapshotTracker(candidate, row))
    : undefined;
  if (exact) return eligible(exact);
  return trackers.some((row) => matchesWifiSnapshotTracker(candidate, row) && eligible(row));
}

function initialWifiDevice(devices: readonly Candidate[], id: string) {
  const exact = devices.find((device) => firmwareTargetId(device) === id);
  if (exact) return exact;
  const raw = devices.filter((device) => {
    const key = firmwareTargetId(device);
    if (id.startsWith("udp:") && id.slice(4).replace(/:\d+$/, "") === key) return true;
    return "tracker" in device.target && "wifiUdp" in device.target.tracker && device.target.tracker.wifiUdp.host === id;
  });
  return raw.length === 1 ? raw[0] : undefined;
}

function candidateVelocity(device: Candidate, velocityFor?: (persistentId: string) => number): number {
  if (!velocityFor || !("tracker" in device.target)) return 0;
  const tracker = device.target.tracker;
  if ("wifiUdp" in tracker) {
    const id = tracker.wifiUdp.deviceId;
    return id.startsWith("udp:")
      ? velocityFor(id)
      : Math.max(velocityFor(`udp:${id}`), velocityFor(`udp:${id}:0`), velocityFor(id));
  }
  return 0;
}

export function WirelessOtaPanel(props: WirelessOtaPanelProps) {
  const t: Translate = (key, args) => props.t(key, args);
  const devices = computed(() =>
    props.controller.firmwareCandidates().filter((device) => device.method === "espArduinoOta"),
  );
  const selected = signal<WifiSelection>(new Map());
  const submitting = signal<readonly FirmwareReviewItem[] | null>(null);
  const targets = computed(() => devices().filter((device) => selected().has(firmwareTargetKey(device))));
  const ready = computed(() => targets().flatMap((device) => selected().get(firmwareTargetKey(device)) ?? []));
  const review = linkedSignal<readonly FirmwareReviewItem[] | null>(() => {
    selected();
    return null;
  });
  const problem = signal("");
  const picking = signal(false);
  const busy = computed(() => Boolean(submitting()) || picking());
  let pending: Candidate | null = null;
  let consumed: string | null = null;
  let disposed = false;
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

  function replaceSelection(next: WifiSelection) {
    for (const [key, item] of selected()) {
      if (item && item.imageRef !== next.get(key)?.imageRef && !submitting()?.includes(item)) {
        discardImage(props.controller, item.imageRef);
      }
    }
    selected.set(next);
  }

  function changeSelection(next: WifiSelection) {
    replaceSelection(next);
    problem.set("");
  }

  effect(() => {
    const list = devices();
    const id = props.initialTargetId;
    const snapshotTrackers = id ? props.controller.snapshot()?.trackers : undefined;
    untracked(() => {
      if (id !== consumed) consumed = null;
      const candidate = id && !consumed ? initialWifiDevice(list, id) : undefined;
      const initial = candidate && isLiveWifiCandidate(candidate, snapshotTrackers, id ?? undefined)
        ? candidate
        : undefined;
      const current = selected();
      if (!initial && !current.size) return;
      const online = new Map((initial ? [initial] : list).map((device) => [firmwareTargetKey(device), device]));
      if (pending) {
        const live = online.get(firmwareTargetKey(pending));
        if (!live || !sameFirmwareRoute(live, pending)) {
          pending = null;
          picking.set(false);
        }
      }
      let next: Map<string, FirmwareReviewItem | null> | undefined;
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
        props.onInitialTargetConsumed?.();
      } else if (next) {
        changeSelection(next);
      }
    });
  });

  cleanup(() => {
    disposed = true;
    const activeSubmitting = submitting();
    for (const item of selected().values()) {
      if (item && !activeSubmitting?.includes(item)) {
        discardImage(props.controller, item.imageRef);
      }
    }
    selected.set(new Map());
  });

  function select(device: Candidate, checked: boolean) {
    if (busy()) return;
    const key = firmwareTargetKey(device);
    changeSelection(checked ? new Map([[key, selected().get(key) ?? null]]) : new Map());
  }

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
      if (disposed || selected().get(firmwareTargetKey(item.candidate)) !== item) {
        discardImage(props.controller, item.imageRef);
      }
    }
    submitting.set(null);
  }

  async function pickLocal() {
    const pick = props.pickFirmwareFiles;
    const device = targets()[0];
    if (!pick || !device || busy()) return;
    pending = device;
    const active = () => !disposed && pending === device;
    picking.set(true);
    problem.set("");
    try {
      const paths = await pick(false);
      if (!active() || !paths.length) return;
      const path = paths[0];
      if (!/\.bin$/i.test(path)) {
        problem.set(t("devices-fw-wifi-bin"));
        return;
      }
      const imageRef = await props.controller.stageLocalFirmware(device, path);
      if (!active()) {
        discardImage(props.controller, imageRef);
        return;
      }
      const key = firmwareTargetKey(device);
      replaceSelection(new Map([[key, {
        candidate: device,
        imageRef,
        imageName: firmwareFileName(path),
        source: "local",
      }]]));
    } catch (error) {
      if (active()) {
        problem.set(
          firmwareFailureMessage(error instanceof Error ? error.message : String(error), t)
            || t("devices-fw-prepare-error"),
        );
      }
    } finally {
      if (active()) {
        pending = null;
        picking.set(false);
      }
    }
  }

  function TargetCard(row: { device: Candidate }) {
    const key = computed(() => firmwareTargetKey(row.device));
    const checked = computed(() => selected().has(key()));
    const glow = computed(() => trackerGlowStyle(candidateVelocity(row.device, props.velocityFor)));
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
        accessibilityLabel={`${props.labelFor(row.device)}, ${firmwareInfo(row.device, props.metadata).version || t("firmware-update-unknown_version")}`}
        checked={checked()}
        disabled={busy()}
        onChange={({ checked: nextChecked }) => select(row.device, nextChecked)}
      >
        <View class="min-w-0 flex-1 gap-1">
          <Text class="font-semibold text-foreground">{props.labelFor(row.device)}</Text>
          <FirmwareSummary candidate={row.device} metadata={props.metadata} t={props.t} />
          <If when={selected().get(key()) === null}>
            <Text class="text-(length:--type-xs) text-warning-text">{t("devices-fw-missing")}</Text>
          </If>
          <If when={selected().get(key())}>
            {(item) => (
              <Badge
                status="ok"
                class="max-w-full bg-success/10"
                textClass="min-w-0 shrink"
                label={t("devices-fw-matched", { name: item().imageName })}
              />
            )}
          </If>
        </View>
      </Checkbox>
    );
  }

  return (
    <If when={devices().length > 0}>
      <Card testID="fw-wifi" class="min-w-0 gap-3">
        <View class="gap-1">
          <CardTitle>{firmwareMethodLabel("espArduinoOta", t)}</CardTitle>
          <CardDescription>{t("devices-fw-wifi-single")}</CardDescription>
        </View>
        <View class="grid grid-cols-1 gap-2 sm:grid-cols-2">
          <Each of={devices()} key={firmwareTargetKey}>
            {(device) => <TargetCard device={device()} />}
          </Each>
        </View>
        <If when={problem()}>
          <Text testID="fw-wifi-error" role="alert" class="text-(length:--type-sm) text-destructive">{problem()}</Text>
        </If>
        <If when={props.pickFirmwareFiles}>
          <View class="flex-row flex-wrap gap-2 border-t border-border pt-3">
            <Button
              testID="fw-wifi-local-single"
              icon="folder"
              class="pointer-coarse:min-h-12"
              label={t("devices-fw-local-single")}
              disabled={busy() || !targets().length}
              busy={picking()}
              onPress={() => void pickLocal()}
            />
          </View>
        </If>
        <CardFooter class="justify-between">
          <CardDescription testID="fw-wifi-ready" class="tabular-nums">
            {t("devices-fw-ready", { ready: ready().length, selected: targets().length })}
          </CardDescription>
          <Button
            testID="fw-wifi-review"
            class="pointer-coarse:min-h-12"
            variant="primary"
            label={t("devices-fw-review")}
            disabled={busy() || !ready().length}
            onPress={() => review.set(ready())}
          />
        </CardFooter>
        <If when={review()}>
          {(items) => (
            <FirmwareReviewDialog
              items={items()}
              controller={props.controller}
              t={props.t}
              labelFor={props.labelFor}
              metadata={props.metadata}
              onSubmitting={submissionChanged}
              onClose={finishReview}
            />
          )}
        </If>
      </Card>
    </If>
  );
}
