import { batch, cleanup, computed, createAnimatedValue, Scroll, signal, Text, View, type ViewRef } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { trackerKeyId, type AppRouter, type Bone, type EngineStore, type ProfileEpoch, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import { AlertDialog, Badge, Button, Icon, Progress, Sheet, Switch } from "../../ui";
import { BodyFigureSelector } from "./BodyFigureSelector";
import { boneLabel } from "./bodyFigures";

let neckAcknowledged = false;

type Selection = { kind: "tracker"; key: TrackerKeyId; epoch: ProfileEpoch } | { kind: "part"; bone: Bone; epoch: ProfileEpoch };
type Point = { x: number; y: number };

function trackerName(tracker: TrackerSummary): string {
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "Driver": return identity.hardwareId.hardwareId;
    case "Udp":
    case "HidRadio":
    case "HidRadioV3":
      return `Tracker #${tracker.key.slot + 1}`;
  }
}

function dongleGroupId(tracker: TrackerSummary): string | null {
  return tracker.dongleId?.trim() || null;
}

function statusDotClass(tracker: TrackerSummary): string {
  switch (tracker.status.kind) {
    case "Active": return "bg-success";
    case "Busy":
    case "Occluded": return "bg-warning";
    case "Error": return "bg-destructive";
    case "Disconnected": return "bg-muted-foreground";
  }
}

interface AssignmentRowProps {
  tracker: TrackerSummary;
  t: EngineStore["t"];
  selected: boolean;
  disabled: boolean;
  drag: boolean;
  onSelect: () => void;
  onDragStart: () => void;
  onDragEnd: (point: Point | null) => void;
}

function AssignmentRow(props: AssignmentRowProps) {
  const x = createAnimatedValue(0);
  const name = () => trackerName(props.tracker);
  return (
    <View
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
        class={`h-auto w-full justify-start rounded-xl border px-3 py-2.5 ${
          props.selected ? "border-ring bg-primary/20" : "border-border bg-card/85"
        }`}
        variant={props.selected ? "primary" : "secondary"}
        disabled={props.disabled}
        accessibilityLabel={name()}
        selected={props.selected}
      >
        <View class="size-8 shrink-0 items-center justify-center rounded-lg bg-primary/15">
          <Icon name="tracker" size={16} tone="primary" />
        </View>
        <View class="flex-1 min-w-0 gap-0.5">
          <View class="flex-row items-center gap-1.5">
            <Text class="truncate text-sm font-semibold text-foreground">{name()}</Text>
            <If when={props.tracker.assignedBone}>
              <Text class="truncate text-xs text-muted-foreground">· {boneLabel(props.t, props.tracker.assignedBone)}</Text>
            </If>
          </View>
          <View class="flex-row items-center gap-1.5">
            <View class={`size-2 rounded-full ${statusDotClass(props.tracker)}`} />
            <TrackerStatusBadge tracker={props.tracker} t={props.t} showTelemetry={false} />
          </View>
        </View>
      </Button>
    </View>
  );
}

