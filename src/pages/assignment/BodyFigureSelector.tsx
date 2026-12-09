import { Canvas, cleanup, computed, createAnimatedValue, Image, Scroll, signal, Text, token, View, type ViewRef } from "nsh";
import type { Bone, TrackerKeyId, Translate } from "../../store";
import { Button, Icon, Tabs, Tooltip, type IconName } from "../../ui";
import { trackerGlowStyle } from "../../lib/trackerVelocity";
import { boneLabel, boneSide, figures, type FigureTab, type Side } from "./bodyFigures";

export interface SlotOccupant {
  readonly key: TrackerKeyId;
  readonly label: string;
  readonly icon: IconName;
  readonly roleLabel?: string;
  readonly roleTone?: "neutral" | "primary" | "warning";
}

export interface BodyFigureSelectorProps {
  t: Translate;
  tName?: (bone: Bone) => string | undefined;
  slotTrackerKey?: (bone: Bone) => TrackerKeyId | undefined;
  slotOccupants?: (bone: Bone) => readonly SlotOccupant[] | undefined;
  velocityFor?: (key: TrackerKeyId) => number;
  offeredParts?: ReadonlySet<Bone>;
  partWarnings?: Readonly<Partial<Record<Bone, string>>>;
  requiredRoles?: ReadonlySet<Bone>;
  isTargeting?: boolean;
  draggingKey?: TrackerKeyId | null;
  selected?: Bone | null;
  disabled?: boolean;
  wide?: boolean;
  mirror: boolean;
  showAll?: boolean;
  canResetAssignments?: boolean;
  canUndo?: boolean;
  onResetAssignments?: () => void;
  onUndo?: () => void;
  onMirrorChange: (event: { mirror: boolean }) => void;
  onSelect: (event: { bone: Bone }) => void;
  onDragAssignedStart?: (key: TrackerKeyId) => void;
  onDragAssignedEnd?: (key: TrackerKeyId, point: { x: number; y: number } | null) => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}

const partTabs: readonly FigureTab[] = ["body", "fingers", "toes"];

const CORE_BODY_PARTS = new Set<Bone>([
  "Head", "UpperChest", "Hip", "UpperWaist",
  "LeftHand", "RightHand",
  "LeftUpperLeg", "RightUpperLeg",
  "LeftLowerLeg", "RightLowerLeg",
  "LeftFoot", "RightFoot",
]);

interface ViewportSize {
  readonly width: number;
  readonly height: number;
}

interface BodySlotLayout {
  readonly bone: Bone;
  readonly col: "left" | "right";
  readonly rawDotX: number;
  readonly rawDotY: number;
}

const COMPACT_BODY_W = 160;
const COMPACT_BODY_H = 385;

function bodySlots(
  mirror: boolean,
  showAll: boolean,
  offeredParts: ReadonlySet<Bone> | undefined,
  isAssigned: (bone: Bone) => boolean,
): readonly BodySlotLayout[] {
  const leftSide: Side = mirror ? "Left" : "Right";
  const rightSide: Side = mirror ? "Right" : "Left";
  const sideDotX = (side: Side, near: number) => {
    const base = side === "Left" ? 164 - near : near;
    return mirror ? 163 - base : base;
  };
  const centerX = mirror ? 163 - 82 : 82;
  const all: BodySlotLayout[] = [
    // Left column (top to bottom)
    { bone: "Head", col: "left", rawDotX: centerX, rawDotY: 35 },
    { bone: "Neck", col: "left", rawDotX: centerX, rawDotY: 80 },
    { bone: `${leftSide}Shoulder`, col: "left", rawDotX: sideDotX(leftSide, 44), rawDotY: 90 },
    { bone: `${leftSide}UpperArm`, col: "left", rawDotX: sideDotX(leftSide, 30), rawDotY: 140 },
    { bone: `${leftSide}LowerArm`, col: "left", rawDotX: sideDotX(leftSide, 20), rawDotY: 185 },
    { bone: `${leftSide}Hand`, col: "left", rawDotX: sideDotX(leftSide, 15), rawDotY: 207 },
    { bone: "Hip", col: "left", rawDotX: centerX, rawDotY: 181 },
    { bone: `${leftSide}UpperLeg`, col: "left", rawDotX: sideDotX(leftSide, 63), rawDotY: 267 },
    { bone: `${leftSide}LowerLeg`, col: "left", rawDotX: sideDotX(leftSide, 52), rawDotY: 355 },
    { bone: `${leftSide}Foot`, col: "left", rawDotX: sideDotX(leftSide, 62), rawDotY: 372 },
    // Right column (top to bottom)
    { bone: "UpperChest", col: "right", rawDotX: centerX, rawDotY: 105 },
    { bone: "LowerChest", col: "right", rawDotX: centerX, rawDotY: 120 },
    { bone: `${rightSide}Shoulder`, col: "right", rawDotX: sideDotX(rightSide, 44), rawDotY: 90 },
    { bone: `${rightSide}UpperArm`, col: "right", rawDotX: sideDotX(rightSide, 30), rawDotY: 140 },
    { bone: `${rightSide}LowerArm`, col: "right", rawDotX: sideDotX(rightSide, 20), rawDotY: 185 },
    { bone: `${rightSide}Hand`, col: "right", rawDotX: sideDotX(rightSide, 15), rawDotY: 207 },
    { bone: "UpperWaist", col: "right", rawDotX: centerX, rawDotY: 155 },
    { bone: "LowerWaist", col: "right", rawDotX: centerX, rawDotY: 169 },
    { bone: `${rightSide}UpperLeg`, col: "right", rawDotX: sideDotX(rightSide, 63), rawDotY: 267 },
    { bone: `${rightSide}LowerLeg`, col: "right", rawDotX: sideDotX(rightSide, 52), rawDotY: 355 },
    { bone: `${rightSide}Foot`, col: "right", rawDotX: sideDotX(rightSide, 62), rawDotY: 372 },
  ];
  if (showAll) return all;
  const visible = offeredParts ?? CORE_BODY_PARTS;
  return all.filter((slot) => visible.has(slot.bone) || isAssigned(slot.bone));
}

