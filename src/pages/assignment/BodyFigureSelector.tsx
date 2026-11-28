import { Canvas, cleanup, computed, Image, signal, Text, token, View, type ViewRef } from "nsh";
import type { Bone, Translate } from "../../store";
import { Button, Icon, Tabs } from "../../ui";
import { boneLabel, boneSide, figures, type FigureTab, type Side } from "./bodyFigures";

export interface BodyFigureSelectorProps {
  t: Translate;
  tName?: (bone: Bone) => string | undefined;
  selected?: Bone | null;
  disabled?: boolean;
  wide?: boolean;
  mirror: boolean;
  showAll?: boolean;
  canResetAssignments?: boolean;
  onResetAssignments?: () => void;
  onMirrorChange: (event: { mirror: boolean }) => void;
  onSelect: (event: { bone: Bone }) => void;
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

interface BodySlotLayout {
  readonly bone: Bone;
  readonly col: "left" | "right";
  readonly y: number;
  readonly dotX: number;
  readonly dotY: number;
}

const BODY_W = 228;
const BODY_H = 548;
const SCALE_X = BODY_W / 163;
const SCALE_Y = BODY_H / 392;

function bodySlots(mirror: boolean, showAll: boolean, isAssigned: (bone: Bone) => boolean): readonly BodySlotLayout[] {
  const leftSide: Side = mirror ? "Left" : "Right";
  const rightSide: Side = mirror ? "Right" : "Left";
  const sideDotX = (side: Side, near: number) => {
    const base = side === "Left" ? 164 - near : near;
    return (mirror ? 163 - base : base) * SCALE_X;
  };
  const centerX = (mirror ? 163 - 82 : 82) * SCALE_X;
  const all: BodySlotLayout[] = [
    // Left column (top to bottom)
    { bone: "Head", col: "left", y: 12, dotX: centerX, dotY: 35 * SCALE_Y },
    { bone: "Neck", col: "left", y: 66, dotX: centerX, dotY: 80 * SCALE_Y },
    { bone: `${leftSide}Shoulder`, col: "left", y: 120, dotX: sideDotX(leftSide, 44), dotY: 90 * SCALE_Y },
    { bone: `${leftSide}UpperArm`, col: "left", y: 174, dotX: sideDotX(leftSide, 30), dotY: 140 * SCALE_Y },
    { bone: `${leftSide}LowerArm`, col: "left", y: 228, dotX: sideDotX(leftSide, 20), dotY: 185 * SCALE_Y },
    { bone: `${leftSide}Hand`, col: "left", y: 282, dotX: sideDotX(leftSide, 15), dotY: 207 * SCALE_Y },
    { bone: "Hip", col: "left", y: 344, dotX: centerX, dotY: 181 * SCALE_Y },
    { bone: `${leftSide}UpperLeg`, col: "left", y: 404, dotX: sideDotX(leftSide, 63), dotY: 267 * SCALE_Y },
    { bone: `${leftSide}LowerLeg`, col: "left", y: 458, dotX: sideDotX(leftSide, 52), dotY: 355 * SCALE_Y },
    { bone: `${leftSide}Foot`, col: "left", y: 512, dotX: sideDotX(leftSide, 62), dotY: 372 * SCALE_Y },
    // Right column (top to bottom)
    { bone: "UpperChest", col: "right", y: 12, dotX: centerX, dotY: 105 * SCALE_Y },
    { bone: "LowerChest", col: "right", y: 66, dotX: centerX, dotY: 120 * SCALE_Y },
    { bone: `${rightSide}Shoulder`, col: "right", y: 120, dotX: sideDotX(rightSide, 44), dotY: 90 * SCALE_Y },
    { bone: `${rightSide}UpperArm`, col: "right", y: 174, dotX: sideDotX(rightSide, 30), dotY: 140 * SCALE_Y },
    { bone: `${rightSide}LowerArm`, col: "right", y: 228, dotX: sideDotX(rightSide, 20), dotY: 185 * SCALE_Y },
    { bone: `${rightSide}Hand`, col: "right", y: 282, dotX: sideDotX(rightSide, 15), dotY: 207 * SCALE_Y },
    { bone: "UpperWaist", col: "right", y: 344, dotX: centerX, dotY: 155 * SCALE_Y },
    { bone: "LowerWaist", col: "right", y: 398, dotX: centerX, dotY: 169 * SCALE_Y },
    { bone: `${rightSide}UpperLeg`, col: "right", y: 444, dotX: sideDotX(rightSide, 63), dotY: 267 * SCALE_Y },
    { bone: `${rightSide}LowerLeg`, col: "right", y: 492, dotX: sideDotX(rightSide, 52), dotY: 355 * SCALE_Y },
    { bone: `${rightSide}Foot`, col: "right", y: 538, dotX: sideDotX(rightSide, 62), dotY: 372 * SCALE_Y },
  ];
  if (showAll) return all;
  return all.filter((slot) => CORE_BODY_PARTS.has(slot.bone) || isAssigned(slot.bone));
}

function slotColorToken(bone: Bone, assigned: boolean, selected: boolean): "ring" | "assign-left" | "assign-right" | "success" | "border" {
  if (selected) return "ring";
  const side = boneSide(bone);
  if (side === "Left") return "assign-left";
  if (side === "Right") return "assign-right";
  return assigned ? "success" : "border";
}

function SlotCard(props: {
  bone: Bone;
  t: Translate;
  trackerName?: string;
  selected: boolean;
  disabled?: boolean;
  align?: "left" | "right";
  onSelect: () => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}) {
  let unregister: (() => void) | undefined;
  cleanup(() => unregister?.());
  return (
    <View ref={(ref) => {
      unregister?.();
      unregister = ref ? props.registerDropTarget?.(props.bone, ref) : undefined;
    }}>
      <Button
        onPress={props.onSelect}
        selected={props.selected}
        disabled={props.disabled}
        variant="secondary"
        size="sm"
        accessibilityLabel={props.trackerName ? `${boneLabel(props.t, props.bone)}: ${props.trackerName}` : boneLabel(props.t, props.bone)}
        class={`h-auto min-h-11 w-full flex-col items-stretch gap-1 rounded-lg border px-2.5 py-1.5 ${
          props.selected ? "border-ring bg-primary/20" : "border-border bg-card/90"
        }`}
      >
        <Text class={`truncate text-xs font-semibold text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
          {boneLabel(props.t, props.bone)}
        </Text>
        <If when={props.trackerName} else={(
          <Text class={`text-xs text-muted-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
            {props.t("body_part-NONE")}
          </Text>
        )}>
          {(name) => (
            <View class={`flex-row items-center gap-1.5 rounded bg-primary/25 px-1.5 py-0.5 ${props.align === "right" ? "self-end" : "self-start"}`}>
              <Icon name="tracker" size={12} tone="primary" />
              <Text class="truncate text-xs font-medium text-foreground">{name()}</Text>
            </View>
          )}
        </If>
      </Button>
    </View>
  );
}

