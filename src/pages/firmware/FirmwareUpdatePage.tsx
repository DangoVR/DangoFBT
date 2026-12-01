import { computed, effect, Scroll, signal, Text, View } from "nsh";
import type { Translate } from "../../store";
import { Button, Card, CardDescription, CardTitle, Checkbox } from "../../ui";
import { FirmwareProgress, firmwareTransportLabel } from "./FirmwareProgress";
import { firmwareTargetKey, type FirmwareTarget, type FirmwareUpdateBackend } from "./firmwareBackend";

export interface FirmwareUpdatePageProps {
  backend?: FirmwareUpdateBackend;
  t?: Translate;
}

const fallback = {
  "firmware-update-title": "Firmware update",
  "firmware-update-description": "Update compatible trackers over Wi-Fi or USB. Keep them powered and connected until the update finishes.",
  "firmware-update-unavailable": "Firmware updates are unavailable on this host.",
  "firmware-update-available": "Available updates",
  "firmware-update-checking": "Checking connected trackers for compatible releases…",
  "firmware-update-none": "No compatible updates are available for connected trackers.",
  "firmware-update-local_file": "Choose local firmware (.bin)…",
  "firmware-update-unknown_version": "Unknown version",
  "firmware-update-queue_selected": "Queue selected updates",
  "firmware-update-queue_title": "Update queue",
  "firmware-update-retry": "Retry",
  "firmware-update-manual_confirm": "Manual .bin image: I confirm this binary matches the selected tracker board(s).",
} as const;

function candidateMetaLabel(target: { boardId: string | null; online?: boolean; batteryPct?: number | null }): string {
  const parts: string[] = [];
  if (target.boardId) parts.push(target.boardId);
  if (target.online === false) parts.push("Offline");
  if (typeof target.batteryPct === "number") parts.push(`${Math.round(target.batteryPct * 100)}%`);
  return parts.join(" · ");
}

