import { cleanup, effect, linkedSignal, signal, Text, untracked, View, type JSX } from "nsh";
import type { Bone, Stop, TrackerSummary, Translate } from "../../store";

/** Time span of the live diagnostic history retained while the page is mounted. */
export type DetailWindow = 10 | 30 | 60 | 120 | 300;

export interface DiagnosticSlotProps<T> {
  frame: T | null;
  windowSec: DetailWindow;
  onWindowChange: (seconds: DetailWindow) => void;
  available: boolean;
  t: Translate;
}

/** The app supplies this renderer from its diagnostics module. */
export type DiagnosticSlot<T> = (props: DiagnosticSlotProps<T>) => JSX.Element;

export function observeDetail<S, T>(
  target: () => S | undefined,
  attach: (source: S, publish: (value: T) => void) => Stop | undefined,
) {
  const value = linkedSignal<T | null>(() => { target(); return null; });
  const failed = linkedSignal(() => { target(); return false; });
  effect(() => {
    const source = target();
    if (!source) return;
    let active = true;
    const stop = untracked(() => {
      try {
        return attach(source, (next) => { if (active) value.set(next); });
      } catch {
        failed.set(true);
      }
    });
    return () => {
      active = false;
      stop?.();
    };
  });
  return { value, failed };
}

export function detailAction() {
  const busy = signal(false);
  const error = signal<string | null>(null);
  let mounted = true;
  cleanup(() => { mounted = false; });
  const run = async (message: string, perform: (isMounted: () => boolean) => Promise<void>) => {
    if (busy()) return;
    error.set(null);
    busy.set(true);
    try {
      await perform(() => mounted);
    } catch {
      if (mounted) error.set(message);
    } finally {
      if (mounted) busy.set(false);
    }
  };
  return { busy, error, run };
}

export function DetailMetric(props: { label: string; value?: number | string | null; icon?: JSX.Element }) {
  return (
    <View class="flex-row items-baseline justify-between gap-3 py-0.5">
      <Text style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-xs) text-muted-foreground">{props.label}</Text>
      <View class="shrink-0 flex-row items-center gap-1">
        {props.icon}
        <Text style={{ numberOfLines: 1 }} class="shrink-0 text-end text-(length:--type-xs) font-medium tabular-nums text-card-foreground">
          {props.value ?? "—"}
        </Text>
      </View>
    </View>
  );
}

export function measurement(value: number | null | undefined, unit: string, decimals = 0): string | null {
  if (value == null || !Number.isFinite(value)) return null;
  return `${value.toFixed(decimals)}${unit}`;
}

export function percentage(ratio: number | null | undefined, decimals = 0): string | null {
  return measurement(ratio == null ? null : ratio * 100, "%", decimals);
}

/** The ID is transport-specific; HID matches upstream's compact uppercase hex identifier. */
export function hardwareIdentifier(tracker: TrackerSummary): string | null {
  if (tracker.identity.kind !== "Persistent") return null;
  const id = tracker.identity.hardwareId;
  switch (id.kind) {
    case "Udp":
      return id.deviceMacOrHost;
    case "Driver":
      return id.hardwareId;
    case "External":
      return `ext:${id.scheme}:${id.id}`;
    case "HidRadio":
    case "HidRadioV3": {
      const bytes = id.kind === "HidRadio" ? id.wirelessAddr : id.hardwareId;
      return bytes.map((part) => part.toString(16).padStart(2, "0")).join(":").toUpperCase();
    }
  }
}

export function boneLabel(t: Translate, bone: Bone | null | undefined): string {
  return t(bone ? `body_part-${bone.replace(/[a-z][A-Z]/g, (pair) => `${pair[0]}_${pair[1]}`).toUpperCase()}` : "body_part-NONE");
}

/** User-facing default display name matching upstream's `Tracker #N` numbering. */
export function trackerDisplayName(tracker: TrackerSummary, t: Translate, model?: string | null): string {
  if (tracker.identity.kind === "Ephemeral") return tracker.identity.name;
  if (tracker.assignedBone) return boneLabel(t, tracker.assignedBone);
  switch (tracker.identity.hardwareId.kind) {
    case "Driver":
      return model?.trim() || tracker.identity.hardwareId.hardwareId;
    case "External":
      return model?.trim() || `ext:${tracker.identity.hardwareId.scheme}:${tracker.identity.hardwareId.id}`;
    case "Udp":
    case "HidRadio":
    case "HidRadioV3":
      return `Tracker #${tracker.key.slot + 1}`;
  }
}

