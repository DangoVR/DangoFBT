import {
  cleanup,
  host,
  mount,
  nativeModule,
  signal,
  Text,
  View,
  type StyleProp,
  type ViewStyle,
} from "nsh";
import { Window } from "nsh/desktop";
import type * as Test from "nsh/test";
import type { CalibrationCoverageEvent, CalibrationGuideConfig } from "../components/Viewport3D";
import type { CalibrationViewportRenderProps } from "../pages/devices/SensorCalibrationGuides";
import { applyDangoFbtTheme } from "../themes/presets";
import {
  Accordion,
  AccordionItem,
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Checkbox,
  Collapsible,
  Dialog,
  Icon,
  IconButton,
  Input,
  MarkdownText,
  NumberInput,
  Popover,
  Progress,
  RadioGroup,
  Select,
  Sheet,
  Slider,
  StatusDot,
  Switch,
  Tabs,
  Toggle,
  Tooltip,
  type IconName,
} from "../ui";
import type {
  CalibrationPreview3DProps as SdkCalibrationPreview3DProps,
  CalibrationPreviewCoverageEvent as SdkCalibrationPreviewCoverageEvent,
  DangoFbtPluginUi,
  PluginUiCardTitleProps,
  PluginUiIconName,
  PluginUiSelectProps,
} from "../../sdk/dango-plugin-ui";
import {
  createPluginUiHost,
  type CalibrationPreview3DProps,
  type CalibrationPreviewAxis,
  type CalibrationPreviewCoverageEvent,
  type CalibrationPreviewMode,
  type PluginUiKit,
} from "./pluginUi";

// Compile-time drift guards: `PluginUiKit` and `sdk/dango-plugin-ui.d.ts` must stay
// mutually assignable, icon names must match `src/ui/Icon.tsx` exactly, and
// `CalibrationPreview3DProps` must map cleanly to `Viewport3D` / `SensorCalibrationGuides`.
const _assertHostToSdk = (ui: PluginUiKit): DangoFbtPluginUi => ui;
const _assertSdkToHost = (ui: DangoFbtPluginUi): PluginUiKit => ui;
const _assertCoverageToViewport = (
  ev: CalibrationPreviewCoverageEvent,
): CalibrationCoverageEvent => ev;
const _assertViewportToCoverage = (
  ev: CalibrationCoverageEvent,
): SdkCalibrationPreviewCoverageEvent => ev;
const _assertPreviewToGuide = (props: SdkCalibrationPreview3DProps): CalibrationGuideConfig => ({
  mode: props.mode,
  sessionKey: props.sessionKey,
  axis: props.axis,
  targetTurns: props.targetTurns,
  firmwareCompletedCount: props.firmwareCompletedCount,
  active: props.active,
  resetToken: props.resetToken,
});
const _assertPreviewToViewportProps = (
  props: CalibrationPreview3DProps,
): CalibrationViewportRenderProps => ({
  scene: "imu",
  trackerKey: props.trackerKey,
  calibrationGuide: _assertPreviewToGuide(props),
  resetCamera: props.resetCamera ?? 0,
  onCalibrationCoverage: props.onCalibrationCoverage ?? (() => {}),
  t: (key) => key,
  class: props.class ?? "",
});
type _ExactIconNames = [IconName] extends [PluginUiIconName]
  ? [PluginUiIconName] extends [IconName]
    ? true
    : never
  : never;
type _ExactCardTitlePropKeys = [keyof Parameters<PluginUiKit["CardTitle"]>[0]] extends [
  keyof PluginUiCardTitleProps,
]
  ? [keyof PluginUiCardTitleProps] extends [keyof Parameters<PluginUiKit["CardTitle"]>[0]]
    ? "role" extends keyof PluginUiCardTitleProps
      ? never
      : true
    : never
  : never;
type _ExactSelectPropKeys = [keyof Parameters<PluginUiKit["Select"]>[0]] extends [
  keyof PluginUiSelectProps,
]
  ? [keyof PluginUiSelectProps] extends [keyof Parameters<PluginUiKit["Select"]>[0]]
    ? "margin" extends keyof PluginUiSelectProps
      ? never
      : true
    : never
  : never;
