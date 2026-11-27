import { batch, cleanup, computed, createAnimatedValue, Scroll, signal, Text, View, type ViewRef } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { trackerKeyId, type AppRouter, type Bone, type EngineStore, type ProfileEpoch, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import { AlertDialog, Badge, Button, Progress, Sheet } from "../../ui";
import { BodyFigureSelector } from "./BodyFigureSelector";
import { boneLabel } from "./bodyFigures";

let neckAcknowledged = false;

type Selection = { kind: "tracker"; key: TrackerKeyId; epoch: ProfileEpoch } | { kind: "part"; bone: Bone; epoch: ProfileEpoch };
type Point = { x: number; y: number };

function trackerName(tracker: TrackerSummary, t: EngineStore["t"]): string {
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "Driver": return identity.hardwareId.hardwareId;
    case "Udp": return t("onboarding-connect_tracker-tracker_mac_name", { suffix: `${identity.hardwareId.deviceMacOrHost.slice(-5)}:${identity.hardwareId.sensorIndex}` });
    case "HidRadio": return t("onboarding-connect_tracker-tracker_mac_name", {
      suffix: identity.hardwareId.wirelessAddr.slice(-3).map((byte) => byte.toString(16).padStart(2, "0")).join(":"),
    });
    case "HidRadioV3": return t("onboarding-connect_tracker-tracker_mac_name", {
      suffix: identity.hardwareId.hardwareId.slice(-3).map((byte) => byte.toString(16).padStart(2, "0")).join(":"),
    });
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
        icon="tracker"
        size="lg"
        class="justify-start"
        variant={props.selected ? "primary" : "secondary"}
        disabled={props.disabled}
        accessibilityLabel={trackerName(props.tracker, props.t)}
        selected={props.selected}
      >
        <View class="flex-1 min-w-0 gap-1">
          <Text class="font-semibold">{trackerName(props.tracker, props.t)}</Text>
          <Text>{boneLabel(props.t, props.tracker.assignedBone)}</Text>
          <TrackerStatusBadge tracker={props.tracker} t={props.t} showTelemetry={false} />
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
  const mirror = signal(false);
  const busy = signal(false);
  const dragging = signal<TrackerKeyId | null>(null);
  const dragPoint = signal<Point | null>(null);
  const dragName = computed(() => {
    const key = dragging();
    const tracker = key ? props.store.tracker(key) : undefined;
    return tracker ? trackerName(tracker, t) : undefined;
  });
  const error = signal<string | null>(null);
  let dragEpoch: ProfileEpoch | null = null;
  let mounted = true;
  cleanup(() => { mounted = false; });

  const sections = computed(() => {
    const assigned: TrackerKeyId[] = [];
    const unassigned: TrackerKeyId[] = [];
    const occupants = new Map<Bone, TrackerSummary>();
    for (const key of props.store.trackerKeys()) {
      const tracker = props.store.tracker(key);
      if (!tracker) continue;
      if (tracker.assignedBone) {
        assigned.push(key);
        occupants.set(tracker.assignedBone, tracker);
      } else if (tracker.status.kind !== "Disconnected") {
        unassigned.push(key);
      }
    }
    return { assigned, unassigned, occupants };
  });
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
        description: t("onboarding-assign_trackers-replace_desc", { tracker: trackerName(previous, t) }),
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
        <Each of={[
          { id: "unassigned", title: t("body_part-NONE"), keys: sections().unassigned },
          { id: "assigned", title: t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() }), keys: sections().assigned },
        ]} key={(group) => group.id}>
          {(group) => (
            <If when={group().keys.length > 0}>
              <View class="gap-2">
                <Text role="header" class="font-semibold text-foreground">{group().title}</Text>
                <Each of={group().keys}>
                  {(key) => (
                    <If when={props.store.tracker(key())}>
                      {(tracker) => (
                        <AssignmentRow
                          tracker={tracker()}
                          t={t}
                          selected={dragging() === key() || (pending()?.kind === "tracker" && pendingTracker() === tracker())}
                          disabled={busy() || props.store.profileEpoch() === null}
                          drag={wide()}
                          onSelect={() => selectTracker(key())}
                          onDragStart={() => {
                            dragEpoch = props.store.profileEpoch();
                            dragging.set(key());
                          }}
                          onDragEnd={(point) => dropTracker(key(), point)}
                        />
                      )}
                    </If>
                  )}
                </Each>
              </View>
            </If>
          )}
        </Each>
        <If when={sections().assigned.length > 0}>
          <Button variant="ghost" label={t("onboarding-assign_trackers-reset_assignments")} disabled={busy()} onPress={resetAssignments} />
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
      <View class="shrink-0 gap-2 p-4">
        <Text role="header" class="text-xl font-semibold text-foreground">{t("onboarding-assign_trackers-title")}</Text>
        <Text class="text-muted-foreground">{t("onboarding-assign_trackers-description")}</Text>
        <If when={total() > 0}>
          <Progress value={sections().assigned.length / total() * 100}>
            <Text class="text-muted-foreground">
              {t("onboarding-assign_trackers-assigned", { assigned: sections().assigned.length, trackers: total() })}
            </Text>
          </Progress>
        </If>
        <If when={pendingTracker()}>
          {(tracker) => <Text class="text-foreground">{t("onboarding-assign_trackers-mobile-choose_spot", { tracker: trackerName(tracker(), t) })}</Text>}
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
                  return tracker ? trackerName(tracker, t) : undefined;
                }}
                selected={pendingPart() ?? pendingTracker()?.assignedBone}
                wide={wide()}
                mirror={mirror()}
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
