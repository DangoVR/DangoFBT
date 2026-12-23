import { cleanup, effect, gpuView, host, Image, mount, signal, Text, View } from "nsh";
import { Button } from "./src/ui/Button";

interface Control {
  action: string;
  label: string;
}

interface Panel {
  prompt: { title: string; detail: string };
  motion: string | { Height: string } | null;
  buttons: Control[];
  tools: Control[];
  placement: { opacity_percent: number };
  input_hint: string;
}

const Guide = gpuView("dangofbt/guide", { props: [] });

function Demonstration(props: { motion: NonNullable<Panel["motion"]> }) {
  function image() {
    const motion = props.motion;
    return typeof motion === "string" ? null : `asset:/height/${motion.Height}`;
  }

  return (
    <View class="absolute left-[6px] top-0 w-[266px] h-[360px] overflow-hidden">
      <If when={image()}>
        {(uri) => <Image src={uri()} class="absolute left-[18px] top-[20px] w-[230px] h-[320px] object-contain" />}
      </If>
      <View class="absolute right-0 top-[46px] bottom-[46px] w-[1px] bg-border" />
    </View>
  );
}

function Controls(props: { items: Control[]; tools: boolean; split: boolean }) {
  return (
    <View
      class="absolute flex-row justify-center"
      style={{
        left: props.tools && props.split ? 298 : 42,
        right: props.tools && props.split ? 32 : 42,
        top: props.tools ? 20 : 361,
        height: 51,
        gap: props.tools ? 10 : 16,
      }}
    >
      <Each of={props.items} key={(control) => control.action}>
        {(control, index) => (
          <Button
            label={control().label}
            variant={props.tools ? "tool" : index() === 0 ? "primary" : "secondary"}
            onPress={() => host.post("press", control().action)}
          />
        )}
      </Each>
    </View>
  );
}

function PanelView(props: { panel: Panel }) {
  const showGuide = () => typeof props.panel.motion === "string";
  const keepGuide = signal(showGuide());
  effect(() => {
    if (showGuide()) {
      keepGuide.set(true);
    }
  });
  const split = () => props.panel.motion !== null;
  const tools = () => props.panel.tools.length > 0;
  const hint = () => !tools() && !props.panel.buttons.length && props.panel.input_hint;
  const footer = () => props.panel.buttons.length > 0 || !!hint();
  const expanded = () => split() || tools();
  const opacity = () => props.panel.placement.opacity_percent / 100;
  const contrast = () => opacity() < 1 ? "rounded-[10px] bg-scrim" : "";

  function promptBox() {
    if (expanded()) {
      const top = tools() ? 87 : 34;
      const end = !tools() ? 326 : footer() ? 343 : 406;
      return { left: split() ? 298 : 42, right: split() ? 32 : 42, top, height: end - top };
    }
    return footer()
      ? { left: 124, right: 124, bottom: 87, minHeight: 141, maxHeight: 319 }
      : { left: 124, right: 124, bottom: 24, minHeight: 202, maxHeight: 382 };
  }

  return (
    <View class="flex-1">
      <If when={expanded()}>
        <View class="absolute left-[6px] right-[6px] top-[5px] bottom-[5px] rounded-[18px] bg-background" style={{ opacity: 0.94 * opacity() }} />
      </If>
      <If when={keepGuide()}>
        <View
          class="absolute overflow-hidden"
          style={showGuide()
            ? { left: 6, top: 0, width: 266, height: 360 }
            : { left: 0, top: 18, width: 1, height: 1 }}
        >
          <Guide
            style={{
              position: "absolute",
              left: showGuide() ? -47 : 0,
              top: showGuide() ? 18 : 0,
              width: 360,
              height: 360,
            }}
          />
        </View>
      </If>
      <If when={props.panel.motion}>
        {(motion) => <Demonstration motion={motion()} />}
      </If>
      <View class="absolute justify-center" style={promptBox()}>
        <If when={!expanded() && footer()}>
          <View class="absolute rounded-[18px] bg-background" style={{ top: -17, bottom: -82, left: -118, right: -118, opacity: 0.94 * opacity() }} />
        </If>
        <View class="shrink min-h-0">
          <If when={!expanded() && !footer()}>
            <View class="absolute rounded-[16px] bg-background" style={{ top: -16, bottom: -16, left: -16, right: -16, opacity: 0.94 * opacity() }} />
          </If>
          <Text
            adjustsFontSizeToFit
            minimumFontScale={0.4}
            class={`shrink min-h-0 text-center text-[24px] text-foreground ${contrast()}`}
            style={{ writingDirection: /[\u0590-\u06ff\u200f]/.test(props.panel.prompt.title + props.panel.prompt.detail) ? "rtl" : "auto" }}
          >
            <Text class="text-[32px] font-semibold text-primary">{props.panel.prompt.title}</Text>
            {props.panel.prompt.detail ? `\n${props.panel.prompt.detail}` : ""}
          </Text>
        </View>
      </View>
      <View
        desktop={{ windowDrag: true }}
        class="absolute right-[160px]"
        style={{
          left: split() ? 298 : 160,
          top: expanded() ? 87 : 180,
          height: expanded() ? 168 : 140,
        }}
      />
      <If when={tools()}>
        <Controls items={props.panel.tools} tools={true} split={split()} />
      </If>
      <If when={props.panel.buttons.length > 0}>
        <Controls items={props.panel.buttons} tools={false} split={false} />
      </If>
      <If when={hint()}>
        <Text
          adjustsFontSizeToFit
          class={`absolute left-[42px] right-[42px] top-[361px] h-[51px] text-center text-[17px] font-semibold text-foreground ${contrast()}`}
          style={{ textAlignVertical: "center" }}
        >
          {props.panel.input_hint}
        </Text>
      </If>
    </View>
  );
}

function App() {
  const panel = signal<Panel>();
  cleanup(host.on<Panel>("panel", (next) => panel.set(next)));
  return (
    <View class="flex-1">
      <If when={panel()}>{(current) => <PanelView panel={current()} />}</If>
    </View>
  );
}

mount(App);
