import { cleanup, computed, effect, Image, Scroll, signal, Text, token, View, type ViewRef } from "nsh";
import { trackerKeyId, type ProfileEpoch, type TrackerKey, type TrackerKeyId, type Translate } from "../../store";
import { Button, Card, Checkbox, Dialog, NumberInput } from "../../ui";
import { controlMotion } from "../../ui/styles";
import { CalibrationError, CalibrationLayout, createCalibrationAction, createMountingSelection, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";

export type MountingGamepadAction = "left" | "right" | "up" | "down" | "confirm" | "cancel";
export type MountingGamepadInput = (listener: (action: MountingGamepadAction) => void) => () => void;

export interface ManualMountingUpdate {
  tracker: TrackerKey;
  epoch: ProfileEpoch | null;
  /** SlimeVR's mounting yaw: back = 0°, left = +90°, right = −90°. */
  yawDeg: number;
  fixed: boolean;
}

export interface ManualMountingPageProps extends CalibrationPageProps {
  mountingYawDeg?: (tracker: TrackerKey) => number | null | undefined;
  onSetMountingYaw?: (event: ManualMountingUpdate) => void | Promise<void>;
  /** The shell's scoped controller input, with a release function for the picker. */
  bindGamepad?: MountingGamepadInput;
}

const size = 240;
const center = size / 2;
const radius = center - 4;
const buttonRadius = 84;
const buttonSize = 48;
const wedges = [
  { id: "front", short: "F", yaw: 180 },
  { id: "front_right", short: "FR", yaw: -135 },
  { id: "right", short: "R", yaw: -90 },
  { id: "back_right", short: "BR", yaw: -45 },
  { id: "back", short: "B", yaw: 0 },
  { id: "back_left", short: "BL", yaw: 45 },
  { id: "left", short: "L", yaw: 90 },
  { id: "front_left", short: "FL", yaw: 135 },
].map((direction, index) => {
  const bearing = index * Math.PI / 4;
  const a = bearing - Math.PI / 8 + 0.015;
  const b = bearing + Math.PI / 8 - 0.015;
  const d = `M${center} ${center}L${center + Math.sin(a) * radius} ${center - Math.cos(a) * radius}A${radius} ${radius} 0 0 1 ${center + Math.sin(b) * radius} ${center - Math.cos(b) * radius}Z`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size}"><path d="${d}"/></svg>`;
  return {
    ...direction,
    index,
    src: `data:image/svg+xml,${encodeURIComponent(svg)}`,
    left: center + Math.sin(bearing) * buttonRadius - buttonSize / 2,
    top: center - Math.cos(bearing) * buttonRadius - buttonSize / 2,
  };
});

const moves = { left: -1, right: 1, up: -2, down: 2 } as const;
const keyActions = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" } as const;

function orientationIndex(yaw: number) {
  return (Math.round((yaw + 180) / 45) + 8) % 8;
}

export function matchingMountingDirection(yaw: number | null | undefined) {
  if (yaw == null || !Number.isFinite(yaw)) return undefined;
  const normalized = ((yaw + 180) % 360 + 360) % 360 - 180;
  const wedge = wedges[orientationIndex(normalized)];
  if (!wedge) return undefined;
  const delta = Math.abs((((normalized - wedge.yaw) + 180) % 360 + 360) % 360 - 180);
  return delta < 0.001 ? wedge : undefined;
}

function OrientationWheel(props: {
  yaw: number | null;
  disabled: boolean;
  t: Translate;
  onChange: (yaw: number) => void;
}) {
  const buttons: (ViewRef | undefined)[] = [];
  const selected = computed(() => matchingMountingDirection(props.yaw));
  let focusedIndex: number | undefined;

  function pointAt(x: number, y: number) {
    if (props.disabled) return;
    const dx = x - center;
    const dy = y - center;
    const distance = Math.hypot(dx, dy);
    if (distance < buttonSize / 2 || distance > radius) return;
    const bearing = Math.atan2(dx, -dy);
    const index = (Math.round(bearing / (Math.PI / 4)) + 8) % 8;
    props.onChange(wedges[index]!.yaw);
  }

  return (
    <View
      class="relative self-center"
      style={{ direction: "ltr", width: size, height: size }}
      captureKeys={["left", "right", "up", "down"]}
      onKeyDown={(event) => {
        if (props.disabled || !(event.key in keyActions)) return;
        const action = keyActions[event.key as keyof typeof keyActions];
        const current = focusedIndex ?? (props.yaw === null ? 0 : orientationIndex(props.yaw));
        const next = (current + moves[action] + wedges.length) % wedges.length;
        buttons[next]?.focus();
        focusedIndex = next;
        props.onChange(wedges[next]!.yaw);
      }}
    >
      <View class="absolute inset-0" accessible={false} focusable={false} onPress={(event) => pointAt(event.position.x, event.position.y)}>
        <Each of={wedges} key={(wedge) => wedge.id}>
          {(wedge) => (
            <Image
              accessible={false}
              src={wedge().src}
              class={`pointer-events-none absolute inset-0 size-full ${controlMotion}`}
              style={{ tintColor: token(selected() === wedge() ? "primary" : "muted-foreground"), opacity: selected() === wedge() ? 0.65 : 0.2 }}
            />
          )}
        </Each>
      </View>
      <Each of={wedges} key={(wedge) => wedge.id}>
        {(wedge) => (
          <View class="absolute" style={{ left: wedge().left, top: wedge().top }} onFocusIn={() => { focusedIndex = wedge().index; }}>
            <Button
              ref={(node: ViewRef) => { buttons[wedge().index] = node; }}
              testID={`mounting-wedge-${wedge().id}`}
              class="size-12"
              size="sm"
              variant={selected() === wedge() ? "primary" : "ghost"}
              selected={selected() === wedge()}
              disabled={props.disabled}
              accessibilityLabel={props.t(`tracker-rotation-${wedge().id}`)}
              onPress={() => props.onChange(wedge().yaw)}
            >
              <Text>{wedge().short}</Text>
            </Button>
          </View>
        )}
      </Each>
    </View>
  );
}