/** Shows native release discovery and the shared OTA / serial update queue. */
export function FirmwareUpdatePage(props: FirmwareUpdatePageProps) {
  const text = (key: keyof typeof fallback) => props.t ? props.t(key) : fallback[key];
  const selected = signal<ReadonlyMap<string, FirmwareTarget["method"]>>(new Map());
  const manualConfirmed = signal(false);
  const pending = signal(false);
  const error = signal<string | null>(null);
  const candidates = () => props.backend?.candidates() ?? null;
  const jobs = () => props.backend?.jobs() ?? [];
  effect(() => {
    props.backend?.selectedLocalImage?.();
    candidates()?.[0]?.releaseId;
    manualConfirmed.set(false);
  });
  const blocked = computed(() => new Set(jobs()
    .filter((job) => job.progress.stage !== "complete")
    .map((job) => job.target.id)));
  const ready = computed(() => (candidates() ?? []).filter((target) =>
    !blocked().has(target.id) && target.otaEligible !== false && selected().get(target.id) === target.method));
  const needsManualConfirm = () => Boolean(props.backend?.pickLocalImage && props.backend?.selectedLocalImage?.());

  async function submit(command: () => Promise<void>) {
    if (pending()) return;
    pending.set(true);
    error.set(null);
    try {
      await command();
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      pending.set(false);
    }
  }

  function enqueue() {
    const backend = props.backend;
    const targets = ready();
    if (!backend || targets.length === 0) return;
    void submit(async () => {
      await backend.enqueue(targets);
      selected.update((before) => {
        const after = new Map(before);
        for (const target of targets) after.delete(target.id);
        return after;
      });
    });
  }

  return (
    <Scroll testID="firmware-update-page" class="min-h-0 flex-1" contentClass="gap-4 p-4">
      <View class="gap-2">
        <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{text("firmware-update-title")}</Text>
        <Text class="text-(length:--type-sm) text-muted-foreground">{text("firmware-update-description")}</Text>
      </View>
      <If when={props.backend} else={<Text class="text-(length:--type-sm) text-muted-foreground">{text("firmware-update-unavailable")}</Text>}>
        <Card class="gap-3">
          <CardTitle>{text("firmware-update-available")}</CardTitle>
          <If when={props.backend?.pickLocalImage}>
            <View class="flex-row flex-wrap items-center gap-2">
              <Button variant="secondary" size="sm" label={text("firmware-update-local_file")} disabled={pending()}
                onPress={() => { const pick = props.backend?.pickLocalImage; if (pick) void submit(pick); }} />
              <If when={props.backend?.selectedLocalImage?.()}>
                {(name) => <Text class="text-(length:--type-sm) text-muted-foreground">{props.t ? props.t("firmware-update-local_selected", { name: name() }) : `Selected image: ${name()}`}</Text>}
              </If>
            </View>
          </If>
          <If when={candidates() === null}>
            <CardDescription>{text("firmware-update-checking")}</CardDescription>
          </If>
          <If when={candidates()?.length === 0}>
            <CardDescription>{text("firmware-update-none")}</CardDescription>
          </If>
          <Each of={candidates() ?? []} key={firmwareTargetKey}>
            {(target) => (
              <View class="gap-1 border-t border-border pt-2">
                <Checkbox label={target().label} accessibilityLabel={`${target().label}, ${firmwareTransportLabel(target(), props.t)}`}
                  checked={selected().get(target().id) === target().method}
                  disabled={pending() || blocked().has(target().id) || target().otaEligible === false} onChange={({ checked }) => {
                    const current = target();
                    selected.update((before) => {
                      const after = new Map(before);
                      if (checked) after.set(current.id, current.method);
                      else if (after.get(current.id) === current.method) after.delete(current.id);
                      return after;
                    });
                  }} />
                <Text class="text-(length:--type-sm) text-muted-foreground">{firmwareTransportLabel(target(), props.t)}</Text>
                <If when={candidateMetaLabel(target())}>
                  {(meta) => <Text class="text-(length:--type-xs) text-muted-foreground">{meta()}</Text>}
                </If>
                <Text class="text-(length:--type-sm) text-muted-foreground">
                  {props.t
                    ? props.t("firmware-update-version_change", { current: target().currentVersion ?? text("firmware-update-unknown_version"), available: target().availableVersion })
                    : `${target().currentVersion ?? "Unknown version"} to ${target().availableVersion}`}
                </Text>
                <If when={target().otaEligible === false && target().ineligibleReason}>
                  {(reason) => <Text class="text-(length:--type-xs) text-destructive">{reason()}</Text>}
                </If>
              </View>
            )}
          </Each>
          <If when={needsManualConfirm()}>
            <Checkbox
              testID="firmware-manual-confirm"
              label={text("firmware-update-manual_confirm")}
              checked={manualConfirmed()}
              disabled={pending()}
              onChange={({ checked }) => manualConfirmed.set(checked)}
            />
          </If>
          <Button class="self-start" label={text("firmware-update-queue_selected")} onPress={enqueue}
            disabled={ready().length === 0 || (needsManualConfirm() && !manualConfirmed())} busy={pending()} />
        </Card>
        <If when={jobs().length > 0}>
          <View class="gap-3">
            <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{text("firmware-update-queue_title")}</Text>
            <Each of={jobs()} key={(job) => job.id}>
              {(job) => (
                <Card class="gap-3">
                  <CardTitle>{job().target.label}</CardTitle>
                  <CardDescription>{firmwareTransportLabel(job().target, props.t)} · {job().version}</CardDescription>
                  <FirmwareProgress targetLabel={job().target.label} progress={job().progress} t={props.t} />
                  <If when={job().progress.stage === "failed"}>
                    <Button class="self-start" variant="secondary" label={text("firmware-update-retry")} accessibilityLabel={`${text("firmware-update-retry")}: ${job().target.label}`}
                      disabled={pending() || jobs().some((other) => other.target.id === job().target.id && other.progress.stage !== "failed" && other.progress.stage !== "complete")}
                      onPress={() => {
                        const backend = props.backend;
                        const id = job().id;
                        if (backend) void submit(() => backend.retry(id));
                      }} />
                  </If>
                </Card>
              )}
            </Each>
          </View>
        </If>
        <If when={error()}><Text class="text-(length:--type-sm) text-destructive">{error()}</Text></If>
      </If>
    </Scroll>
  );
}