function BodyDiagram(props: BodyFigureSelectorProps) {
  const slots = computed(() =>
    bodySlots(props.mirror, props.showAll === true, (bone) => props.tName?.(bone) !== undefined),
  );
  const leftSlots = computed(() => slots().filter((s) => s.col === "left"));
  const rightSlots = computed(() => slots().filter((s) => s.col === "right"));

  const stageW = 680;
  const stageH = BODY_H + 46;
  const colW = 168;
  const imgX = (stageW - BODY_W) / 2;
  const imgY = 18;

  return (
    <If when={props.wide} else={(
      <View class="gap-3">
        <View class="self-center" style={{ width: BODY_W, height: BODY_H }}>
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
                style={{ left: slot().dotX - 10, top: slot().dotY - 10 }}
                accessibilityLabel={boneLabel(props.t, slot().bone)}
                onPress={() => props.onSelect({ bone: slot().bone })}
              >
                <View class="size-3 rounded-full border-2 border-foreground" style={{
                  backgroundColor: token(slotColorToken(slot().bone, !!props.tName?.(slot().bone), props.selected === slot().bone)),
                }} />
              </Button>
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
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                onSelect={() => props.onSelect({ bone: slot().bone })}
                registerDropTarget={props.registerDropTarget}
              />
            )}
          </Each>
        </View>
      </View>
    )}>
      <View class="self-center" style={{ width: stageW, height: stageH }}>
        <Canvas
          class="pointer-events-none absolute inset-0 h-full w-full"
          draw={(cx) => {
            const list = slots();
            const cardCenterOffset = 22;
            const leftList = list.filter((s) => s.col === "left");
            const rightList = list.filter((s) => s.col === "right");
            const drawColumnLines = (items: readonly BodySlotLayout[], side: "left" | "right") => {
              const step = items.length > 1 ? (stageH - 64) / (items.length - 1) : 0;
              items.forEach((slot, idx) => {
                const cardY = (items.length === 1 ? stageH / 2 : 12 + idx * step) + cardCenterOffset;
                const cardX = side === "left" ? colW : stageW - colW;
                const kneeX = side === "left" ? cardX + 26 : cardX - 26;
                const dotX = imgX + slot.dotX;
                const dotY = imgY + slot.dotY;
                const active = props.selected === slot.bone;
                const assigned = !!props.tName?.(slot.bone);
                cx.strokeStyle = token(slotColorToken(slot.bone, assigned, active));
                cx.lineWidth = active ? 2.5 : 1.5;
                cx.globalAlpha = active ? 1 : assigned ? 0.85 : 0.45;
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
        <View class="absolute" style={{ left: imgX, top: imgY, width: BODY_W, height: BODY_H }}>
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
                style={{ left: slot().dotX - 10, top: slot().dotY - 10 }}
                accessibilityLabel={boneLabel(props.t, slot().bone)}
                onPress={() => props.onSelect({ bone: slot().bone })}
              >
                <View
                  class="size-3 rounded-full border-2 border-foreground"
                  style={{
                    backgroundColor: token(slotColorToken(slot().bone, !!props.tName?.(slot().bone), props.selected === slot().bone)),
                  }}
                />
              </Button>
            )}
          </Each>
        </View>
        <View class="absolute top-3 bottom-3 left-0 justify-between" style={{ width: colW }}>
          <Each of={leftSlots()} key={(slot) => slot.bone}>
            {(slot) => (
              <SlotCard
                bone={slot().bone}
                t={props.t}
                trackerName={props.tName?.(slot().bone)}
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                align="right"
                onSelect={() => props.onSelect({ bone: slot().bone })}
                registerDropTarget={props.registerDropTarget}
              />
            )}
          </Each>
        </View>
        <View class="absolute top-3 bottom-3 right-0 justify-between" style={{ width: colW }}>
          <Each of={rightSlots()} key={(slot) => slot.bone}>
            {(slot) => (
              <SlotCard
                bone={slot().bone}
                t={props.t}
                trackerName={props.tName?.(slot().bone)}
                selected={props.selected === slot().bone}
                disabled={props.disabled}
                align="left"
                onSelect={() => props.onSelect({ bone: slot().bone })}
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
  selected?: Bone | null;
  disabled?: boolean;
  align?: "left" | "right";
  onSelect: (bone: Bone) => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}) {
  return (
    <View class="gap-1.5 rounded-xl border border-border bg-card/85 p-3">
      <Text class={`text-xs font-semibold text-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
        {props.title}
      </Text>
      <Each of={props.bones} key={(item) => item.bone}>
        {(item) => {
          const assigned = () => props.tName?.(item().bone);
          const isSelected = () => props.selected === item().bone;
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
                class={`h-auto w-full flex-col items-stretch gap-0.5 rounded-md px-2 py-1 ${isSelected() ? "" : "hover:bg-secondary/60"}`}
                onPress={() => props.onSelect(item().bone)}
              >
                <View class={`flex-row items-center gap-1.5 ${props.align === "right" ? "justify-end" : "justify-start"}`}>
                  <View class="size-4 items-center justify-center rounded-full bg-foreground">
                    <Text class="text-xs font-bold text-background">{item().num}</Text>
                  </View>
                  <Text class="text-xs font-medium text-foreground">{item().label}</Text>
                </View>
                <Text class={`text-xs text-muted-foreground ${props.align === "right" ? "text-right" : "text-left"}`}>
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

function FingersDiagram(props: BodyFigureSelectorProps & { side: Side }) {
  const flip = () => props.side === "Left";
  const sideTone = () => (props.side === "Left" ? "assign-left" : "assign-right");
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
    <View class={props.wide ? "flex-row items-center justify-center gap-6" : "gap-4"}>
      <View class="w-48 gap-3">
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-middle")} bones={joints("Middle")} align="right" t={props.t} tName={props.tName} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-index")} bones={joints("Index")} align="right" t={props.t} tName={props.tName} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-thumb")} bones={thumbJoints()} align="right" t={props.t} tName={props.tName} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
      </View>
      <View class="shrink-0 self-center" style={{ width: figures.fingers.width, height: figures.fingers.height }}>
        <Image
          src={figures.fingers.src}
          accessible={false}
          class="absolute inset-0 h-full w-full pointer-events-none object-fill"
          style={{ transform: [{ scaleX: flip() ? -1 : 1 }] }}
        />
        <Each of={hotspots()} key={(pt) => pt.bone}>
          {(pt) => {
            const x = () => (flip() ? figures.fingers.width - pt().x : pt().x);
            return (
              <Button
                variant="ghost"
                size="sm"
                class="absolute h-6 w-6 min-h-0 min-w-0 items-center justify-center p-0"
                style={{ left: x() - 12, top: pt().y - 12 }}
                accessibilityLabel={boneLabel(props.t, pt().bone)}
                onPress={() => props.onSelect({ bone: pt().bone })}
              >
                <View
                  class="size-5 items-center justify-center rounded-full border-2 bg-foreground"
                  style={{ borderColor: token(props.selected === pt().bone ? "ring" : sideTone()) }}
                >
                  <If when={pt().num > 0}>
                    <Text class="text-xs font-bold text-background">{pt().num}</Text>
                  </If>
                </View>
              </Button>
            );
          }}
        </Each>
      </View>
      <View class="w-48 gap-3">
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-ring")} bones={joints("Ring")} align="left" t={props.t} tName={props.tName} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <DigitGroupCard title={props.t("onboarding-assign_trackers-finger-little")} bones={joints("Little")} align="left" t={props.t} tName={props.tName} selected={props.selected} disabled={props.disabled} onSelect={(bone) => props.onSelect({ bone })} registerDropTarget={props.registerDropTarget} />
        <SlotCard bone={`${props.side}Hand` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}Hand` as Bone)} selected={props.selected === `${props.side}Hand`} disabled={props.disabled} onSelect={() => props.onSelect({ bone: `${props.side}Hand` as Bone })} registerDropTarget={props.registerDropTarget} />
      </View>
    </View>
  );
}

function ToesDiagram(props: BodyFigureSelectorProps & { side: Side }) {
  const flip = () => props.side === "Left";
  const sideTone = () => (props.side === "Left" ? "assign-left" : "assign-right");
  const footScale = 1.25;
  const footW = Math.round(figures.toes.width * footScale);
  const footH = Math.round(figures.toes.height * footScale);
  const hotspots = computed(() =>
    figures.toes.regions[props.side].flatMap((region) => region.points).map((pt) => {
      const middleIdx = pt.bone.endsWith("IndexToe") ? 1 : pt.bone.endsWith("MiddleToe") ? 2 : pt.bone.endsWith("RingToe") ? 3 : 0;
      return { ...pt, num: middleIdx };
    }),
  );

  return (
    <View class="items-center gap-4">
      <View class="flex-row flex-wrap items-center justify-center gap-6">
        <View class="w-40 self-end">
          <SlotCard bone={`${props.side}BigToe` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}BigToe` as Bone)} selected={props.selected === `${props.side}BigToe`} disabled={props.disabled} align="right" onSelect={() => props.onSelect({ bone: `${props.side}BigToe` as Bone })} registerDropTarget={props.registerDropTarget} />
        </View>
        <View class="shrink-0" style={{ width: footW, height: footH }}>
          <Image
            src={figures.toes.src}
            accessible={false}
            class="absolute inset-0 h-full w-full pointer-events-none object-fill"
            style={{ transform: [{ scaleX: flip() ? -1 : 1 }] }}
          />
          <Each of={hotspots()} key={(pt) => pt.bone}>
            {(pt) => {
              const x = () => (flip() ? figures.toes.width - pt().x : pt().x) * footScale;
              const y = () => pt().y * footScale;
              return (
                <Button
                  variant="ghost"
                  size="sm"
                  class="absolute h-6 w-6 min-h-0 min-w-0 items-center justify-center p-0"
                  style={{ left: x() - 12, top: y() - 12 }}
                  accessibilityLabel={boneLabel(props.t, pt().bone)}
                  onPress={() => props.onSelect({ bone: pt().bone })}
                >
                  <View
                    class="size-5 items-center justify-center rounded-full border-2 bg-foreground"
                    style={{ borderColor: token(props.selected === pt().bone ? "ring" : sideTone()) }}
                  >
                    <If when={pt().num > 0}>
                      <Text class="text-xs font-bold text-background">{pt().num}</Text>
                    </If>
                  </View>
                </Button>
              );
            }}
          </Each>
        </View>
        <View class="w-40 justify-between gap-24 self-stretch py-6">
          <SlotCard bone={`${props.side}Foot` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}Foot` as Bone)} selected={props.selected === `${props.side}Foot`} disabled={props.disabled} onSelect={() => props.onSelect({ bone: `${props.side}Foot` as Bone })} registerDropTarget={props.registerDropTarget} />
          <SlotCard bone={`${props.side}LittleToe` as Bone} t={props.t} trackerName={props.tName?.(`${props.side}LittleToe` as Bone)} selected={props.selected === `${props.side}LittleToe`} disabled={props.disabled} onSelect={() => props.onSelect({ bone: `${props.side}LittleToe` as Bone })} registerDropTarget={props.registerDropTarget} />
        </View>
      </View>
      <View class="w-full max-w-lg rounded-xl border border-border bg-card/85 p-3">
        <Text class="mb-2 text-xs font-semibold text-foreground">{props.t("onboarding-assign_trackers-toes-middle")}</Text>
        <View class="grid grid-cols-3 gap-2">
          <Each of={[
            { bone: `${props.side}IndexToe` as Bone, num: 1, label: props.t("onboarding-assign_trackers-toe-index") },
            { bone: `${props.side}MiddleToe` as Bone, num: 2, label: props.t("onboarding-assign_trackers-toe-middle") },
            { bone: `${props.side}RingToe` as Bone, num: 3, label: props.t("onboarding-assign_trackers-toe-ring") },
          ]} key={(item) => item.bone}>
            {(item) => {
              const isSelected = () => props.selected === item().bone;
              const assigned = () => props.tName?.(item().bone);
              return (
                <Button
                  size="sm"
                  variant={isSelected() ? "primary" : "ghost"}
                  disabled={props.disabled}
                  class="h-auto flex-col items-start gap-0.5 rounded-md px-2 py-1.5"
                  onPress={() => props.onSelect({ bone: item().bone })}
                >
                  <View class="flex-row items-center gap-1.5">
                    <View class="size-4 items-center justify-center rounded-full bg-foreground">
                      <Text class="text-xs font-bold text-background">{item().num}</Text>
                    </View>
                    <Text class="text-xs font-medium text-foreground">{item().label}</Text>
                  </View>
                  <Text class="text-xs text-muted-foreground">{assigned() ?? props.t("body_part-NONE")}</Text>
                </Button>
              );
            }}
          </Each>
        </View>
      </View>
    </View>
  );
}