type EditTarget = { readonly tracker: TrackerKey; readonly epoch: ProfileEpoch | null };

export function MountingEditor(props: {
  target: EditTarget;
  label: string;
  yaw: number | null | undefined;
  fixed: boolean;
  individual?: boolean;
  t: Translate;
  bindGamepad?: MountingGamepadInput;
  onApply?: ManualMountingPageProps["onSetMountingYaw"];
  onClose: () => void;
}) {
  const originalYaw = props.yaw ?? null;
  const originalFixed = props.fixed;
  const yaw = signal<number | null>(originalYaw);
  const fixed = signal(originalFixed || props.individual === true);
  const action = createCalibrationAction();
  const direction = computed(() => matchingMountingDirection(yaw()));
  const valid = () => {
    const angle = yaw();
    return angle !== null && Number.isFinite(angle) && Math.abs(angle) <= 180;
  };
  const enabled = () => !!props.onApply && !action.busy();
  const canApply = computed(() => enabled() && valid() && (yaw() !== originalYaw || fixed() !== originalFixed));
  const applyLabel = computed(() => {
    if (yaw() === originalYaw && fixed() !== originalFixed) {
      return props.t(fixed() ? "calibration-mounting-manual-lock_current" : "calibration-mounting-manual-unlock");
    }
    return props.t("calibration-mounting-manual-apply");
  });

  async function apply() {
    const angle = yaw();
    const onApply = props.onApply;
    if (!onApply || !canApply() || angle === null) return;
    if (await action.run(() => onApply({ ...props.target, yawDeg: angle, fixed: fixed() }), props.t("calibration-mounting-manual-save_error"))) {
      props.onClose();
    }
  }

  effect(() => {
    const unbind = props.bindGamepad?.((input) => {
      if (action.busy()) return;
      if (input === "cancel") props.onClose();
      else if (input === "confirm") void apply();
      else if (enabled()) {
        const angle = yaw();
        const index = angle === null || !valid() ? 0 : orientationIndex(angle);
        yaw.set(wedges[(index + moves[input] + wedges.length) % wedges.length]!.yaw);
      }
    });
    if (unbind) cleanup(unbind);
  });

  return (
    <Dialog
      open
      closeOnEscape={!action.busy()}
      closeOnBackdropPress={!action.busy()}
      onOpenChange={(event) => { if (!event.open && !action.busy()) props.onClose(); }}
      accessibilityLabel={props.t("mounting_selection_menu")}
      class="max-w-md max-h-full"
    >
      <Scroll class="shrink">
        <View class="gap-3 p-1">
          <Text role="header" class="font-semibold text-foreground">{props.t("mounting_selection_menu")}</Text>
          <Text class="text-muted-foreground">{props.label}</Text>
          <OrientationWheel yaw={yaw()} disabled={!enabled()} t={props.t} onChange={(angle) => yaw.set(angle)} />
          <Text class="self-center font-medium text-foreground" accessibilityLiveRegion="polite">
            {direction() ? props.t(`tracker-rotation-${direction()?.id}`) : yaw() === null ? props.t("calibration-mounting-manual-no_orientation") : props.t("tracker-rotation-custom")}
          </Text>
          <Text class="text-(length:--type-sm) text-muted-foreground">{props.t(props.bindGamepad ? "calibration-mounting-manual-gamepad_hint" : "calibration-mounting-manual-hint")}</Text>
          <Text class="font-medium text-foreground">{props.t("calibration-mounting-manual-custom_yaw")}</Text>
          <NumberInput value={yaw()} min={-180} max={180} step={2} disabled={!enabled()} accessibilityLabel={props.t("calibration-mounting-manual-custom_yaw")} onChange={(event) => yaw.set(event.value)} />
          <View class="gap-1">
            <Checkbox
              testID="mounting-fixed"
              class="self-stretch"
              label={props.t("calibration-mounting-manual-keep")}
              checked={fixed()}
              disabled={!enabled()}
              onChange={(event) => fixed.set(event.checked)}
            />
            <Text class="text-(length:--type-xs) text-muted-foreground">
              {props.t("calibration-mounting-manual-fixed_hint")}
            </Text>
          </View>
          <CalibrationError message={action.error()} />
          <View class="flex-row flex-wrap justify-end gap-2">
            <Button label={props.t("step_mounting-cancel")} disabled={action.busy()} onPress={props.onClose} />
            <Button
              testID="apply-mounting-orientation"
              label={applyLabel()}
              variant="primary"
              busy={action.busy()}
              disabled={!canApply()}
              onPress={() => { void apply(); }}
            />
          </View>
        </View>
      </Scroll>
    </Dialog>
  );
}

