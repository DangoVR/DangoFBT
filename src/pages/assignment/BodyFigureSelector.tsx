import { cleanup, computed, Image, signal, Text, View, type ViewRef } from "nsh";
import type { Bone, Translate } from "../../store";
import { Button, Icon, Switch, Tabs } from "../../ui";
import { bodyRegions, boneLabel, boneSide, figures, type FigureTab, type Region, type Side } from "./bodyFigures";

interface BodyFigureSelectorProps {
  t: Translate;
  tName?: (bone: Bone) => string | undefined;
  selected?: Bone | null;
  disabled?: boolean;
  wide?: boolean;
  mirror: boolean;
  onMirrorChange: (event: { mirror: boolean }) => void;
  onSelect: (event: { bone: Bone }) => void;
  registerDropTarget?: (bone: Bone, target: ViewRef) => () => void;
}

interface PartButtonProps extends BodyFigureSelectorProps {
  bone: Bone;
  dot?: boolean;
}

const partTabs: readonly FigureTab[] = ["body", "fingers", "toes"];
const sides = ["Left", "Right"] as const;

function PartButton(props: PartButtonProps) {
  const name = computed(() => props.tName?.(props.bone));
  const label = computed(() => boneLabel(props.t, props.bone));
  const side = computed(() => boneSide(props.bone));
  const selected = () => props.selected === props.bone;
  let unregister: (() => void) | undefined;
  cleanup(() => unregister?.());
  return (
    <View class={props.dot ? "h-full w-full" : undefined} ref={(ref) => {
      unregister?.();
      unregister = ref ? props.registerDropTarget?.(props.bone, ref) : undefined;
    }}>
      <Button
        onPress={() => props.onSelect({ bone: props.bone })}
        accessibilityLabel={name() ? `${label()}: ${name()}` : label()}
        selected={selected()}
        variant={selected() ? "primary" : props.dot ? "ghost" : "secondary"}
        size="sm"
        disabled={props.disabled}
        class={props.dot ? "h-full w-full min-h-0 min-w-0 gap-0 p-0 pointer-coarse:min-h-0 pointer-coarse:min-w-0" : "w-full justify-start"}
      >
        <View class="size-2.5 shrink-0 rounded-full" classList={{
          "bg-assign-left": side() === "Left", "bg-assign-right": side() === "Right",
          "bg-muted-foreground": !side() && !name(), "bg-success": !side() && !!name(),
        }} />
        <If when={!props.dot}>
          <View class="flex-1 min-w-0 gap-1">
            <Text>{label()}</Text>
            <If when={name()}>{(tracker) => <Text class={selected() ? "text-primary-foreground" : "text-muted-foreground"}>{tracker()}</Text>}</If>
          </View>
        </If>
        <If when={name()}><Icon name="check" size={12} tone={selected() ? "primary-foreground" : "success"} /></If>
      </Button>
    </View>
  );
}

function RegionList(props: BodyFigureSelectorProps & { regions: readonly Region[] }) {
  return (
    <View class="gap-3">
      <Each of={props.regions} key={(region) => region.id}>
        {(region) => (
          <View class="gap-1">
            <View class="flex-row items-center gap-2">
              <If when={region().side}>
                <View class={region().side === "Left" ? "size-2 rounded-full bg-assign-left" : "size-2 rounded-full bg-assign-right"} />
                <Text class="font-medium text-foreground">{props.t(`onboarding-assign_trackers-side-${region().side?.toLowerCase()}`)}</Text>
              </If>
              <Text role="header" class="font-semibold text-foreground">{props.t(region().label)}</Text>
            </View>
            <Each of={region().points} key={(point) => point.bone}>
              {(point) => <PartButton {...props} bone={point().bone} />}
            </Each>
          </View>
        )}
      </Each>
    </View>
  );
}

function Figure(props: BodyFigureSelectorProps & { tab: FigureTab; side: Side }) {
  const figure = () => figures[props.tab];
  const flip = () => props.tab === "body" ? props.mirror : props.side === "Left";
  const hotspots = computed(() => {
    const groups = props.tab === "body" ? figures.body.regions : figures[props.tab].regions[props.side];
    return groups.flatMap((region) => region.points);
  });
  return (
    <View class="self-center shrink-0" style={{ width: figure().width, height: figure().height }}>
      <Image
        src={figure().src}
        accessible={false}
        class="absolute inset-0 w-full h-full pointer-events-none object-fill"
        style={{ transform: [{ scaleX: flip() ? -1 : 1 }] }}
      />
      <Each of={hotspots()} key={(point) => point.bone}>
        {(point) => (
          <View class="absolute h-3 w-6" style={{ left: (flip() ? figure().width - point().x : point().x) - 12, top: point().y - 6 }}>
            <PartButton {...props} bone={point().bone} dot />
          </View>
        )}
      </Each>
    </View>
  );
}

/** Mirrors the illustration and its hotspots without changing anatomical left or right. */
export function BodyFigureSelector(props: BodyFigureSelectorProps) {
  const tab = signal<FigureTab>("body");
  const side = signal<Side>("Left");
  const near = () => props.mirror ? bodyRegions.left : bodyRegions.right;
  const far = () => props.mirror ? bodyRegions.right : bodyRegions.left;
  const digitRegions = () => tab() === "fingers" ? figures.fingers.regions[side()] : figures.toes.regions[side()];
  return (
    <View class="gap-4">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Tabs
          options={partTabs.map((value) => ({ value, label: props.t(`onboarding-assign_trackers-tab-${value}`) }))}
          value={tab()}
          onChange={(event) => tab.set(event.value)}
        />
        <If when={tab() === "body"} else={
          <Tabs
            options={sides.map((value) => ({ value, label: props.t(`onboarding-assign_trackers-side-${value.toLowerCase()}`) }))}
            value={side()}
            onChange={(event) => side.set(event.value)}
            accessibilityLabel={props.t("onboarding-assign_trackers-side")}
          />
        }>
          <Switch checked={props.mirror} onChange={(event) => props.onMirrorChange({ mirror: event.checked })} label={props.t("onboarding-assign_trackers-mirror")} />
        </If>
      </View>
      <If when={tab() === "body"} else={
        <View class={props.wide ? "flex-row items-start gap-4" : "gap-4"}>
          <Figure {...props} tab={tab()} side={side()} />
          <View class="flex-1"><RegionList {...props} regions={digitRegions()} /></View>
        </View>
      }>
        <View class={props.wide ? "flex-row items-start gap-4" : "gap-4"}>
          <If when={props.wide}>
            <View class="min-w-0 flex-1"><RegionList {...props} regions={near()} /></View>
          </If>
          <View class="gap-4">
            <Figure {...props} tab="body" side={side()} />
            <RegionList {...props} regions={bodyRegions.center} />
          </View>
          <View class="min-w-0 flex-1"><RegionList {...props} regions={far()} /></View>
          <If when={!props.wide}><RegionList {...props} regions={near()} /></If>
        </View>
      </If>
    </View>
  );
}