const _assertExactIconNames: _ExactIconNames = true;
const _assertExactCardTitlePropKeys: _ExactCardTitlePropKeys = true;
const _assertExactSelectPropKeys: _ExactSelectPropKeys = true;
void _assertHostToSdk;
void _assertSdkToHost;
void _assertCoverageToViewport;
void _assertViewportToCoverage;
void _assertPreviewToGuide;
void _assertPreviewToViewportProps;
void _assertExactIconNames;
void _assertExactCardTitlePropKeys;
void _assertExactSelectPropKeys;

function InjectedPreviewStub(props: CalibrationPreview3DProps) {
  cleanup(
    host.on<CalibrationPreviewCoverageEvent>("emitCoverage", (event) => {
      props.onCalibrationCoverage?.(event);
    }),
  );
  return (
    <View testID="injected-cal-preview" style={{ height: props.height ?? 256 }}>
      <Text testID="injected-cal-summary">
        {`${props.trackerKey}|${props.mode}|${props.axis ?? ""}|${props.targetTurns ?? ""}|${props.active ? "active" : "idle"}|${props.height ?? ""}`}
      </Text>
    </View>
  );
}

function PluginUiFixture() {
  applyDangoFbtTheme("dango-dark");
  const withPreviewRenderer = Boolean(host.params.withPreviewRenderer);
  const ui = createPluginUiHost(
    withPreviewRenderer
      ? { renderCalibrationPreview3D: (props) => <InjectedPreviewStub {...props} /> }
      : undefined,
  );

  const clicks = signal(0);
  const switchOn = signal(false);
  const checked = signal(false);
  const alertResult = signal("none");
  const mode = signal<CalibrationPreviewMode>("accel18");
  const axis = signal<CalibrationPreviewAxis | undefined>(undefined);
  const active = signal(false);
  const previewHeight = signal<number | undefined>(180);
  const previewClass = signal<string | undefined>(undefined);
  const previewStyle = signal<StyleProp<ViewStyle> | undefined>(undefined);
  const previewTestId = signal<string | undefined>("cal-preview");
  const previewAccessibilityLabel = signal<string | undefined>("Calibration preview");
  const coverageText = signal("none");

  cleanup(
    host.on<{
      mode?: CalibrationPreviewMode;
      axis?: CalibrationPreviewAxis;
      active?: boolean;
      height?: number | null;
      class?: string | null;
      style?: ViewStyle | null;
      testID?: string | null;
      accessibilityLabel?: string | null;
    }>(
      "updatePreview",
      (patch) => {
        if (patch.mode !== undefined) mode.set(patch.mode);
        if (patch.axis !== undefined) axis.set(patch.axis);
        if (patch.active !== undefined) active.set(patch.active);
        if (patch.height !== undefined) previewHeight.set(patch.height ?? undefined);
        if (patch.class !== undefined) previewClass.set(patch.class ?? undefined);
        if (patch.style !== undefined) previewStyle.set(patch.style ?? undefined);
        if (patch.testID !== undefined) previewTestId.set(patch.testID ?? undefined);
        if (patch.accessibilityLabel !== undefined) {
          previewAccessibilityLabel.set(patch.accessibilityLabel ?? undefined);
        }
      },
    ),
  );

  return (
    <View class="flex-1 gap-3 bg-background p-4">
      <ui.Card testID="ui-card">
        <ui.CardHeader>
          <ui.CardTitle testID="ui-card-title">Plugin Card Title</ui.CardTitle>
          <ui.CardDescription>Plugin Card Description</ui.CardDescription>
        </ui.CardHeader>
        <ui.CardContent>
          <View class="flex-row items-center gap-2">
            <ui.Badge testID="ui-badge" status="ok" label="Ready" />
            <ui.StatusDot status="info" accessibilityLabel="Info status" />
          </View>
          <ui.Button
            testID="ui-button"
            variant="primary"
            label={`Clicks: ${clicks()}`}
            onPress={() => clicks.update((count) => count + 1)}
          />
          <ui.Switch
            testID="ui-switch"
            label="Enable feature"
            checked={switchOn()}
            onChange={(event) => switchOn.set(event.checked)}
          />
          <ui.Checkbox
            testID="ui-checkbox"
            label="Confirm option"
            checked={checked()}
            onChange={(event) => checked.set(event.checked)}
          />
          <ui.Button
            testID="ui-alert-trigger"
            label="Show alert"
            onPress={() => {
              void ui.AlertDialog.show({
                title: "Confirm",
                actions: [{ id: "confirm", label: "Confirm" }],
              }).then((result) => alertResult.set(result.action ?? "dismissed"));
            }}
          />
          <ui.Progress value={50} accessibilityLabel="Half complete" />
          <ui.MarkdownText content="Host **themed** copy" />
          <Text testID="ui-state-summary">
            {`clicks=${clicks()}|switch=${switchOn()}|checkbox=${checked()}|alert=${alertResult()}|coverage=${coverageText()}`}
          </Text>
        </ui.CardContent>
        <ui.CardFooter>
          <Text>Footer</Text>
        </ui.CardFooter>
      </ui.Card>

      <ui.CalibrationPreview3D
        testID={previewTestId()}
        accessibilityLabel={previewAccessibilityLabel()}
        class={previewClass()}
        style={previewStyle()}
        trackerKey="1:0"
        mode={mode()}
        axis={axis()}
        targetTurns={10}
        active={active()}
        height={previewHeight()}
        onCalibrationCoverage={(event) =>
          coverageText.set(`${event.mode}:${event.covered}/${event.total}`)
        }
      />
    </View>
  );
}

