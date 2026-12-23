import { batch, cleanup, computed, createAnimatedValue, effect, linkedSignal, Scroll, signal, Text, View, type ViewRef } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { trackerKeyId, type AppRouter, type AssignmentSwap, type Bone, type EngineStore, type ProfileEpoch, type TrackerKey, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import { AlertDialog, Button, Dialog, Icon, Progress, Sheet, Switch } from "../../ui";
import {
  assignmentDeviceIcon,
  conflictsOnBone,
  handSlotClass,
  isWristBone,
  trackerName,
  type TrackerDetails,
  type TrackerDetailsLookup,
} from "../../lib/trackerDisplay";
import { createTrackerVelocityTracker, trackerGlowStyle } from "../../lib/trackerVelocity";
import { BodyFigureSelector, type SlotOccupant } from "./BodyFigureSelector";
import { boneLabel } from "./bodyFigures";
import { computeAssignmentWarnings, getOfferedBodyParts } from "./bodyPartPrerequisites";

let neckAcknowledged = false;

type Selection = { kind: "tracker"; key: TrackerKeyId; epoch: ProfileEpoch } | { kind: "part"; bone: Bone; epoch: ProfileEpoch };
type Point = { x: number; y: number };
type AssignmentSnapshot = readonly { readonly key: TrackerKey; readonly bone: Bone | null }[];
type UndoEdit = AssignmentSwap | { epoch: ProfileEpoch; snapshot: AssignmentSnapshot };

export interface TapSetupEvent {
  readonly seq: number;
  readonly key: TrackerKey;
}

export interface BodyAssignmentPageProps {
  store: EngineStore;
  router: AppRouter;
  alonePage?: boolean;
  trackerDetails?: TrackerDetailsLookup;
  dongleNames?: Readonly<Record<string, string | null | undefined>>;
  setTapSetupMode?: (enabled: boolean) => void | Promise<void>;
  pollTapSetup?: () => TapSetupEvent | null;
  onConnect?: () => void;
  onAssigned?: () => void;
}

function defaultTrackerName(tracker: TrackerSummary, details?: TrackerDetails): string {
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "Driver": return details?.model?.trim() || identity.hardwareId.hardwareId;
    case "External": return details?.model?.trim() || `ext:${identity.hardwareId.scheme}:${identity.hardwareId.id}`;
    case "Udp":
    case "HidRadio":
    case "HidRadioV3":
      return `Tracker #${tracker.key.slot + 1}`;
  }
}

export function resolveTrackerLabel(tracker: TrackerSummary, lookup?: TrackerDetailsLookup): { primary: string; secondary?: string } {
  const details = lookup?.(trackerKeyId(tracker.key));
  const fallback = defaultTrackerName(tracker, details);
  const custom = trackerName(tracker, details);
  return custom !== fallback ? { primary: custom, secondary: fallback } : { primary: fallback };
}

function dongleGroupId(tracker: TrackerSummary): string | null {
  return tracker.dongleId?.trim() || null;
}

function wristRoleInfo(
  tracker: TrackerSummary,
  t: Translate,
): { label: string; tone: "neutral" | "primary" | "warning" } {
  if (handSlotClass(tracker) === "external") {
    return { label: t("onboarding-assign_trackers-role-controller"), tone: "neutral" };
  }
  if (tracker.fallbackActive) {
    return { label: t("tracker-status-fallback"), tone: "warning" };
  }
  return { label: t("onboarding-assign_trackers-role-fallback"), tone: "primary" };
}

interface AssignmentRowProps {
  tracker: TrackerSummary;
  detailsLookup?: TrackerDetailsLookup;
  t: EngineStore["t"];
  velocity: () => number;
  selected: boolean;
  dragging?: boolean;
  disabled: boolean;
  drag: boolean;
  onSelect: () => void;
  onDragStart: () => void;
  onDragEnd: (point: Point | null) => void;
}