function slotColorToken(
  bone: Bone,
  assigned: boolean,
  selected: boolean,
  required: boolean,
): "ring" | "warning" | "assign-left" | "assign-right" | "success" | "border" {
  if (selected) return "ring";
  if (required) return "warning";
  const side = boneSide(bone);
  if (side === "Left") return "assign-left";
  if (side === "Right") return "assign-right";
  return assigned ? "success" : "border";
}

function SlotCard(props: {
  bone: Bone;
  t: Translate;
  trackerName?: string;
  trackerKey?: TrackerKeyId;
  occupants?: readonly SlotOccupant[];
  draggingKey?: TrackerKeyId | null;
  velocityFor?: (key: TrackerKeyId) => number;
  warning?: string;
  required?: boolean;
  isTargeting?: boolean;
  selected: boolean;
  disabled?: boolean;
  wide?: boolean;
  align?: "left" | "right";
  onSelect: () => void;
  onDragAssignedStart?: (key: TrackerKeyId) => void;
  onDragAssignedEnd?: (key: TrackerKeyId, point: { x: number; y: number } | null) => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}) {
  let unregister: (() => void) | undefined;
  cleanup(() => unregister?.());
  const x = createAnimatedValue(0);
  const resolvedOccupants = computed<readonly SlotOccupant[]>(() => {
    if (props.occupants && props.occupants.length > 0) return props.occupants;
    if (!props.trackerName) return [];
    return [{
      key: props.trackerKey ?? (`slot:${props.bone}` as TrackerKeyId),
      label: props.trackerName,
      icon: "tracker",
    }];
  });
  const hasOccupants = () => resolvedOccupants().length > 0;
  const primaryDragKey = () => props.trackerKey ?? resolvedOccupants()[resolvedOccupants().length - 1]?.key;
  const canDrag = () => Boolean(
    props.wide && !props.disabled && primaryDragKey() && props.onDragAssignedStart && props.onDragAssignedEnd,
  );
  const isBeingDragged = () => Boolean(
    props.draggingKey
    && (props.draggingKey === props.trackerKey || resolvedOccupants().some((occ) => occ.key === props.draggingKey)),
  );
  const summaryLabel = () => {
    const occs = resolvedOccupants();
    if (occs.length === 0) return boneLabel(props.t, props.bone);
    const summary = occs
      .map((occ) => (occ.roleLabel ? `${occ.roleLabel}: ${occ.label}` : occ.label))
      .join(", ");
    return `${boneLabel(props.t, props.bone)}: ${summary}`;
  };

  const surfaceClass = () => {
    if (props.selected) return "border-ring bg-primary/20";
    if (props.required) return "border-warning/80 bg-warning/10";
    if (props.isTargeting && !hasOccupants()) return "border-primary/40 bg-secondary/45";
    if (hasOccupants()) return "border-border/50 bg-card/85 hover:bg-secondary/60";
    return "border-transparent bg-card/50 hover:bg-secondary/60";
  };

  return (
    <View
      class={`min-w-0 w-full ${isBeingDragged() ? "opacity-40" : ""}`}
      ref={(ref) => {
        unregister?.();
        unregister = ref ? props.registerDropTarget?.(props.bone, ref) : undefined;
      }}
      pan={canDrag() ? { x } : undefined}
      onPanStart={canDrag() ? () => {
        const key = primaryDragKey();
        if (key) props.onDragAssignedStart?.(key);
      } : undefined}
      onPanEnd={canDrag() ? (event) => {
        x.set(0);
        const key = primaryDragKey();
        if (key) {
          props.onDragAssignedEnd?.(
            key,
            event.cancelled ? null : { x: event.origin.x + event.translation.x, y: event.origin.y + event.translation.y },
          );
        }
      } : undefined}
    >
      <Button
        testID={`body-slot-${props.bone}`}
        onPress={props.onSelect}
        selected={props.selected}
        disabled={props.disabled}
        variant="ghost"
        size="sm"
        tooltip={props.warning ? <Tooltip label={props.warning} /> : undefined}
        accessibilityLabel={summaryLabel()}
        class={`h-auto min-h-12 w-full flex-col items-stretch gap-1 overflow-hidden rounded-lg border px-2.5 py-1.5 ${surfaceClass()}`}
      >
        <View class={`min-w-0 flex-row items-center gap-1 ${props.align === "right" ? "justify-end" : "justify-start"}`}>
          <If when={props.warning}>
            <Icon name="alert-triangle" size={13} tone="warning" class="shrink-0" />
          </If>
          <Text class={`min-w-0 shrink truncate text-(length:--type-xs) font-semibold leading-tight text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
            {boneLabel(props.t, props.bone)}
          </Text>
        </View>
        <If when={hasOccupants()} else={(
          <Text class={`truncate text-(length:--type-xs) leading-tight text-muted-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
            {props.t("body_part-NONE")}
          </Text>
        )}>
          <View class={`w-full flex-col gap-1 ${props.align === "right" ? "items-end" : "items-start"}`}>
            <Each of={resolvedOccupants()} key={(occ) => occ.key}>
              {(occ) => {
                const occGlow = () => (props.velocityFor ? trackerGlowStyle(props.velocityFor(occ().key)) : undefined);
                const roleTextClass = () => {
                  if (occ().roleTone === "warning") return "text-warning";
                  if (occ().roleTone === "primary") return "text-primary";
                  return "text-muted-foreground";
                };
                return (
                  <View
                    testID={`slot-occupant-${props.bone}-${occ().icon}`}
                    class={`min-w-0 w-full overflow-hidden rounded-md border border-border/50 bg-background/90 px-2 py-0.5 ${
                      occ().roleLabel
                        ? "flex-col gap-0.5"
                        : `flex-row items-center gap-1.5 ${props.align === "right" ? "justify-end" : "justify-start"}`
                    }`}
                    style={occGlow()}
                  >
                    <If when={occ().roleLabel} else={(
                      <>
                        <Icon
                          name={occ().icon}
                          size={11}
                          tone={occ().roleTone === "warning" ? "warning" : "primary"}
                          class="shrink-0"
                        />
                        <Text class={`min-w-0 flex-1 truncate text-(length:--type-xs) font-medium leading-tight text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
                          {occ().label}
                        </Text>
                      </>
                    )}>
                      {(role) => (
                        <>
                          <View class={`min-w-0 flex-row items-center gap-1 ${props.align === "right" ? "justify-end" : "justify-start"}`}>
                            <Icon
                              name={occ().icon}
                              size={11}
                              tone={occ().roleTone === "warning" ? "warning" : "primary"}
                              class="shrink-0"
                            />
                            <Text class={`min-w-0 shrink truncate text-(length:--type-xs) font-semibold leading-tight ${roleTextClass()}`}>
                              {role()}
                            </Text>
                          </View>
                          <Text class={`w-full truncate text-(length:--type-xs) font-medium leading-tight text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
                            {occ().label}
                          </Text>
                        </>
                      )}
                    </If>
                  </View>
                );
              }}
            </Each>
          </View>
        </If>
      </Button>
    </View>
  );
}