// This file serves as both the test runner and the headless app fixture entry.
if (host.params.pluginUiFixture) {
  mount(() => (
    <Window id="main" title="Plugin UI Fixture">
      <PluginUiFixture />
    </Window>
  ));
} else {
  const { expect, open, test } = nativeModule<typeof Test>("nsh/test");

  test("createPluginUiHost freezes the kit and every exported function without mutating host components", () => {
    const ui = createPluginUiHost();

    expect(Object.isFrozen(ui)).toBe(true);
    expect(Object.isFrozen(ui.AlertDialog)).toBe(true);
    expect(() => {
      (ui as unknown as Record<string, unknown>).Button = () => null;
    }).toThrow(TypeError);
    expect(() => {
      (ui.AlertDialog as unknown as Record<string, unknown>).show = () => null;
    }).toThrow(TypeError);

    const hostComponents = {
      Accordion,
      AccordionItem,
      Badge,
      Button,
      Card,
      CardContent,
      CardDescription,
      CardFooter,
      CardHeader,
      CardTitle,
      Checkbox,
      Collapsible,
      Dialog,
      Icon,
      IconButton,
      Input,
      MarkdownText,
      NumberInput,
      Popover,
      Progress,
      RadioGroup,
      Select,
      Sheet,
      Slider,
      StatusDot,
      Switch,
      Tabs,
      Toggle,
      Tooltip,
    } as const;

    const assertFrozenFn = (fn: unknown) => {
      expect(typeof fn).toBe("function");
      expect(Object.isFrozen(fn)).toBe(true);
      expect(() => {
        (fn as Record<string, unknown>).patched = true;
      }).toThrow(TypeError);
    };

    for (const [name, hostComponent] of Object.entries(hostComponents)) {
      const actual = ui[name as keyof typeof hostComponents];
      assertFrozenFn(actual);
      expect(actual).not.toBe(hostComponent);
      expect(Object.isFrozen(hostComponent)).toBe(false);
    }

    assertFrozenFn(ui.AlertDialog.show);
    assertFrozenFn(ui.CalibrationPreview3D);
    expect(Object.keys(ui).sort()).toEqual(
      [...Object.keys(hostComponents), "AlertDialog", "CalibrationPreview3D"].sort(),
    );
  });

  test("renders themed host components and delegates CalibrationPreview3D reactively", async () => {
    const app = await open("./pluginUi.test.tsx", {
      platform: "linux",
      width: 800,
      height: 1000,
      reducedMotion: true,
      host: { params: { pluginUiFixture: true, withPreviewRenderer: true } },
      modules: {
        "nsh/base": {
          "AlertDialog.show": async () => ({ action: "confirm", value: null }),
        },
      },
    });

    await app.waitFor("Plugin Card Title");
    expect(app.accessibility("id:ui-card-title")?.role).toBe("header");
    expect(app.viewStyle("id:ui-card")?.borderWidths?.[0]).toBe(1);
    expect(app.shows("Plugin Card Description")).toBe(true);
    expect(app.shows("Ready")).toBe(true);
    expect(app.shows("Clicks: 0")).toBe(true);
    expect(app.shows("id:injected-cal-preview")).toBe(true);
    expect(app.shows("1:0|accel18||10|idle|180")).toBe(true);

    await app.press("id:ui-button");
    await app.press("id:ui-switch");
    await app.press("id:ui-checkbox");
    await app.press("id:ui-alert-trigger");
    await app.waitFor("clicks=1|switch=true|checkbox=true|alert=confirm|coverage=none");
    expect(app.shows("Clicks: 1")).toBe(true);
    expect(app.accessibility("id:ui-switch")?.checked).toBe("true");
    expect(app.accessibility("id:ui-checkbox")?.checked).toBe("true");

    await app.host.send("updatePreview", { mode: "gyroAxis", axis: "z", active: true });
    await app.waitFor("1:0|gyroAxis|z|10|active|180");

    await app.host.send("emitCoverage", {
      mode: "gyroAxis",
      covered: 6,
      total: 18,
      turns: 3.5,
      targetTurns: 10,
      rateDps: 90,
    });
    await app.waitFor("clicks=1|switch=true|checkbox=true|alert=confirm|coverage=gyroAxis:6/18");
  });

  test("CalibrationPreview3D fallback placeholder updates height, class, style, testID, and accessibilityLabel reactively", async () => {
    const app = await open("./pluginUi.test.tsx", {
      platform: "linux",
      width: 800,
      height: 1000,
      reducedMotion: true,
      host: { params: { pluginUiFixture: true, withPreviewRenderer: false } },
    });

    await app.waitFor("Plugin Card Title");
    expect(app.shows("id:injected-cal-preview")).toBe(false);
    expect(app.shows("id:cal-preview")).toBe(true);
    expect(app.shows("label:Calibration preview")).toBe(true);
    expect(app.accessibility("id:cal-preview")?.label).toBe("Calibration preview");

    const initialFrame = app.layout("id:cal-preview");
    expect(initialFrame).not.toBeNull();
    expect(initialFrame!.height).toBe(180);
    expect(initialFrame!.width).toBeGreaterThan(0);
    expect(app.viewStyle("id:cal-preview")?.borderWidths?.[0]).toBe(1);
    expect(app.viewStyle("id:cal-preview")?.opacity).toBe(1);

    await app.host.send("updatePreview", {
      height: 240,
      class: "border-2",
      style: { opacity: 0.5 },
      testID: "cal-preview-updated",
      accessibilityLabel: "Updated calibration preview",
    });
    await app.waitFor("id:cal-preview-updated");
    expect(app.shows("id:cal-preview")).toBe(false);
    expect(app.shows("id:cal-preview-updated")).toBe(true);
    expect(app.shows("label:Calibration preview")).toBe(false);
    expect(app.shows("label:Updated calibration preview")).toBe(true);
    expect(app.accessibility("id:cal-preview-updated")?.label).toBe("Updated calibration preview");
    expect(app.layout("id:cal-preview-updated")?.height).toBe(240);
    expect(app.viewStyle("id:cal-preview-updated")?.borderWidths?.[0]).toBe(2);
    expect(app.viewStyle("id:cal-preview-updated")?.opacity).toBe(0.5);

    await app.host.send("updatePreview", {
      height: null,
      class: null,
      style: { opacity: 0.75 },
    });
    await app.waitUntil(() => app.layout("id:cal-preview-updated")?.height === 256);
    expect(app.viewStyle("id:cal-preview-updated")?.borderWidths?.[0]).toBe(1);
    expect(app.viewStyle("id:cal-preview-updated")?.opacity).toBe(0.75);

    await app.press("id:ui-button");
    await app.waitFor("clicks=1|switch=false|checkbox=false|alert=none|coverage=none");
  });
}