function AssignmentRow(props: AssignmentRowProps) {
  const x = createAnimatedValue(0);
  const names = computed(() => resolveTrackerLabel(props.tracker, props.detailsLookup));
  const glow = computed(() => trackerGlowStyle(props.velocity()));
  return (
    <View
      class={props.dragging ? "opacity-40" : undefined}
      pan={props.drag && !props.disabled ? { x } : undefined}
      onPanStart={props.drag && !props.disabled ? props.onDragStart : undefined}
      onPanEnd={props.drag ? (event) => {
        x.set(0);
        props.onDragEnd(event.cancelled ? null : { x: event.origin.x + event.translation.x, y: event.origin.y + event.translation.y });
      } : undefined}
    >
      <Button
        onPress={props.onSelect}
        size="md"
        class={`h-auto min-h-12 w-full justify-between gap-2 overflow-hidden rounded-lg border px-2.5 py-2 ${
          props.selected ? "border-ring bg-primary/20" : "border-border bg-card/90"
        }`}
        style={glow()}
        variant={props.selected ? "primary" : "secondary"}
        disabled={props.disabled}
        accessibilityLabel={names().primary}
        selected={props.selected}
      >
        <View class="min-w-0 flex-1 flex-row items-center gap-2.5">
          <View class="size-8 shrink-0 items-center justify-center rounded-md bg-primary/15">
            <Icon name={assignmentDeviceIcon(props.tracker)} size={16} tone="primary" />
          </View>
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="truncate text-(length:--type-sm) font-semibold text-foreground">{names().primary}</Text>
            <If when={names().secondary}>
              {(sub) => <Text class="truncate text-(length:--type-xs) text-muted-foreground">{sub()}</Text>}
            </If>
          </View>
        </View>
        <View class="shrink-0">
          <TrackerStatusBadge tracker={props.tracker} t={props.t} showTelemetry={false} />
        </View>
      </Button>
    </View>
  );
}