function BodyDiagram(props: BodyFigureSelectorProps & { viewport: ViewportSize }) {
  const slotAssigned = (bone: Bone) =>
    (props.slotOccupants?.(bone)?.length ?? 0) > 0 || props.tName?.(bone) !== undefined;
  const slots = computed(() =>
    bodySlots(props.mirror, props.showAll === true, props.offeredParts, slotAssigned),
  );
  const leftSlots = computed(() => slots().filter((s) => s.col === "left"));
  const rightSlots = computed(() => slots().filter((s) => s.col === "right"));

  const compactScaleX = COMPACT_BODY_W / figures.body.width;
  const compactScaleY = COMPACT_BODY_H / figures.body.height;

  const estimateSlotHeight = (bone: Bone): number => {
    const occs = props.slotOccupants?.(bone);
    const occCount = occs?.length ?? (props.tName?.(bone) !== undefined ? 1 : 0);
    if (occCount <= 0) return 50;
    const roleLines = occs ? occs.filter((o) => Boolean(o.roleLabel)).length : 0;
    return 56 + (occCount - 1) * 28 + roleLines * 16;
  };

  const estimateColumnHeight = (items: readonly BodySlotLayout[]): number => {
    if (items.length === 0) return 50;
    const cardsH = items.reduce((sum, s) => sum + estimateSlotHeight(s.bone), 0);
    return cardsH + Math.max(0, items.length - 1) * 6;
  };

  const metrics = computed(() => {
    const availW = props.viewport.width > 0 ? props.viewport.width : 680;
    const availH = props.viewport.height > 0 ? props.viewport.height : 560;
    const stageW = Math.round(Math.max(460, Math.min(availW, 860)));
    const colW = Math.round(Math.max(148, Math.min(208, stageW * 0.26)));
    const leftH = estimateColumnHeight(leftSlots());
    const rightH = estimateColumnHeight(rightSlots());
    const minColH = Math.max(leftH, rightH, 52) + 24;
    const stageH = Math.round(Math.max(minColH, Math.min(Math.max(availH, 360), 820)));
    const maxBodyW = Math.max(120, stageW - colW * 2 - 80);
    const maxBodyH = Math.max(240, stageH - 32);
    const scale = Math.min(maxBodyW / figures.body.width, maxBodyH / figures.body.height);
    const bodyW = Math.round(figures.body.width * scale);
    const bodyH = Math.round(figures.body.height * scale);
    const imgX = Math.round((stageW - bodyW) / 2);
    const imgY = Math.round((stageH - bodyH) / 2);
    return {
      stageW,
      stageH,
      colW,
      bodyW,
      bodyH,
      imgX,
      imgY,
      scaleX: bodyW / figures.body.width,
      scaleY: bodyH / figures.body.height,
    };
  });

  return (
    <If when={props.wide} else={(
      <View class="gap-3">
        <View class="self-center" style={{ width: COMPACT_BODY_W, height: COMPACT_BODY_H }}>
          <Image
            src={figures.body.src}
            accessible={false}
            class="absolute inset-0 h-full w-full pointer-events-none object-fill"
            style={{ transform: [{ scaleX: props.mirror ? -1 : 1 }] }}
          />
          <Each of={slots()} key={(slot) => slot.bone}>
            {(slot) => (
              <View
                role="button"
                focusable
                hitSlop={10}
                class="absolute items-center justify-center"
                style={{ width: 20, height: 20, left: slot().rawDotX * compactScaleX - 10, top: slot().rawDotY * compactScaleY - 10 }}
                accessibilityLabel={boneLabel(props.t, slot().bone)}
                onPress={() => { if (!props.disabled) props.onSelect({ bone: slot().bone }); }}
              >
                <View class="size-3 rounded-full border-2 border-foreground" style={{
                  backgroundColor: token(slotColorToken(
                    slot().bone,
                    slotAssigned(slot().bone),
                    props.selected === slot().bone,
                    props.requiredRoles?.has(slot().bone) === true,
                  )),
                }} />
              </View>
            )}
          </Each>
        </View>
        <View class="grid grid-cols-2 gap-2">
          <Each of={slots()} key={(slot) => slot.bone}>
            {(slot) => (
              <SlotCard
                bone={slot().bone}
                t={props.t}
                trackerName={props.tName?.(slot().bone)}
                trackerKey={props.slotTrackerKey?.(slot().bone)}
                occupants={props.slotOccupants?.(slot().bone)}
                velocityFor={props.velocityFor}
                warning={props.partWarnings?.[slot().bone]}
                required={props.requiredRoles?.has(slot().bone)}
                isTargeting={props.isTargeting}
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                wide={false}
                onSelect={() => props.onSelect({ bone: slot().bone })}
                registerDropTarget={props.registerDropTarget}
              />
            )}
          </Each>
        </View>
      </View>
    )}>
      <View testID="body-figure-stage" class="self-center" style={{ width: metrics().stageW, height: metrics().stageH }}>
        <Canvas
          class="pointer-events-none absolute inset-0 h-full w-full"
          draw={(cx) => {
            const list = slots();
            const m = metrics();
            const leftList = list.filter((s) => s.col === "left");
            const rightList = list.filter((s) => s.col === "right");
            const drawColumnLines = (items: readonly BodySlotLayout[], side: "left" | "right") => {
              if (items.length === 0) return;
              const heights = items.map((s) => estimateSlotHeight(s.bone));
              const cardsTotal = heights.reduce((acc, h) => acc + h, 0);
              const innerH = Math.max(cardsTotal, m.stageH - 24);
              const gapBetween = items.length > 1 ? (innerH - cardsTotal) / (items.length - 1) : 0;
              let cursorY = items.length === 1 ? (m.stageH - (heights[0] ?? 50)) / 2 : 12;
              items.forEach((slot, idx) => {
                const cardH = heights[idx] ?? 50;
                const cardY = cursorY + cardH / 2;
                cursorY += cardH + gapBetween;
                const cardX = side === "left" ? m.colW : m.stageW - m.colW;
                const dotX = m.imgX + slot.rawDotX * m.scaleX;
                const dotY = m.imgY + slot.rawDotY * m.scaleY;
                const gap = side === "left" ? dotX - cardX : cardX - dotX;
                const offset = Math.min(28, Math.max(14, gap * 0.35));
                const kneeX = side === "left" ? cardX + offset : cardX - offset;
                const active = props.selected === slot.bone;
                const assigned = slotAssigned(slot.bone);
                const required = props.requiredRoles?.has(slot.bone) === true;
                cx.strokeStyle = token(slotColorToken(slot.bone, assigned, active, required));
                cx.lineWidth = active || required ? 2.5 : 1.5;
                cx.globalAlpha = active || required ? 1 : assigned ? 0.85 : 0.45;
                cx.beginPath();
                cx.moveTo(cardX, cardY);
                cx.lineTo(kneeX, cardY);
                cx.lineTo(dotX, dotY);
                cx.stroke();
              });
            };
            drawColumnLines(leftList, "left");
            drawColumnLines(rightList, "right");
            cx.globalAlpha = 1;
          }}
        />
        <View class="absolute" style={{ left: metrics().imgX, top: metrics().imgY, width: metrics().bodyW, height: metrics().bodyH }}>
          <Image
            src={figures.body.src}
            accessible={false}
            class="absolute inset-0 h-full w-full pointer-events-none object-fill"
            style={{ transform: [{ scaleX: props.mirror ? -1 : 1 }] }}
          />
          <Each of={slots()} key={(slot) => slot.bone}>
            {(slot) => (
              <Button
                variant="ghost"
                size="sm"
                class="absolute h-5 w-5 min-h-0 min-w-0 items-center justify-center p-0"
                style={{ left: slot().rawDotX * metrics().scaleX - 10, top: slot().rawDotY * metrics().scaleY - 10 }}
                accessibilityLabel={boneLabel(props.t, slot().bone)}
                onPress={() => props.onSelect({ bone: slot().bone })}
              >
                <View
                  class="size-3 rounded-full border-2 border-foreground"
                  style={{
                    backgroundColor: token(slotColorToken(
                      slot().bone,
                      slotAssigned(slot().bone),
                      props.selected === slot().bone,
                      props.requiredRoles?.has(slot().bone) === true,
                    )),
                  }}
                />
              </Button>
            )}
          </Each>
        </View>
        <View class="absolute top-3 bottom-3 left-0 justify-between gap-1.5" style={{ width: metrics().colW }}>
          <Each of={leftSlots()} key={(slot) => slot.bone}>
            {(slot) => (
              <SlotCard
                bone={slot().bone}
                t={props.t}
                trackerName={props.tName?.(slot().bone)}
                trackerKey={props.slotTrackerKey?.(slot().bone)}
                occupants={props.slotOccupants?.(slot().bone)}
                draggingKey={props.draggingKey}
                velocityFor={props.velocityFor}
                warning={props.partWarnings?.[slot().bone]}
                required={props.requiredRoles?.has(slot().bone)}
                isTargeting={props.isTargeting}
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                wide
                align="right"
                onSelect={() => props.onSelect({ bone: slot().bone })}
                onDragAssignedStart={props.onDragAssignedStart}
                onDragAssignedEnd={props.onDragAssignedEnd}
                registerDropTarget={props.registerDropTarget}
              />
            )}
          </Each>
        </View>
        <View class="absolute top-3 bottom-3 right-0 justify-between gap-1.5" style={{ width: metrics().colW }}>
          <Each of={rightSlots()} key={(slot) => slot.bone}>
            {(slot) => (
              <SlotCard
                bone={slot().bone}
                t={props.t}
                trackerName={props.tName?.(slot().bone)}
                trackerKey={props.slotTrackerKey?.(slot().bone)}
                occupants={props.slotOccupants?.(slot().bone)}
                draggingKey={props.draggingKey}
                velocityFor={props.velocityFor}
                warning={props.partWarnings?.[slot().bone]}
                required={props.requiredRoles?.has(slot().bone)}
                isTargeting={props.isTargeting}
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                wide
                align="left"
                onSelect={() => props.onSelect({ bone: slot().bone })}
                onDragAssignedStart={props.onDragAssignedStart}
                onDragAssignedEnd={props.onDragAssignedEnd}
                registerDropTarget={props.registerDropTarget}
              />
            )}
          </Each>
        </View>
      </View>
    </If>
  );
}

