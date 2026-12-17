import { computed, signal, Text, View, type ViewRef } from "nsh";
import type { Translate } from "../../store";
import { Button, Popover, Tooltip } from "../../ui";

export interface MotionMarker {
  ms: number;
  label: string;
  kind?: string;
}

interface MarkerProps {
  markers: readonly MotionMarker[];
  position: number;
  duration: number;
  clock: (ms: number) => string;
  t: Translate;
  busy: boolean;
  onSeek: (ms: number) => void;
}

interface Group {
  first: number;
  end: number;
  left: number;
  pin: number;
  calibration: boolean;
}

const inset = 8;
const target = 28;
const pageSize = 5;

function groupMarkers(markers: readonly MotionMarker[], duration: number, width: number) {
  const groups: Group[] = [];
  if (!width) return groups;
  for (let i = 0; i < markers.length; i++) {
    const marker = markers[i];
    const x = inset + (duration ? marker.ms / duration : 0) * (width - 2 * inset);
    // Clamp the hit box at the ends, not the pin aligned with the slider thumb.
    const left = Math.max(0, Math.min(width - target, x - target / 2));
    const previous = groups[groups.length - 1];
    if (previous && left < previous.left + target) {
      previous.end = i + 1;
      previous.calibration ||= !!marker.kind;
    } else {
      groups.push({ first: i, end: i + 1, left, pin: x - left, calibration: !!marker.kind });
    }
  }
  return groups;
}

export function MotionMarkers(props: MarkerProps) {
  const width = signal(0);
  const groups = computed(() => groupMarkers(props.markers, props.duration, width()));
  const title = (marker: MotionMarker) => marker.kind ? props.t(marker.kind) : marker.label;
  const label = (marker: MotionMarker) => `${props.clock(marker.ms)} ${title(marker)}`;
  const preview = signal<Group | null>(null);
  const selected = signal<number | null>(null);
  const detail = computed(() => {
    const group = preview();
    const index = selected();
    // Closing the chooser returns focus to the group, not necessarily its first operation.
    if (index != null && (!group || (group.first <= index && index < group.end))) {
      const marker = props.markers[index];
      if (marker?.ms === props.position) return marker;
    }
    return group ? props.markers[group.first] : null;
  });

  function jump(index: number) {
    selected.set(index);
    props.onSeek(props.markers[index].ms);
  }

  return (
    <>
      <View class="flex-row items-center gap-2">
        <Text testID="motion-time" style={{ writingDirection: "ltr" }} class="font-medium tabular-nums">{props.clock(props.position)} / {props.clock(props.duration)}</Text>
        <Text testID="motion-marker-detail" style={{ numberOfLines: 1 }}
          class={`flex-1 text-end text-(length:--type-xs) ${detail() ? "text-primary" : "text-muted-foreground"}`}>
          {detail() ? label(detail()!) : props.t("motion-offline")}
        </Text>
      </View>
      <View testID="motion-markers" style={{ height: props.markers.length ? target : 0 }} onLayout={({ bounds }) => width.set(bounds.size.width)}>
        <Each of={groups()} key={(group) => `${group.first}:${group.end}`}>
          {(group) => {
            const first = () => props.markers[group().first];
            const multiple = () => group().end > group().first + 1;
            const open = signal(false);
            const page = signal(0);
            const start = () => group().first + page() * pageSize;
            const pages = () => Math.ceil((group().end - group().first) / pageSize);
            let choice: ViewRef | undefined;
            const trigger = () => (
              <Button testID={`motion-marker-${group().first}`} size="sm" variant="ghost" class="p-0"
                style={{ width: target, height: target }} disabled={props.busy}
                hasPopup={multiple()} expanded={open()} selected={open()}
                accessibilityLabel={label(first())}
                onMouseEnter={() => preview.set(group())} onMouseLeave={() => preview.set(null)}
                onFocusIn={() => preview.set(group())} onFocusOut={() => preview.set(null)}
                onPress={multiple() ? undefined : () => jump(group().first)}>
                <View class="absolute bottom-0 items-center" style={{ left: group().pin - 5, width: 10 }}>
                  <View class={group().calibration ? "size-2.5 rounded-sm bg-primary" : "size-2 rounded-full bg-foreground"} />
                  <View class={group().calibration ? "w-0.5 h-2.5 bg-primary" : "w-0.5 h-2 bg-foreground"} />
                </View>
                <If when={multiple()}>
                  <View class="absolute bottom-0 w-0.5 h-3 bg-muted-foreground" style={{ left: group().pin + (group().pin > target / 2 ? -8 : 6) }} />
                </If>
              </Button>
            );
            return (
              <View class="absolute top-0" style={{ left: group().left }}>
                <If when={multiple()} else={trigger()}>
                  <Popover trigger={trigger()} open={open()} popupClass="w-72 gap-1 p-1" onOpen={() => choice?.focus()}
                    onOpenChange={({ open: next }) => {
                      if (next) {
                        page.set(0);
                        jump(group().first);
                      }
                      open.set(next);
                    }}>
                    <If when={open()}>
                      <Each of={props.markers.slice(start(), Math.min(start() + pageSize, group().end))}>
                        {(marker, index) => (
                          <Button testID={`motion-marker-choice-${start() + index()}`} size="sm" variant="ghost" class="justify-start"
                            ref={(node) => { if (index() === 0) choice = node; }} disabled={props.busy}
                            accessibilityLabel={label(marker())} tooltip={<Tooltip label={label(marker())} />}
                            onPress={() => { jump(start() + index()); open.set(false); }}>
                            <Text class="tabular-nums text-primary" style={{ writingDirection: "ltr" }}>{props.clock(marker().ms)}</Text>
                            <Text class="min-w-0 shrink" style={{ numberOfLines: 1 }}>{title(marker())}</Text>
                          </Button>
                        )}
                      </Each>
                      <If when={pages() > 1}>
                        <View class="flex-row items-center justify-between gap-1">
                          <Button testID="motion-marker-previous" size="sm" label={props.t("overlay-previous")} disabled={!page()} onPress={() => page.set(page() - 1)} />
                          <Text class="tabular-nums">{page() + 1} / {pages()}</Text>
                          <Button testID="motion-marker-next" size="sm" label={props.t("overlay-next")} disabled={page() + 1 >= pages()} onPress={() => page.set(page() + 1)} />
                        </View>
                      </If>
                    </If>
                  </Popover>
                </If>
              </View>
            );
          }}
        </Each>
      </View>
    </>
  );
}