/** Interactive upstream-style character, hand, and foot assignment diagram with callout lines. */
export function BodyFigureSelector(props: BodyFigureSelectorProps) {
  const tab = signal<FigureTab>("body");
  const side = signal<Side>("Right");

  return (
    <View class="gap-4">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Tabs
          size="sm"
          options={partTabs.map((value) => ({ value, label: props.t(`onboarding-assign_trackers-tab-${value}`) }))}
          value={tab()}
          onChange={(event) => tab.set(event.value)}
        />
        <If when={tab() === "body"} else={(
          <View class="flex-row items-center gap-1 rounded-full border border-border bg-card p-1">
            <Button
              size="sm"
              variant={side() === "Left" ? "secondary" : "ghost"}
              class="h-7 rounded-full px-2.5"
              onPress={() => side.set("Left")}
            >
              <View class="size-2.5 rounded-full bg-assign-left" />
              <Text class="text-xs font-medium text-foreground">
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
              <Text class="text-xs font-medium text-foreground">
                {props.t(tab() === "fingers" ? "body_part-RIGHT_HAND" : "body_part-RIGHT_FOOT")}
              </Text>
            </Button>
          </View>
        )}>
          <Button
            size="sm"
            variant="secondary"
            class="h-8 gap-2 rounded-full border border-border px-3"
            accessibilityLabel={props.t("onboarding-assign_trackers-mirror")}
            onPress={() => props.onMirrorChange({ mirror: !props.mirror })}
          >
            <View class="flex-row items-center gap-1">
              <View class={`size-2.5 rounded-full ${props.mirror ? "bg-assign-left" : "bg-assign-right"}`} />
              <Text class="text-xs font-medium text-foreground">
                {props.t(props.mirror ? "onboarding-assign_trackers-side-left" : "onboarding-assign_trackers-side-right")}
              </Text>
            </View>
            <Icon name="reset" size={12} tone="muted-foreground" />
            <View class="flex-row items-center gap-1">
              <View class={`size-2.5 rounded-full ${props.mirror ? "bg-assign-right" : "bg-assign-left"}`} />
              <Text class="text-xs font-medium text-foreground">
                {props.t(props.mirror ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left")}
              </Text>
            </View>
          </Button>
        </If>
        <If when={props.onResetAssignments}>
          <Button
            size="sm"
            variant="secondary"
            label={props.t("onboarding-assign_trackers-reset_assignments")}
            disabled={props.disabled || !props.canResetAssignments}
            onPress={props.onResetAssignments}
          />
        </If>
      </View>
      <If when={tab() === "body"}>
        <BodyDiagram {...props} />
      </If>
      <If when={tab() === "fingers"}>
        <FingersDiagram {...props} side={side()} />
      </If>
      <If when={tab() === "toes"}>
        <ToesDiagram {...props} side={side()} />
      </If>
    </View>
  );
}
