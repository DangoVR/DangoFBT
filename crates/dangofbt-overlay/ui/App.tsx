import { cleanup, gpuView, host, Image, mount, signal, Text, View } from "nsh";
import { Button } from "./src/ui/Button";

interface Control {
  action: string;
  label: string;
}

interface Metric {
  label: string;
  value: string;
}

interface Panel {
  prompt: { title: string; detail: string };
  motion: string | { Height: string } | null;
  buttons: Control[];
  tools: Control[];
  placement: { opacity_percent: number };
  input_hint: string;
  menu: { metrics: Metric[] } | null;
}

const Guide = gpuView("dangofbt/guide", { props: [] });

function Demonstration(props: { motion: NonNullable<Panel["motion"]> }) {
  function image() {
    const motion = props.motion;
    return typeof motion === "string" ? null : `asset:/height/${motion.Height}`;
  }

  return (
    <View class="absolute left-[6px] top-0 w-[266px] h-[360px] overflow-hidden">
      <Each of={typeof props.motion === "string" ? [props.motion] : []} key={(value) => value}>
        {() => (
          <Guide style={{ position: "absolute", left: -47, top: 18, width: 360, height: 360 }} />
        )}
      </Each>
      <If when={image()}>
        {(uri) => <Image src={uri()} class="absolute left-[18px] top-[20px] w-[230px] h-[320px] object-contain" />}
      </If>
      <View class="absolute right-0 top-[46px] bottom-[46px] w-[1px] bg-border" />
    </View>
  );
}

function Metrics(props: { items: Metric[] }) {
  return (
    <View class="absolute left-[42px] right-[42px] top-[117px] h-[103px] flex-row rounded-[11px] bg-primary-foreground">
      <Each of={props.items} key="index">
        {(item, index) => (
          <View class="flex-1 min-w-0 px-[9px] py-[7px]">
            <If when={index() > 0}>
              <View class="absolute left-0 top-[18px] bottom-[18px] w-[1px] bg-border" />
            </If>
            <Text adjustsFontSizeToFit class="flex-1 text-center text-[17px] font-semibold text-foreground" style={{ textAlignVertical: "center" }}>
              {item().label}
            </Text>
            <Text adjustsFontSizeToFit class="flex-1 text-center text-[27px] font-semibold text-primary" style={{ textAlignVertical: "center", fontVariant: ["tabular-nums"] }}>
              {item().value}
            </Text>
          </View>
        )}
      </Each>
    </View>
  );
}

function Controls(props: { items: Control[]; tools: boolean; home: boolean; split: boolean }) {
  return (
    <View
      class="absolute flex-row justify-center"
      style={{
        left: props.tools && props.split ? 298 : 42,
        right: props.tools && props.split ? 32 : 42,
        top: props.tools ? (props.home ? 244 : 20) : (props.home ? 327 : 361),
        height: props.home ? (props.tools ? 62 : 72) : 51,
        gap: props.tools ? (props.home ? 14 : 10) : 16,
      }}
    >
      <Each of={props.items} key={(control) => control.action}>
        {(control, index) => (
          <Button
            label={control().label}
            variant={props.tools ? "tool" : index() === 0 ? "primary" : "secondary"}
            maxWidth={props.home ? 350 : 228}
            onPress={() => host.post("press", control().action)}
          />
        )}
      </Each>
    </View>
  );
}

function PanelView(props: { panel: Panel }) {
  const home = () => props.panel.menu !== null;
  const split = () => props.panel.motion !== null;
  const tools = () => props.panel.tools.length > 0;
  const hint = () => !tools() && !props.panel.buttons.length && props.panel.input_hint;
  const footer = () => props.panel.buttons.length > 0 || !!hint();
  const expanded = () => home() || split() || tools();
  const opacity = () => props.panel.placement.opacity_percent / 100;
  const contrast = () => opacity() < 1 ? "rounded-[10px] bg-scrim" : "";

  function promptBox() {
    if (home()) return { left: 42, right: 42, top: 15, height: 92 };
    if (split() || tools()) {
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
      <If when={props.panel.menu}>
        {(menu) => <Metrics items={menu().metrics} />}
      </If>
      <View
        desktop={{ windowDrag: true }}
        class="absolute right-[160px]"
        style={{
          left: split() ? 298 : 160,
          top: home() ? 15 : expanded() ? 87 : 180,
          height: home() ? 102 : expanded() ? 168 : 140,
        }}
      />
      <If when={tools()}>
        <Controls items={props.panel.tools} tools={true} home={home()} split={split()} />
      </If>
      <If when={props.panel.buttons.length > 0}>
        <Controls items={props.panel.buttons} tools={false} home={home()} split={false} />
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