/** Selects trackers by stable registry key and delegates replacement to the engine's single assignment command. */
export function BodyAssignmentPage(props: { store: EngineStore; router: AppRouter; onConnect?: () => void; onAssigned?: () => void }) {
  const t: Translate = (key, args) => props.store.t(key, args);
  const wide = () => props.router.breakpoints().dragDropAssignment;
  const selection = signal<Selection | null>(null);
  const sheetOpen = signal(false);
  const mirror = signal(true);
  const showAll = signal(false);
  const collapsedGroups = signal<Record<string, boolean>>({});
  const busy = signal(false);
  const dragging = signal<TrackerKeyId | null>(null);
  const dragPoint = signal<Point | null>(null);
  const dragName = computed(() => {
    const key = dragging();
    const tracker = key ? props.store.tracker(key) : undefined;
    return tracker ? trackerName(tracker) : undefined;
  });
  const error = signal<string | null>(null);
  let dragEpoch: ProfileEpoch | null = null;
  let mounted = true;
  cleanup(() => { mounted = false; });

  const sections = computed(() => {
    const assigned: TrackerKeyId[] = [];
    const unassigned: TrackerKeyId[] = [];
    const occupants = new Map<Bone, TrackerSummary>();
    const dongleGroups = new Map<string, TrackerKeyId[]>();
    const directUnassigned: TrackerKeyId[] = [];
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (!tracker) continue;
      if (tracker.assignedBone) {
        assigned.push(key);
        occupants.set(tracker.assignedBone, tracker);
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
      dongleGroups: [...dongleGroups.entries()].map(([id, keys]) => ({ id, keys })),
      directUnassigned,
    };
  });
  const toggleGroup = (id: string) => {
    const current = collapsedGroups();
    collapsedGroups.set({ ...current, [id]: !current[id] });
  };
  const total = computed(() => sections().assigned.length + sections().unassigned.length);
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
  const occupant = computed(() => {
    const part = pendingPart();
    return part ? sections().occupants.get(part) : undefined;
  });

  const dropTargets = new Map<ViewRef, Bone>();
  const registerDropTarget = (bone: Bone, ref: ViewRef) => {
    dropTargets.set(ref, bone);
    return () => { dropTargets.delete(ref); };
  };
  let figureViewport!: ViewRef;

  const clear = () => {
    selection.set(null);
    sheetOpen.set(false);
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

  const assign = async (key: TrackerKeyId, bone: Bone | null, epoch: ProfileEpoch) => {
    const tracker = props.store.tracker(key);
    if (!tracker || epoch !== props.store.profileEpoch()) throw new Error(t("onboarding-assign_trackers-stale"));
    if ((tracker.assignedBone ?? null) === bone) {
      clear();
      return;
    }
    if (bone === "Neck" && !neckAcknowledged) {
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
    const previous = bone ? sections().occupants.get(bone) : undefined;
    if (previous && trackerKeyId(previous.key) !== key) {
      const replace = await AlertDialog.show({
        title: t("onboarding-assign_trackers-replace_title", { part: boneLabel(t, bone) }),
        description: t("onboarding-assign_trackers-replace_desc", { tracker: trackerName(previous) }),
        actions: [
          { id: "cancel", label: t("onboarding-assign_trackers-tap_modal-cancel"), role: "cancel" },
          { id: "replace", label: t("onboarding-assign_trackers-replace_confirm"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (!mounted || replace.action !== "replace") return;
      const latest = bone ? sections().occupants.get(bone) : undefined;
      if (latest && trackerKeyId(latest.key) !== trackerKeyId(previous.key) && trackerKeyId(latest.key) !== key) {
        throw new Error(t("onboarding-assign_trackers-changed"));
      }
    }
    if (!mounted) return;
    await props.store.assignTracker(tracker.key, bone, epoch);
    if (bone !== null) props.onAssigned?.();
    if (mounted) clear();
  };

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
      if (!wide()) sheetOpen.set(true);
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
    }
  };

  const dropTracker = (key: TrackerKeyId, point: Point | null) => {
    const epoch = dragEpoch;
    dragEpoch = null;
    batch(() => {
      dragging.set(null);
      dragPoint.set(null);
    });
    if (!point || epoch === null || !wide() || busy()) return;
    void run(async () => {
      const contains = (rect: Awaited<ReturnType<ViewRef["measure"]>>) => rect &&
        point.x >= rect.pagePosition.x && point.y >= rect.pagePosition.y &&
        point.x < rect.pagePosition.x + rect.bounds.size.width && point.y < rect.pagePosition.y + rect.bounds.size.height;
      if (!figureViewport || !contains(await figureViewport.measure()) || !mounted) return;
      const measured = await Promise.all([...dropTargets].map(async ([ref, bone]) => ({ ref, bone, rect: await ref.measure() })));
      const part = measured.find((target) => dropTargets.has(target.ref) && contains(target.rect));
      if (part && mounted && wide()) await assign(key, part.bone, epoch);
    });
  };
  const resetAssignments = () => {
    const epoch = props.store.profileEpoch();
    if (epoch === null) return;
    void run(async () => {
      const answer = await AlertDialog.show({
        title: t("onboarding-assign_trackers-reset_assignments"),
        description: t("onboarding-assign_trackers-reset_desc"),
        actions: [
          { id: "cancel", label: t("onboarding-assign_trackers-tap_modal-cancel"), role: "cancel" },
          { id: "reset", label: t("onboarding-assign_trackers-reset_assignments"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (answer.action !== "reset") return;
      for (const key of sections().assigned) {
        if (!mounted) return;
        const tracker = props.store.tracker(key);
        if (tracker?.assignedBone) await props.store.assignTracker(tracker.key, null, epoch);
      }
      if (mounted) clear();
    });
  };

  const renderTrackerRow = (key: TrackerKeyId) => (
    <If when={props.store.tracker(key)}>
      {(tracker) => (
        <AssignmentRow
          tracker={tracker()}
          t={t}
          selected={dragging() === key || (pending()?.kind === "tracker" && pendingTracker() === tracker())}
          disabled={busy() || props.store.profileEpoch() === null}
          drag={wide()}
          onSelect={() => selectTracker(key)}
          onDragStart={() => {
            dragEpoch = props.store.profileEpoch();
            dragging.set(key);
          }}
          onDragEnd={(point) => dropTracker(key, point)}
        />
      )}
    </If>
  );

  const renderList = () => (
    <View class="gap-4 p-4">
      <If when={pendingPart()}>
        {(bone) => (
          <View class="gap-1">
            <Text role="header" class="font-semibold text-foreground">
              {t("onboarding-assign_trackers-mobile-choose_tracker", { part: boneLabel(t, bone()) })}
            </Text>
            <If when={occupant()}>
              {(tracker) => <Button variant="ghost" label={t("onboarding-assign_trackers-mobile-unassign", { part: boneLabel(t, bone()) })} disabled={busy()} onPress={() => {
                const epoch = pending()?.epoch;
                if (epoch != null) void run(() => assign(trackerKeyId(tracker().key), null, epoch));
              }} />}
            </If>
          </View>
        )}
      </If>
      <If when={total() > 0} else={
        <View class="gap-3">
          <Text role="header" class="font-semibold text-foreground">{t("onboarding-assign_trackers-no_trackers-title")}</Text>
          <Text class="text-muted-foreground">{t("onboarding-assign_trackers-no_trackers-description")}</Text>
          <Button variant="primary" label={t("onboarding-assign_trackers-no_trackers-connect")} onPress={() => {
            if (props.onConnect) props.onConnect();
            else props.router.navigate("/onboarding/add-trackers");
          }} />
        </View>
      }>
        <If when={sections().unassigned.length > 0}>
          <View class="gap-3">
            <Text role="header" class="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              {t("toolbar-unassigned_trackers", { count: sections().unassigned.length })}
            </Text>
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
                      <View class="flex-row items-center gap-2 min-w-0">
                        <View class="size-6 shrink-0 items-center justify-center rounded-full bg-primary/20">
                          <Icon name="usb" size={14} tone="primary" />
                        </View>
                        <Text class="truncate text-xs font-semibold text-foreground">
                          {t("home-connection_group-dongle", { id: group().id })}
                        </Text>
                      </View>
                      <Icon name={collapsed() ? "chevron-right" : "chevron-down"} size={14} tone="muted-foreground" />
                    </Button>
                    <If when={!collapsed()}>
                      <View class="ml-3 gap-2 border-l border-dashed border-border pl-3">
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
        <If when={sections().assigned.length > 0}>
          <View class="gap-2">
            <Text role="header" class="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              {t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })}
            </Text>
            <Each of={sections().assigned}>{(key) => renderTrackerRow(key())}</Each>
          </View>
        </If>
      </If>
    </View>
  );

  return (
    <View
      class="flex-1 min-h-0"
      onMouseMove={wide() ? (event) => { if (dragging()) dragPoint.set(event.position); } : undefined}
      onMouseLeave={wide() ? () => dragPoint.set(null) : undefined}
    >
      <View class="shrink-0 gap-2 border-b border-border p-4">
        <View class="flex-row flex-wrap items-center justify-between gap-3">
          <View class="min-w-0 flex-1 gap-1">
            <Text role="header" class="text-xl font-semibold text-foreground">{t("onboarding-assign_trackers-title")}</Text>
            <Text class="text-sm text-muted-foreground">{t("onboarding-assign_trackers-description")}</Text>
          </View>
          <View class="flex-row items-center gap-2 rounded-lg border border-border bg-card px-3 py-1.5">
            <Switch
              checked={showAll()}
              onChange={(event) => showAll.set(event.checked)}
              label={t("onboarding-assign_trackers-show_all-short")}
            />
          </View>
        </View>
        <If when={total() > 0}>
          <Progress value={sections().assigned.length / total() * 100}>
            <Text class="text-muted-foreground">
              {t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })}
            </Text>
          </Progress>
        </If>
        <If when={pendingTracker()}>
          {(tracker) => <Text class="text-foreground">{t("onboarding-assign_trackers-mobile-choose_spot", { tracker: trackerName(tracker()) })}</Text>}
        </If>
        <If when={error()}>{(message) => <Text class="text-destructive" accessibilityLiveRegion="assertive">{message()}</Text>}</If>
      </View>
      <View class={wide() ? "flex-1 min-h-0 flex-row" : "flex-1 min-h-0"}>
        <If when={wide()}>
          <Scroll class="w-80 shrink-0 border-r border-border">{renderList()}</Scroll>
        </If>
        <View class="flex-1 min-h-0 min-w-0" ref={figureViewport}>
          <Scroll class="flex-1">
            <View class="p-4">
              <BodyFigureSelector
                t={t}
                tName={(bone) => {
                  const tracker = sections().occupants.get(bone);
                  return tracker ? trackerName(tracker) : undefined;
                }}
                selected={pendingPart() ?? pendingTracker()?.assignedBone}
                wide={wide()}
                mirror={mirror()}
                showAll={showAll()}
                canResetAssignments={sections().assigned.length > 0}
                onResetAssignments={resetAssignments}
                onMirrorChange={(event) => mirror.set(event.mirror)}
                disabled={busy() || props.store.profileEpoch() === null}
                onSelect={(event) => selectPart(event.bone)}
                registerDropTarget={registerDropTarget}
              />
            </View>
          </Scroll>
        </View>
        <If when={!wide()}>
          <View class="shrink-0 flex-row gap-2 border-t border-border p-3">
            <Button variant="secondary" icon="tracker" label={t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })} onPress={() => sheetOpen.set(true)} disabled={busy()} />
            <If when={pending()}><Button variant="ghost" label={t("onboarding-assign_trackers-tap_modal-cancel")} onPress={clear} disabled={busy()} /></If>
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
            <Scroll class="flex-1">{renderList()}</Scroll>
            <If when={error()}>{(message) => <Text class="text-destructive" accessibilityLiveRegion="assertive">{message()}</Text>}</If>
            <Button variant="ghost" label={t("onboarding-connect_tracker-close")} onPress={clear} disabled={busy()} />
          </Sheet>
        </If>
      </View>
      <If when={wide() && dragName() ? dragPoint() : null}>
        {(point) => (
          <View class="absolute z-50 max-w-xs pointer-events-none" accessible={false} style={{ left: point().x + 12, top: point().y + 12 }}>
            <Badge label={dragName() ?? ""} />
          </View>
        )}
      </If>
    </View>
  );
}