function DigitGroupCard(props: {
  title: string;
  bones: readonly { bone: Bone; num: number; label: string }[];
  t: Translate;
  tName?: (bone: Bone) => string | undefined;
  slotTrackerKey?: (bone: Bone) => TrackerKeyId | undefined;
  velocityFor?: (key: TrackerKeyId) => number;
  partWarnings?: Readonly<Partial<Record<Bone, string>>>;
  requiredRoles?: ReadonlySet<Bone>;
  selected?: Bone | null;
  disabled?: boolean;
  align?: "left" | "right";
  onSelect: (bone: Bone) => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}) {
  return (
    <View class="gap-1.5 rounded-xl border border-border bg-card/85 p-3">
      <Text class={`text-(length:--type-xs) font-semibold text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
        {props.title}
      </Text>
      <Each of={props.bones} key={(item) => item.bone}>
        {(item) => {
          const assigned = () => props.tName?.(item().bone);
          const isSelected = () => props.selected === item().bone;
          const warning = () => props.partWarnings?.[item().bone];
          const glow = computed(() => {
            const key = props.slotTrackerKey?.(item().bone);
            return key && props.velocityFor ? trackerGlowStyle(props.velocityFor(key)) : undefined;
          });
          let unregister: (() => void) | undefined;
          cleanup(() => unregister?.());
          return (
            <View ref={(ref) => {
              unregister?.();
              unregister = ref ? props.registerDropTarget?.(item().bone, ref) : undefined;
            }}>
              <Button
                size="sm"
                variant={isSelected() ? "primary" : "ghost"}
                disabled={props.disabled}
                tooltip={warning() ? <Tooltip label={warning()!} /> : undefined}
                class={`h-auto w-full flex-col items-stretch gap-0.5 overflow-hidden rounded-md px-2 py-1 ${isSelected() ? "" : "hover:bg-secondary/60"}`}
                style={glow()}
                onPress={() => props.onSelect(item().bone)}
              >
                <View class={`min-w-0 flex-row items-center gap-1.5 ${props.align === "right" ? "justify-end" : "justify-start"}`}>
                  <If when={warning()}>
                    <Icon name="alert-triangle" size={12} tone="warning" class="shrink-0" />
                  </If>
                  <View class="size-4 shrink-0 items-center justify-center rounded-full bg-foreground">
                    <Text class="text-(length:--type-xs) font-bold text-background">{item().num}</Text>
                  </View>
                  <Text class="min-w-0 shrink truncate text-(length:--type-xs) font-medium text-foreground">{item().label}</Text>
                </View>
                <Text class={`truncate text-(length:--type-xs) text-muted-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
                  {assigned() ?? props.t("body_part-NONE")}
                </Text>
              </Button>
            </View>
          );
        }}
      </Each>
    </View>
  );
}