/** Selects trackers by stable registry key and delegates replacement to the engine's single assignment command. */
export function BodyAssignmentPage(props: BodyAssignmentPageProps) {
  const t: Translate = (key, args) => props.store.t(key, args);
  const wide = () => props.router.breakpoints().dragDropAssignment;
  const velocityTracker = createTrackerVelocityTracker(props.store);
  const selection = signal<Selection | null>(null);
  const sheetOpen = signal(false);
  const tapDialogOpen = signal(false);
  const mirror = signal(true);
  const showAll = signal(false);
  const collapsedGroups = signal<Record<string, boolean>>({});
  const undoStack = linkedSignal<readonly UndoEdit[]>(() => {
    props.store.profileEpoch();
    return [];
  });
  const notice = signal<string | null>(null);
  const busy = signal(false);
  const dragging = signal<TrackerKeyId | null>(null);
  const dragPoint = signal<Point | null>(null);
  const dragTracker = computed(() => {
    const key = dragging();
    return key ? props.store.tracker(key) : undefined;
  });
  const dragLabel = computed(() => {
    const tracker = dragTracker();
    return tracker ? resolveTrackerLabel(tracker, props.trackerDetails) : undefined;
  });
  const error = signal<string | null>(null);
  let dragSource: { key: TrackerKeyId; epoch: ProfileEpoch; bone: Bone | null } | null = null;
  let mounted = true;
  let lastTapSeq = props.pollTapSetup?.()?.seq ?? 0;

  if (props.setTapSetupMode) {
    void props.setTapSetupMode(true);
  }
  cleanup(() => {
    mounted = false;
    if (props.setTapSetupMode) {
      void props.setTapSetupMode(false);
    }
  });

  const sections = computed(() => {
    const assigned: TrackerKeyId[] = [];
    const unassigned: TrackerKeyId[] = [];
    const occupants = new Map<Bone, TrackerSummary[]>();
    const assignedRoles = new Set<Bone>();
    const dongleGroups = new Map<string, TrackerKeyId[]>();
    const directUnassigned: TrackerKeyId[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (!tracker) continue;
      if (tracker.assignedBone) {
        assigned.push(key);
        const list = occupants.get(tracker.assignedBone) ?? [];
        list.push(tracker);
        if (list.length > 1) {
          list.sort((a, b) => (handSlotClass(a) === "external" ? 0 : 1) - (handSlotClass(b) === "external" ? 0 : 1));
        }
        occupants.set(tracker.assignedBone, list);
        assignedRoles.add(tracker.assignedBone);
      } else if (tracker.status.kind !== "Disconnected") {
        unassigned.push(key);
        const dongle = dongleGroupId(tracker);
        if (dongle) {
          const list = dongleGroups.get(dongle) ?? [];
          list.push(key);
          dongleGroups.set(dongle, list);
        } else {
          directUnassigned.push(key);
        }
      }
    }
    return {
      assigned,
      unassigned,
      occupants,
      assignedRoles,
      dongleGroups: [...dongleGroups.entries()].map(([id, keys]) => ({ id, keys })),
      directUnassigned,
    };
  });
  const total = computed(() => sections().assigned.length + sections().unassigned.length);
  const offeredParts = computed(() => getOfferedBodyParts(sections().assignedRoles));
  const warnings = computed(() => computeAssignmentWarnings(sections().assignedRoles, t));

  const toggleGroup = (id: string) => {
    const current = collapsedGroups();
    collapsedGroups.set({ ...current, [id]: !current[id] });
  };
  const groupTitle = (id: string) => props.dongleNames?.[id]?.trim() || t("home-connection_group-dongle", { id });

  const pending = computed(() => {
    const current = selection();
    if (!current || current.epoch !== props.store.profileEpoch()) return null;
    return current.kind === "tracker" && !props.store.tracker(current.key) ? null : current;
  });
  const pendingPart = computed(() => {
    const current = pending();
    return current?.kind === "part" ? current.bone : null;
  });
  const pendingTracker = computed(() => {
    const current = pending();
    return current?.kind === "tracker" ? props.store.tracker(current.key) : undefined;
  });
  const partOccupants = computed(() => {
    const part = pendingPart();
    return part ? (sections().occupants.get(part) ?? []) : [];
  });

  const dropTargets = new Map<ViewRef, Bone>();
  const registerDropTarget = (bone: Bone, ref: ViewRef) => {
    dropTargets.set(ref, bone);
    return () => { dropTargets.delete(ref); };
  };
  let figureViewport!: ViewRef;
  let unassignZoneRef!: ViewRef;

  const clear = () => {
    batch(() => {
      selection.set(null);
      sheetOpen.set(false);
      tapDialogOpen.set(false);
    });
  };
  const run = async (dispatch: () => Promise<void>) => {
    if (busy()) return;
    busy.set(true);
    error.set(null);
    try {
      await dispatch();
    } catch (failure) {
      if (mounted) error.set(failure instanceof Error ? failure.message : t("onboarding-assign_trackers-update_error"));
    } finally {
      if (mounted) busy.set(false);
    }
  };

  const captureSnapshot = (): AssignmentSnapshot => {
    const entries: { key: TrackerKey; bone: Bone | null }[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (tracker) entries.push({ key: tracker.key, bone: tracker.assignedBone ?? null });
    }
    return entries;
  };

  const pushUndo = (edit: UndoEdit) => {
    if (mounted && edit.epoch === props.store.profileEpoch()) {
      undoStack.update((prev) => [...prev.slice(-19), edit]);
    }
  };

  const assign = async (key: TrackerKeyId, bone: Bone | null, epoch: ProfileEpoch, from?: Bone | null) => {
    const tracker = props.store.tracker(key);
    if (!tracker || epoch !== props.store.profileEpoch()) throw new Error(t("onboarding-assign_trackers-stale"));
    if (from !== undefined && (tracker.assignedBone ?? null) !== from) {
      throw new Error(t("onboarding-assign_trackers-changed"));
    }
    if ((tracker.assignedBone ?? null) === bone) {
      clear();
      return;
    }
    const occupant = () => bone
      ? sections().occupants.get(bone)?.find((occ) => trackerKeyId(occ.key) !== key && conflictsOnBone(tracker, occ, bone))
      : undefined;
    const previous = occupant();
    const swap = from && bone && previous
      ? { tracker: tracker.key, bone: from, other: previous.key, otherBone: bone, epoch }
      : null;
    if ((bone === "Neck" || swap?.bone === "Neck") && !neckAcknowledged) {
      const warning = await AlertDialog.show({
        title: boneLabel(t, "Neck"),
        description: props.store.tRich("tracker_selection_menu-neck_warning").map((span) => "text" in span ? span.text : span.label).join(""),
        actions: [
          { id: "cancel", label: t("tracker_selection_menu-neck_warning-cancel"), role: "cancel" },
          { id: "accept", label: t("tracker_selection_menu-neck_warning-done") },
        ],
        closeOnEscape: true,
      });
      if (!mounted || warning.action !== "accept") return;
      neckAcknowledged = true;
    }
    if (!swap && previous && previous.status.kind !== "Disconnected") {
      const replace = await AlertDialog.show({
        title: t("onboarding-assign_trackers-replace_title", { part: boneLabel(t, bone) }),
        description: t("onboarding-assign_trackers-replace_desc", {
          tracker: resolveTrackerLabel(previous, props.trackerDetails).primary,
        }),
        actions: [
          { id: "cancel", label: t("onboarding-assign_trackers-tap_modal-cancel"), role: "cancel" },
          { id: "replace", label: t("onboarding-assign_trackers-replace_confirm"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (!mounted || replace.action !== "replace") return;
    }
    if (!mounted) return;
    notice.set(null);
    if (swap) {
      await props.store.swapTrackerAssignments(swap);
      pushUndo({ ...swap, bone: swap.otherBone, otherBone: swap.bone });
    } else {
      const latest = occupant();
      if (latest && (!previous || trackerKeyId(latest.key) !== trackerKeyId(previous.key))) {
        throw new Error(t("onboarding-assign_trackers-changed"));
      }
      const before = captureSnapshot();
      await props.store.assignTracker(tracker.key, bone, epoch);
      pushUndo({ epoch, snapshot: before });
    }
    if (bone !== null) props.onAssigned?.();
    if (mounted) clear();
  };

  // Poll hardware double-tap / button setup notifications while a body part is armed.
  effect(() => {
    const poll = props.pollTapSetup;
    const part = pendingPart();
    if (!poll || !part) return;
    // Discard taps that occurred before this body part was armed.
    lastTapSeq = poll()?.seq ?? lastTapSeq;
    const timer = setInterval(() => {
      if (!mounted) return;
      const event = poll();
      if (!event || event.seq <= lastTapSeq) return;
      lastTapSeq = event.seq;
      if (busy()) return;
      const current = pending();
      if (current?.kind !== "part") return;
      const keyId = trackerKeyId(event.key);
      if (!props.store.tracker(keyId)) return;
      void run(() => assign(keyId, current.bone, current.epoch));
    }, 80);
    cleanup(() => clearInterval(timer));
  });

  const selectPart = (bone: Bone) => {
    if (busy()) return;
    const epoch = props.store.profileEpoch();
    if (epoch === null) return;
    const current = pending();
    if (current?.kind === "tracker") {
      void run(() => assign(current.key, bone, current.epoch));
    } else if (current?.bone === bone) {
      clear();
    } else {
      error.set(null);
      selection.set({ kind: "part", bone, epoch });
      if (wide()) tapDialogOpen.set(true);
      else sheetOpen.set(true);
    }
  };
  const selectTracker = (key: TrackerKeyId) => {
    if (busy()) return;
    const epoch = props.store.profileEpoch();
    if (epoch === null) return;
    const current = pending();
    if (current?.kind === "part") {
      void run(() => assign(key, current.bone, current.epoch));
    } else if (current?.key === key) {
      clear();
    } else {
      error.set(null);
      selection.set({ kind: "tracker", key, epoch });
      sheetOpen.set(false);
      tapDialogOpen.set(false);
    }
  };

  const startDrag = (key: TrackerKeyId) => {
    const epoch = props.store.profileEpoch();
    const tracker = props.store.tracker(key);
    if (epoch === null || !tracker || busy()) return;
    dragSource = { key, epoch, bone: tracker.assignedBone ?? null };
    dragging.set(key);
  };

  const dropTracker = (key: TrackerKeyId, point: Point | null) => {
    const source = dragSource;
    dragSource = null;
    batch(() => {
      dragging.set(null);
      dragPoint.set(null);
    });
    if (!point || !source || source.key !== key || !wide() || busy()) return;
    void run(async () => {
      const contains = (rect: Awaited<ReturnType<ViewRef["measure"]>>) => rect &&
        point.x >= rect.pagePosition.x && point.y >= rect.pagePosition.y &&
        point.x < rect.pagePosition.x + rect.bounds.size.width && point.y < rect.pagePosition.y + rect.bounds.size.height;
      if (unassignZoneRef && contains(await unassignZoneRef.measure()) && mounted) {
        if (source.bone) await assign(key, null, source.epoch, source.bone);
        return;
      }
      if (!figureViewport || !contains(await figureViewport.measure()) || !mounted) return;
      const measured = await Promise.all([...dropTargets].map(async ([ref, bone]) => ({ ref, bone, rect: await ref.measure() })));
      const part = measured.find((target) => dropTargets.has(target.ref) && contains(target.rect));
      if (part && mounted && wide()) await assign(key, part.bone, source.epoch, source.bone);
    });
  };

  const resetAssignments = () => {
    const epoch = props.store.profileEpoch();
    const assignedCount = sections().assigned.length;
    if (epoch === null || assignedCount === 0) return;
    void run(async () => {
      const answer = await AlertDialog.show({
        title: t("onboarding-assign_trackers-reset_assignments"),
        description: t("onboarding-assign_trackers-reset_confirm_count", { count: assignedCount }),
        actions: [
          { id: "cancel", label: t("onboarding-assign_trackers-tap_modal-cancel"), role: "cancel" },
          { id: "reset", label: t("onboarding-assign_trackers-reset_assignments"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (answer.action !== "reset") return;
      const before = captureSnapshot();
      if (props.store.resetTrackerAssignments) {
        await props.store.resetTrackerAssignments(epoch);
      } else {
        for (const key of sections().assigned) {
          if (!mounted) return;
          const tracker = props.store.tracker(key);
          if (tracker?.assignedBone) await props.store.assignTracker(tracker.key, null, epoch);
        }
      }
      if (mounted) {
        pushUndo({ epoch, snapshot: before });
        notice.set(null);
        clear();
      }
    });
  };

  const undoLastEdit = () => {
    const edit = undoStack().at(-1);
    if (!edit || edit.epoch !== props.store.profileEpoch()) return;
    void run(async () => {
      if ("snapshot" in edit) {
        for (const unassign of [true, false]) {
          for (const { key, bone } of edit.snapshot) {
            if (!mounted) return;
            if ((bone === null) !== unassign) continue;
            const current = props.store.tracker(key);
            if (current && (current.assignedBone ?? null) !== bone) {
              await props.store.assignTracker(key, bone, edit.epoch);
            }
          }
        }
      } else {
        await props.store.swapTrackerAssignments(edit);
      }
      if (mounted && edit.epoch === props.store.profileEpoch()) {
        undoStack.update((items) => items.slice(0, -1));
        notice.set(t("onboarding-assign_trackers-reset_undone"));
        clear();
      }
    });
  };

  const renderTrackerRow = (key: TrackerKeyId) => (
    <If when={props.store.tracker(key)}>
      {(tracker) => (
        <AssignmentRow
          tracker={tracker()}
          detailsLookup={props.trackerDetails}
          t={t}
          velocity={() => velocityTracker.velocity(key)}
          selected={dragging() === key || (pending()?.kind === "tracker" && pendingTracker() === tracker())}
          dragging={dragging() === key}
          disabled={busy() || props.store.profileEpoch() === null}
          drag={wide()}
          onSelect={() => selectTracker(key)}
          onDragStart={() => startDrag(key)}
          onDragEnd={(point) => dropTracker(key, point)}
        />
      )}
    </If>
  );

  const renderUnassignedBody = () => (
    <If when={total() > 0} else={(
      <View class="flex-1 items-center justify-center gap-3 py-10 text-center">
        <View class="size-14 items-center justify-center rounded-full bg-secondary">
          <Icon name="tracker" size={28} tone="muted-foreground" />
        </View>
        <Text role="header" class="text-center text-(length:--type-base) font-semibold text-foreground">
          {t("onboarding-assign_trackers-no_trackers-title")}
        </Text>
        <Text class="text-center text-(length:--type-sm) text-muted-foreground">
          {t("onboarding-assign_trackers-no_trackers-description")}
        </Text>
        <Button
          variant="primary"
          label={t("onboarding-assign_trackers-no_trackers-connect")}
          onPress={() => {
            if (props.onConnect) props.onConnect();
            else props.router.navigate("/onboarding/add-trackers", { alonePage: true });
          }}
        />
      </View>
    )}>
      <If when={sections().unassigned.length > 0} else={(
        <View class="flex-1 items-center justify-center gap-3 py-10">
          <View class="size-14 items-center justify-center rounded-full bg-success/20">
            <Icon name="check" size={28} tone="success" />
          </View>
          <Text role="header" class="text-center text-(length:--type-base) font-semibold text-success">
            {t("onboarding-assign_trackers-all_assigned-title")}
          </Text>
          <Text class="text-center text-(length:--type-sm) text-muted-foreground">
            {t("onboarding-assign_trackers-all_assigned-description")}
          </Text>
        </View>
      )}>
        <View class="gap-3">
          <Each of={sections().dongleGroups} key={(group) => group.id}>
            {(group) => {
              const collapsed = () => !!collapsedGroups()[group().id];
              return (
                <View class="gap-2">
                  <Button
                    variant="ghost"
                    size="sm"
                    class="h-8 w-full justify-between px-1"
                    onPress={() => toggleGroup(group().id)}
                  >
                    <View class="min-w-0 flex-1 flex-row items-center gap-2">
                      <View class="size-6 shrink-0 items-center justify-center rounded-full bg-primary/20">
                        <Icon name="usb" size={14} tone="primary" />
                      </View>
                      <Text class="truncate text-(length:--type-xs) font-semibold text-foreground">
                        {groupTitle(group().id)}
                      </Text>
                    </View>
                    <Icon name={collapsed() ? "chevron-right" : "chevron-down"} size={14} tone="muted-foreground" />
                  </Button>
                  <If when={!collapsed()}>
                    <View class="ms-3 gap-2 border-s border-dashed border-border ps-3">
                      <Each of={group().keys}>{(key) => renderTrackerRow(key())}</Each>
                    </View>
                  </If>
                </View>
              );
            }}
          </Each>
          <If when={sections().directUnassigned.length > 0}>
            <View class="gap-2">
              <Each of={sections().directUnassigned}>{(key) => renderTrackerRow(key())}</Each>
            </View>
          </If>
        </View>
      </If>
    </If>
  );

  const renderLeftPanel = () => (
    <View class="w-72 xl:w-80 min-h-0 shrink-0 border-e border-border flex-col" ref={unassignZoneRef}>
      <View class="shrink-0 gap-2.5 p-4 pb-2">
        <View class="gap-1">
          <Text role="header" class="text-(length:--type-xl) font-bold text-foreground">{t("onboarding-assign_trackers-title")}</Text>
          <Text class="text-(length:--type-sm) text-muted-foreground">{t("onboarding-assign_trackers-drag_description")}</Text>
        </View>
        <View class="flex-row items-center gap-2.5">
          <Text class="shrink-0 text-(length:--type-xs) text-muted-foreground">
            {t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })}
          </Text>
          <View class="flex-1">
            <Progress value={total() > 0 ? sections().assigned.length / total() * 100 : 0} />
          </View>
        </View>
        <View class="self-start">
          <Switch
            checked={showAll()}
            onChange={(event) => showAll.set(event.checked)}
            label={t("onboarding-assign_trackers-show_all")}
          />
        </View>
        <If when={pendingTracker()}>
          {(tracker) => (
            <View class="flex-row items-center justify-between gap-2 rounded-lg border border-ring/60 bg-primary/15 px-2.5 py-1.5">
              <Text class="min-w-0 flex-1 text-(length:--type-xs) text-foreground">
                {t("onboarding-assign_trackers-mobile-choose_spot", {
                  tracker: resolveTrackerLabel(tracker(), props.trackerDetails).primary,
                })}
              </Text>
              <Button size="sm" variant="ghost" label={t("onboarding-assign_trackers-tap_modal-cancel")} onPress={clear} />
            </View>
          )}
        </If>
        <If when={notice()}>
          {(message) => <Text class="text-(length:--type-xs) text-success">{message()}</Text>}
        </If>
        <If when={error()}>
          {(message) => <Text class="text-(length:--type-xs) text-destructive" accessibilityLiveRegion="assertive">{message()}</Text>}
        </If>
      </View>
      <Scroll class="min-h-0 flex-1" contentClass="flex-1 px-4 py-2">
        {renderUnassignedBody()}
      </Scroll>
      <If when={warnings().summary}>
        {(summary) => (
          <View class="shrink-0 p-3 pt-1">
            <View class="flex-row items-start gap-2 rounded-lg border border-warning/50 bg-warning/15 px-3 py-2">
              <Icon name="alert-triangle" size={16} tone="warning" />
              <Text class="min-w-0 flex-1 text-(length:--type-xs) text-foreground">{summary()}</Text>
            </View>
          </View>
        )}
      </If>
    </View>
  );

  const renderPartOccupantRow = (bone: Bone, tracker: TrackerSummary) => {
    const role = isWristBone(bone) ? wristRoleInfo(tracker, t) : undefined;
    const unassignTarget = role ? role.label : boneLabel(t, bone);
    return (
      <View
        testID={`part-occupant-${bone}-${handSlotClass(tracker)}`}
        class="flex-row items-center justify-between gap-2 rounded-lg border border-border bg-secondary/40 px-3 py-2"
      >
        <View class="min-w-0 flex-1 flex-row items-center gap-2.5">
          <Icon
            name={assignmentDeviceIcon(tracker)}
            size={16}
            tone={role?.tone === "warning" ? "warning" : "primary"}
            class="shrink-0"
          />
          <View class="min-w-0 flex-1 gap-0.5">
            <If when={role}>
              {(r) => (
                <Text
                  class={`truncate text-(length:--type-xs) font-semibold leading-tight ${
                    r().tone === "warning"
                      ? "text-warning"
                      : r().tone === "primary"
                        ? "text-primary"
                        : "text-muted-foreground"
                  }`}
                >
                  {r().label}
                </Text>
              )}
            </If>
            <Text class="truncate text-(length:--type-sm) font-medium leading-tight text-foreground">
              {resolveTrackerLabel(tracker, props.trackerDetails).primary}
            </Text>
          </View>
        </View>
        <Button
          size="sm"
          variant="ghost"
          disabled={busy()}
          label={t("onboarding-assign_trackers-mobile-unassign", { part: unassignTarget })}
          onPress={() => {
            const epoch = pending()?.epoch;
            if (epoch != null) void run(() => assign(trackerKeyId(tracker.key), null, epoch));
          }}
        />
      </View>
    );
  };

  const renderCompactList = () => (
    <View class="gap-4 p-4">
      <If when={pendingPart()}>
        {(bone) => (
          <View class="gap-2">
            <Text role="header" class="font-semibold text-foreground">
              {t("onboarding-assign_trackers-mobile-choose_tracker", { part: boneLabel(t, bone()) })}
            </Text>
            <Each of={partOccupants()} key={(tracker) => trackerKeyId(tracker.key)}>
              {(tracker) => renderPartOccupantRow(bone(), tracker())}
            </Each>
          </View>
        )}
      </If>
      {renderUnassignedBody()}
    </View>
  );

  const slotOccupantsFor = (bone: Bone): readonly SlotOccupant[] | undefined => {
    const list = sections().occupants.get(bone);
    if (!list || list.length === 0) return undefined;
    const wrist = isWristBone(bone);
    return list.map((tr) => {
      const role = wrist ? wristRoleInfo(tr, t) : undefined;
      return {
        key: trackerKeyId(tr.key),
        label: resolveTrackerLabel(tr, props.trackerDetails).primary,
        icon: assignmentDeviceIcon(tr),
        roleLabel: role?.label,
        roleTone: role?.tone,
      };
    });
  };

  const renderFigureSelector = () => (
    <BodyFigureSelector
      t={t}
      tName={(bone) => {
        const list = sections().occupants.get(bone);
        if (!list || list.length === 0) return undefined;
        return list.map((tr) => resolveTrackerLabel(tr, props.trackerDetails).primary).join(" + ");
      }}
      slotTrackerKey={(bone) => {
        const list = sections().occupants.get(bone);
        const primary = list?.[list.length - 1];
        return primary ? trackerKeyId(primary.key) : undefined;
      }}
      slotOccupants={slotOccupantsFor}
      velocityFor={velocityTracker.velocity}
      offeredParts={offeredParts()}
      partWarnings={warnings().warningsByPart}
      requiredRoles={warnings().requiredRoles}
      isTargeting={dragging() !== null || pending()?.kind === "tracker"}
      draggingKey={dragging()}
      selected={pendingPart() ?? pendingTracker()?.assignedBone}
      wide={wide()}
      mirror={mirror()}
      showAll={showAll()}
      canResetAssignments={sections().assigned.length > 0}
      canUndo={undoStack().length > 0}
      onResetAssignments={resetAssignments}
      onUndo={undoLastEdit}
      onMirrorChange={(event) => mirror.set(event.mirror)}
      disabled={busy() || props.store.profileEpoch() === null}
      onSelect={(event) => selectPart(event.bone)}
      onDragAssignedStart={startDrag}
      onDragAssignedEnd={dropTracker}
      registerDropTarget={registerDropTarget}
    />
  );

  return (
    <View
      class="flex-1 min-h-0"
      onMouseMove={wide() ? (event) => { if (dragging()) dragPoint.set(event.position); } : undefined}
      onMouseLeave={wide() ? () => dragPoint.set(null) : undefined}
    >
      <If when={!wide()}>
        <View class="shrink-0 gap-1.5 border-b border-border px-3 py-2.5">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text role="header" class="text-(length:--type-lg) font-bold text-foreground">{t("onboarding-assign_trackers-title")}</Text>
            <Switch size="sm" checked={showAll()} onChange={(event) => showAll.set(event.checked)} label={t("onboarding-assign_trackers-show_all-short")} />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("onboarding-assign_trackers-description")}</Text>
          <If when={total() > 0}>
            <Progress value={sections().assigned.length / total() * 100}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })}
              </Text>
            </Progress>
          </If>
          <If when={error()}>{(message) => <Text class="text-(length:--type-xs) text-destructive" accessibilityLiveRegion="assertive">{message()}</Text>}</If>
        </View>
      </If>
      <View class={wide() ? "flex-1 min-h-0 flex-row" : "flex-1 min-h-0"}>
        <If when={wide()}>{renderLeftPanel()}</If>
        <View class="flex-1 min-h-0 min-w-0" ref={figureViewport}>
          <If when={wide()} else={(
            <Scroll class="flex-1 min-h-0" contentClass="p-3">
              {renderFigureSelector()}
            </Scroll>
          )}>
            <View class="flex-1 min-h-0 p-4">
              {renderFigureSelector()}
            </View>
          </If>
        </View>
        <If when={!wide()}>
          <View class="shrink-0 flex-row items-center gap-2 border-t border-border px-3 py-2">
            <Button size="sm" variant="secondary" icon="tracker" label={t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })} onPress={() => sheetOpen.set(true)} disabled={busy()} />
            <If when={pending()}><Button size="sm" variant="ghost" label={t("onboarding-assign_trackers-tap_modal-cancel")} onPress={clear} disabled={busy()} /></If>
          </View>
          <Sheet
            accessibilityLabel={t("onboarding-assign_trackers-title")}
            open={sheetOpen()}
            onOpenChange={(event) => { if (!event.open && !busy()) clear(); }}
            closeOnBackdropPress={!busy()}
            closeOnEscape={!busy()}
            closeOnSwipe={!busy()}
            detents={["medium", "large"]}
            grabber
            grabberAccessibilityLabel={t("onboarding-assign_trackers-title")}
          >
            <Scroll class="flex-1">{renderCompactList()}</Scroll>
            <If when={error()}>{(message) => <Text class="text-destructive" accessibilityLiveRegion="assertive">{message()}</Text>}</If>
            <Button variant="ghost" label={t("onboarding-connect_tracker-close")} onPress={clear} disabled={busy()} />
          </Sheet>
        </If>
      </View>
      <Dialog
        open={wide() && tapDialogOpen() && pendingPart() !== null}
        onOpenChange={(event) => { if (!event.open && !busy()) clear(); }}
        accessibilityLabel={t("onboarding-assign_trackers-tap_modal-title")}
        class="max-w-md"
      >
        <If when={pendingPart()}>
          {(bone) => (
            <View class="gap-4">
              <View class="items-center gap-1.5">
                <Text role="header" class="text-(length:--type-lg) font-bold text-foreground">
                  {t("onboarding-assign_trackers-tap_modal-title")}
                </Text>
                <Text class="text-(length:--type-base) font-semibold text-primary">{boneLabel(t, bone())}</Text>
                <Text class="text-center text-(length:--type-xs) text-muted-foreground">
                  {t("onboarding-assign_trackers-tap_modal-description")}
                </Text>
              </View>
              <If when={partOccupants().length > 0}>
                <View class="gap-1.5">
                  <Each of={partOccupants()} key={(tracker) => trackerKeyId(tracker.key)}>
                    {(tracker) => renderPartOccupantRow(bone(), tracker())}
                  </Each>
                </View>
              </If>
              <If when={sections().unassigned.length > 0}>
                <Scroll class="max-h-56" contentClass="gap-1.5">
                  <Each of={sections().unassigned}>{(key) => renderTrackerRow(key())}</Each>
                </Scroll>
              </If>
              <View class="flex-row flex-wrap items-center justify-end gap-2">
                <Button variant="secondary" label={t("onboarding-assign_trackers-tap_modal-cancel")} onPress={clear} disabled={busy()} />
              </View>
            </View>
          )}
        </If>
      </Dialog>
      <If when={wide() && dragLabel() ? dragPoint() : null}>
        {(point) => (
          <View
            class="pointer-events-none absolute z-50 w-56 flex-row items-center gap-2.5 rounded-xl border-2 border-ring bg-card px-3 py-2 shadow-lg"
            accessible={false}
            style={{ left: Math.max(8, point().x - 112), top: Math.max(8, point().y - 64) }}
          >
            <View class="size-8 shrink-0 items-center justify-center rounded-lg bg-primary/20">
              <Icon name={dragTracker() ? assignmentDeviceIcon(dragTracker()!) : "tracker"} size={16} tone="primary" />
            </View>
            <View class="min-w-0 flex-1">
              <Text class="truncate text-(length:--type-sm) font-semibold leading-tight text-foreground">
                {dragLabel()?.primary ?? ""}
              </Text>
              <If when={dragLabel()?.secondary}>
                {(sub) => <Text class="truncate text-(length:--type-xs) leading-tight text-muted-foreground">{sub()}</Text>}
              </If>
            </View>
          </View>
        )}
      </If>
    </View>
  );
}