/** Edit mountings by tracker key, not by row order or by shared body-part name. */
export function ManualMountingPage(props: ManualMountingPageProps) {
  const { selected: target, select } = createMountingSelection<EditTarget>((active) =>
    active.epoch === props.store.profileEpoch() && !!props.store.tracker(active.tracker)?.assignedBone);
  const t = (key: string) => props.store.t(key);
  const keys = computed(() => props.store.trackerKeys().filter((key) => props.store.tracker(key)?.assignedBone != null));
  props.bindNextEnabled?.(() => !target());

  function trackerLabel(key: TrackerKey | TrackerKeyId) {
    const tracker = props.store.tracker(key);
    const part = tracker?.assignedBone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE";
    const identity = tracker?.identity;
    if (!identity) return t(`body_part-${part}`);
    let name: string;
    if (identity.kind === "Ephemeral") {
      name = identity.name;
    } else {
      const device = identity.hardwareId;
      switch (device.kind) {
        case "Udp":
          name = `${device.deviceMacOrHost} · ${device.sensorIndex}`;
          break;
        case "HidRadio":
          name = device.wirelessAddr.map((octet) => octet.toString(16).padStart(2, "0")).join(":").toUpperCase();
          break;
        case "HidRadioV3":
          name = device.hardwareId.map((octet) => octet.toString(16).padStart(2, "0")).join(":").toUpperCase();
          break;
        case "External":
          name = `ext:${device.scheme}:${device.id}`;
          break;
        case "Driver":
          name = device.hardwareId;
          break;
      }
    }
    return `${t(`body_part-${part}`)} · ${name}`;
  }

  return (
    <CalibrationLayout title={t("onboarding-manual_mounting")} description={t("onboarding-manual_mounting-description")}>
      <Card>
        <If when={keys().length > 0} else={
          <Text class="text-muted-foreground">{t("onboarding-manual_mounting-assign_link-description")}</Text>
        }>
          <If when={!props.onSetMountingYaw}>
            <Text class="text-muted-foreground">{t("calibration-mounting-manual-unavailable")}</Text>
          </If>
          <Each of={keys()}>
            {(key) => (
              <If when={props.store.tracker(key())}>
                {(tracker) => (
                  <Button
                    testID={`manual-mounting-${key()}`}
                    icon="tracker"
                    class="justify-start self-stretch"
                    label={trackerLabel(key())}
                    disabled={!props.onSetMountingYaw}
                    onPress={() => select({ tracker: tracker().key, epoch: props.store.profileEpoch() })}
                  />
                )}
              </If>
            )}
          </Each>
        </If>
      </Card>
      <View class="flex-row flex-wrap gap-2">
        <If when={props.alonePage}>
          <Button variant="ghost" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
        </If>
        <Button label={t("navbar-trackers_assign")} onPress={() => props.router.navigate("/onboarding/trackers-assign")} />
        <If when={!props.bindNextEnabled}>
          <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "onboarding-manual_mounting-next")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
        </If>
      </View>
      <Each of={target() ? [target()!] : []} key={(active) => trackerKeyId(active.tracker)}>
        {(active) => (
          <MountingEditor
            target={active()}
            label={trackerLabel(active().tracker)}
            yaw={props.mountingYawDeg?.(active().tracker)}
            fixed={props.store.tracker(active().tracker)?.mountingFixed === true}
            t={t}
            bindGamepad={props.bindGamepad}
            onApply={props.onSetMountingYaw}
            onClose={() => { if (target() === active()) select(null); }}
          />
        )}
      </Each>
    </CalibrationLayout>
  );
}