function FingersDiagram(props: BodyFigureSelectorProps & { side: Side; viewport: ViewportSize }) {
  const flip = () => props.side === "Left";
  const sideTone = () => (props.side === "Left" ? "assign-left" : "assign-right");
  const handSize = computed(() => {
    if (!props.wide || props.viewport.width <= 0 || props.viewport.height <= 0) {
      const compactScale = 0.8;
      return {
        width: Math.round(figures.fingers.width * compactScale),
        height: Math.round(figures.fingers.height * compactScale),
        scale: compactScale,
      };
    }
    const maxW = Math.max(160, Math.min(340, props.viewport.width - 432));
    const maxH = Math.max(260, Math.min(560, props.viewport.height - 24));
    const scale = Math.min(maxW / figures.fingers.width, maxH / figures.fingers.height);
    return {
      width: Math.round(figures.fingers.width * scale),
      height: Math.round(figures.fingers.height * scale),
      scale,
    };
  });
  const joints = (finger: "Index" | "Middle" | "Ring" | "Little") => [
    { bone: `${props.side}${finger}Distal` as Bone, num: 1, label: props.t("onboarding-assign_trackers-joint-distal") },
    { bone: `${props.side}${finger}Intermediate` as Bone, num: 2, label: props.t("onboarding-assign_trackers-joint-intermediate") },
    { bone: `${props.side}${finger}Proximal` as Bone, num: 3, label: props.t("onboarding-assign_trackers-joint-proximal") },
  ];
  const thumbJoints = () => [
    { bone: `${props.side}ThumbDistal` as Bone, num: 1, label: props.t("onboarding-assign_trackers-joint-distal") },
    { bone: `${props.side}ThumbProximal` as Bone, num: 2, label: props.t("onboarding-assign_trackers-joint-proximal") },
    { bone: `${props.side}ThumbMetacarpal` as Bone, num: 3, label: props.t("onboarding-assign_trackers-joint-metacarpal") },
  ];
  const hotspots = computed(() => {
    const groups = figures.fingers.regions[props.side];
    return groups.flatMap((region) =>
      region.points.map((pt, idx) => ({ ...pt, num: region.id === "hand" ? 0 : idx + 1 })),
    );
  });

  return (
    <View class={props.wide ? "flex-row items-center justify-center gap-6" : "gap-3"}>
      <View class={props.wide ? "w-48 gap-3" : "w-full gap-2.5"}>
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-middle")} bones={joints("Middle")} align={props.wide ? "right" : "left"} t={props.t} tName={props.tName} slotTrackerKey={props.slotTrackerKey} velocityFor={props.velocityFor} partWarnings={props.partWarnings} requiredRoles={props.requiredRoles} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-index")} bones={joints("Index")} align={props.wide ? "right" : "left"} t={props.t} tName={props.tName} slotTrackerKey={props.slotTrackerKey} velocityFor={props.velocityFor} partWarnings={props.partWarnings} requiredRoles={props.requiredRoles} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-thumb")} bones={thumbJoints()} align={props.wide ? "right" : "left"} t={props.t} tName={props.tName} slotTrackerKey={props.slotTrackerKey} velocityFor={props.velocityFor} partWarnings={props.partWarnings} requiredRoles={props.requiredRoles} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
      </View>
      <View class="shrink-0 self-center" style={{ width: handSize().width, height: handSize().height }}>
        <Image
          src={figures.fingers.src}
          accessible={false}
          class="absolute inset-0 h-full w-full pointer-events-none object-fill"
          style={{ transform: [{ scaleX: flip() ? -1 : 1 }] }}
        />
        <Each of={hotspots()} key={(pt) => pt.bone}>
          {(pt) => {
            const x = () => (flip() ? figures.fingers.width - pt().x : pt().x) * handSize().scale;
            const y = () => pt().y * handSize().scale;
            return (
              <View
                role="button"
                focusable
                hitSlop={8}
                class="absolute items-center justify-center"
                style={{ width: 24, height: 24, left: x() - 12, top: y() - 12 }}
                accessibilityLabel={boneLabel(props.t, pt().bone)}
                onPress={() => { if (!props.disabled) props.onSelect({ bone: pt().bone }); }}
              >
                <View
                  class="size-5 items-center justify-center rounded-full border-2 bg-foreground"
                  style={{ borderColor: token(props.selected === pt().bone ? "ring" : sideTone()) }}
                >
                  <If when={pt().num > 0}>
                    <Text class="text-(length:--type-xs) font-bold text-background">{pt().num}</Text>
                  </If>
                </View>
              </View>
            );
          }}
        </Each>
      </View>
      <View class={props.wide ? "w-48 gap-3" : "w-full gap-2.5"}>
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-ring")} bones={joints("Ring")} align="left" t={props.t} tName={props.tName} slotTrackerKey={props.slotTrackerKey} velocityFor={props.velocityFor} partWarnings={props.partWarnings} requiredRoles={props.requiredRoles} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-little")} bones={joints("Little")} align="left" t={props.t} tName={props.tName} slotTrackerKey={props.slotTrackerKey} velocityFor={props.velocityFor} partWarnings={props.partWarnings} requiredRoles={props.requiredRoles} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <SlotCard
          bone={`${props.side}Hand` as Bone}
          t={props.t}
          trackerName={props.tName?.(`${props.side}Hand` as Bone)}
          trackerKey={props.slotTrackerKey?.(`${props.side}Hand` as Bone)}
          occupants={props.slotOccupants?.(`${props.side}Hand` as Bone)}
          velocityFor={props.velocityFor}
          warning={props.partWarnings?.[`${props.side}Hand` as Bone]}
          required={props.requiredRoles?.has(`${props.side}Hand` as Bone)}
          isTargeting={props.isTargeting}
          selected={props.selected === `${props.side}Hand`}
          disabled={props.disabled}
          wide={props.wide}
          onSelect={() => props.onSelect({ bone: `${props.side}Hand` as Bone })}
          onDragAssignedStart={props.onDragAssignedStart}
          onDragAssignedEnd={props.onDragAssignedEnd}
          registerDropTarget={props.registerDropTarget}
        />
      </View>
    </View>
  );
}

function ToesDiagram(props: BodyFigureSelectorProps & { side: Side; viewport: ViewportSize }) {
  const flip = () => props.side === "Left";
  const sideTone = () => (props.side === "Left" ? "assign-left" : "assign-right");
  const footSize = computed(() => {
    if (!props.wide || props.viewport.width <= 0 || props.viewport.height <= 0) {
      const footScale = 1.0;
      return {
        width: Math.round(figures.toes.width * footScale),
        height: Math.round(figures.toes.height * footScale),
        scale: footScale,
      };
    }
    const maxW = Math.max(100, Math.min(220, props.viewport.width - 368));
    const maxH = Math.max(240, Math.min(500, props.viewport.height - 150));
    const scale = Math.min(maxW / figures.toes.width, maxH / figures.toes.height);
    return {
      width: Math.round(figures.toes.width * scale),
      height: Math.round(figures.toes.height * scale),
      scale,
    };
  });
  const hotspots = computed(() =>
    figures.toes.regions[props.side].flatMap((region) => region.points).map((pt) => {
      const middleIdx = pt.bone.endsWith("IndexToe") ? 1 : pt.bone.endsWith("MiddleToe") ? 2 : pt.bone.endsWith("RingToe") ? 3 : 0;
      return { ...pt, num: middleIdx };
    }),
  );

  return (
    <View class="items-center gap-4">
      <View class="flex-row flex-wrap items-center justify-center gap-6">
        <View class={props.wide ? "w-40 self-end" : "w-full"}>
          <SlotCard bone={`${props.side}BigToe` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}BigToe` as Bone)} trackerKey={props.slotTrackerKey?.(`${props.side}BigToe` as Bone)} velocityFor={props.velocityFor} warning={props.partWarnings?.[`${props.side}BigToe` as Bone]} required={props.requiredRoles?.has(`${props.side}BigToe` as Bone)} isTargeting={props.isTargeting} selected={props.selected === `${props.side}BigToe`} disabled={props.disabled} wide={props.wide} align={props.wide ? "right" : "left"} onSelect={() => props.onSelect({ bone: `${props.side}BigToe` as Bone })} onDragAssignedStart={props.onDragAssignedStart} onDragAssignedEnd={props.onDragAssignedEnd} registerDropTarget={props.registerDropTarget} />
        </View>
        <View class="shrink-0" style={{ width: footSize().width, height: footSize().height }}>
          <Image
            src={figures.toes.src}
            accessible={false}
            class="absolute inset-0 h-full w-full pointer-events-none object-fill"
            style={{ transform: [{ scaleX: flip() ? -1 : 1 }] }}
          />
          <Each of={hotspots()} key={(pt) => pt.bone}>
            {(pt) => {
              const x = () => (flip() ? figures.toes.width - pt().x : pt().x) * footSize().scale;
              const y = () => pt().y * footSize().scale;
              return (
                <View
                  role="button"
                  focusable
                  hitSlop={8}
                  class="absolute items-center justify-center"
                  style={{ width: 24, height: 24, left: x() - 12, top: y() - 12 }}
                  accessibilityLabel={boneLabel(props.t, pt().bone)}
                  onPress={() => { if (!props.disabled) props.onSelect({ bone: pt().bone }); }}
                >
                  <View
                    class="size-5 items-center justify-center rounded-full border-2 bg-foreground"
                    style={{ borderColor: token(props.selected === pt().bone ? "ring" : sideTone()) }}
                  >
                    <If when={pt().num > 0}>
                      <Text class="text-(length:--type-xs) font-bold text-background">{pt().num}</Text>
                    </If>
                  </View>
                </View>
              );
            }}
          </Each>
        </View>
        <View class={props.wide ? "w-40 justify-between gap-24 self-stretch py-6" : "w-full gap-2"}>
          <SlotCard bone={`${props.side}Foot` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}Foot` as Bone)} trackerKey={props.slotTrackerKey?.(`${props.side}Foot` as Bone)} velocityFor={props.velocityFor} warning={props.partWarnings?.[`${props.side}Foot` as Bone]} required={props.requiredRoles?.has(`${props.side}Foot` as Bone)} isTargeting={props.isTargeting} selected={props.selected === `${props.side}Foot`} disabled={props.disabled} wide={props.wide} onSelect={() => props.onSelect({ bone: `${props.side}Foot` as Bone })} onDragAssignedStart={props.onDragAssignedStart} onDragAssignedEnd={props.onDragAssignedEnd} registerDropTarget={props.registerDropTarget} />
          <SlotCard bone={`${props.side}LittleToe` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}LittleToe` as Bone)} trackerKey={props.slotTrackerKey?.(`${props.side}LittleToe` as Bone)} velocityFor={props.velocityFor} warning={props.partWarnings?.[`${props.side}LittleToe` as Bone]} required={props.requiredRoles?.has(`${props.side}LittleToe` as Bone)} isTargeting={props.isTargeting} selected={props.selected === `${props.side}LittleToe`} disabled={props.disabled} wide={props.wide} onSelect={() => props.onSelect({ bone: `${props.side}LittleToe` as Bone })} onDragAssignedStart={props.onDragAssignedStart} onDragAssignedEnd={props.onDragAssignedEnd} registerDropTarget={props.registerDropTarget} />
        </View>
      </View>
      <View class="w-full max-w-lg rounded-xl border border-border bg-card/85 p-3">
        <Text class="mb-2 text-(length:--type-xs) font-semibold text-foreground">{props.t("onboarding-assign_trackers-toes-middle")}</Text>
        <View class="grid grid-cols-3 gap-2">
          <Each of={[
            { bone: `${props.side}IndexToe` as Bone, num: 1, label: props.t("onboarding-assign_trackers-toe-index") },
            { bone: `${props.side}MiddleToe` as Bone, num: 2, label: props.t("onboarding-assign_trackers-toe-middle") },
            { bone: `${props.side}RingToe` as Bone, num: 3, label: props.t("onboarding-assign_trackers-toe-ring") },
          ]} key={(item) => item.bone}>
            {(item) => {
              const isSelected = () => props.selected === item().bone;
              const assigned = () => props.tName?.(item().bone);
              const glow = computed(() => {
                const key = props.slotTrackerKey?.(item().bone);
                return key && props.velocityFor ? trackerGlowStyle(props.velocityFor(key)) : undefined;
              });
              let unregister: (() => void) | undefined;
              cleanup(() => unregister?.());
              return (
                <View ref={(ref) => {
                  unregister?.();
                  unregister = ref ? props.registerDropTarget?.(item().bone, ref) : undefined;
                }}>
                  <Button
                    size="sm"
                    variant={isSelected() ? "primary" : "ghost"}
                    disabled={props.disabled}
                    class="h-auto w-full flex-col items-start gap-0.5 rounded-md px-2 py-1.5"
                    style={glow()}
                    onPress={() => props.onSelect({ bone: item().bone })}
                  >
                    <View class="flex-row items-center gap-1.5">
                      <View class="size-4 items-center justify-center rounded-full bg-foreground">
                        <Text class="text-(length:--type-xs) font-bold text-background">{item().num}</Text>
                      </View>
                      <Text class="text-(length:--type-xs) font-medium text-foreground">{item().label}</Text>
                    </View>
                    <Text class="text-(length:--type-xs) text-muted-foreground">{assigned() ?? props.t("body_part-NONE")}</Text>
                  </Button>
                </View>
              );
            }}
          </Each>
        </View>
      </View>
    </View>
  );
}

/** Interactive upstream-style character, hand, and foot assignment diagram with callout lines and live velocity glow. */
export function BodyFigureSelector(props: BodyFigureSelectorProps) {
  const tab = signal<FigureTab>("body");
  const side = signal<Side>("Right");
  const viewportSize = signal<ViewportSize>({ width: 0, height: 0 });

  const renderDiagram = () => (
    <>
      <If when={tab() === "body"}>
        <BodyDiagram {...props} viewport={viewportSize()} />
      </If>
      <If when={tab() === "fingers"}>
        <FingersDiagram {...props} side={side()} viewport={viewportSize()} />
      </If>
      <If when={tab() === "toes"}>
        <ToesDiagram {...props} side={side()} viewport={viewportSize()} />
      </If>
    </>
  );

  return (
    <View class={props.wide ? "flex-1 min-h-0 gap-3" : "gap-4"}>
      <View class="shrink-0 flex-row flex-wrap items-center justify-between gap-2">
        <View class="shrink-0">
          <Tabs
            size="sm"
            options={partTabs.map((value) => ({ value, label: props.t(`onboarding-assign_trackers-tab-${value}`) }))}
            value={tab()}
            onChange={(event) => tab.set(event.value)}
          />
        </View>
        <If when={tab() === "body"} else={(
          <View class="shrink-0 flex-row items-center gap-1 rounded-full border border-border bg-card p-1">
            <Button
              size="sm"
              variant={side() === "Left" ? "secondary" : "ghost"}
              class="h-7 rounded-full px-2.5"
              onPress={() => side.set("Left")}
            >
              <View class="size-2.5 rounded-full bg-assign-left" />
              <Text class="text-(length:--type-xs) font-medium text-foreground">
                {props.t(tab() === "fingers" ? "body_part-LEFT_HAND" : "body_part-LEFT_FOOT")}
              </Text>
            </Button>
            <Button
              size="sm"
              variant={side() === "Right" ? "secondary" : "ghost"}
              class="h-7 rounded-full px-2.5"
              onPress={() => side.set("Right")}
            >
              <View class="size-2.5 rounded-full bg-assign-right" />
              <Text class="text-(length:--type-xs) font-medium text-foreground">
                {props.t(tab() === "fingers" ? "body_part-RIGHT_HAND" : "body_part-RIGHT_FOOT")}
              </Text>
            </Button>
          </View>
        )}>
          <Button
            size="sm"
            variant="secondary"
            class="h-8 shrink-0 gap-2 rounded-full border border-border px-3"
            accessibilityLabel={props.t("onboarding-assign_trackers-mirror")}
            onPress={() => props.onMirrorChange({ mirror: !props.mirror })}
          >
            <View class="flex-row items-center gap-1">
              <View class={`size-2.5 rounded-full ${props.mirror ? "bg-assign-left" : "bg-assign-right"}`} />
              <Text class="text-(length:--type-xs) font-medium text-foreground">
                {props.t(props.mirror ? "onboarding-assign_trackers-side-left" : "onboarding-assign_trackers-side-right")}
              </Text>
            </View>
            <Icon name="reset" size={12} tone="muted-foreground" />
            <View class="flex-row items-center gap-1">
              <View class={`size-2.5 rounded-full ${props.mirror ? "bg-assign-right" : "bg-assign-left"}`} />
              <Text class="text-(length:--type-xs) font-medium text-foreground">
                {props.t(props.mirror ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left")}
              </Text>
            </View>
          </Button>
        </If>
        <View class="shrink-0 flex-row items-center gap-2">
          <If when={props.onUndo && props.canUndo}>
            <Button
              size="sm"
              variant="secondary"
              icon="arrow-left"
              class="shrink-0"
              label={props.t("onboarding-assign_trackers-undo")}
              disabled={props.disabled}
              onPress={props.onUndo}
            />
          </If>
          <If when={props.onResetAssignments}>
            <Button
              size="sm"
              variant="secondary"
              class="shrink-0"
              label={props.t("onboarding-assign_trackers-reset_assignments")}
              disabled={props.disabled || !props.canResetAssignments}
              onPress={props.onResetAssignments}
            />
          </If>
        </View>
      </View>
      <If when={props.wide} else={renderDiagram()}>
        <View
          testID="body-figure-stage-viewport"
          class="flex-1 min-h-0 min-w-0"
          onLayout={({ bounds }) => {
            const width = Math.round(bounds.size.width);
            const height = Math.round(bounds.size.height);
            const prev = viewportSize();
            if (width > 0 && height > 0 && (prev.width !== width || prev.height !== height)) {
              viewportSize.set({ width, height });
            }
          }}
        >
          <Scroll class="flex-1 min-h-0" contentClass="min-h-full items-center justify-center">
            {renderDiagram()}
          </Scroll>
        </View>
      </If>
    </View>
  );
}
