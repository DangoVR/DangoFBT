import { Clipboard, cleanup, computed, effect, signal, Text, View } from "nsh";
import type { HidLogCategory, HidLogEntry, HidLogStats } from "./host";
import type { DevToolPanelProps } from "./DevToolsTab";
import { createDevToolsWorkspaceState, typeSmStyle } from "./state";

const categories: readonly HidLogCategory[] = [
  "pose", "info", "status", "registration", "command", "commandAck", "trackerEvent", "firmwareInfo", "ota", "console", "other",
];
const visibleLimit = 64;
const fieldLabel = "text-muted-foreground";

function packetTime(entry: HidLogEntry) {
  return `#${entry.seq}  ${(entry.elapsedUs / 1000).toFixed(3)} ms`;
}

function packetSummary(category: string, trackerSlot: number | null) {
  return trackerSlot === null ? category : `${category} #${trackerSlot}`;
}

function formatPacket(entry: HidLogEntry) {
  const receiver = entry.receiverSerial ?? `#${entry.connectionId}`;
  const summaries = entry.summaries.map(packet => packetSummary(packet.category, packet.trackerSlot)).join(", ");
  const header = `${packetTime(entry)}  ${entry.interface}  ${entry.direction.toUpperCase()}  ${receiver}`;
  return [
    summaries ? `${header}  [${summaries}]` : header,
    ...(entry.error ? [entry.error] : []),
    ...(entry.decoded ?? []),
    `HEX: ${entry.hex}`,
  ].join("\n");
}

export function HidLogPanel(props: Omit<DevToolPanelProps, "pickOpenFile">) {
  const { Badge, Button, Card, IconButton, Input, Select, Switch, Tooltip } = props.ui;
  const state = props.workspaceState ?? createDevToolsWorkspaceState();
  const serial = state.hidSerial;
  const slot = state.hidSlot;
  const category = state.hidCategory;
  const direction = state.hidDirection;
  const paused = state.hidPaused;
  const showHex = state.hidShowHex;
  const clearedSeq = state.hidClearedSeq;
  const categoryTitle = (value: HidLogCategory) => props.t(`devices-dev-hid-cat-${value}`);
  const copyStatus = signal<number | "visible" | "failed" | null>(null);
  const action = signal<"export" | "record" | null>(null);
  const fileError = signal("");
  const queryError = signal("");
  const stats = signal<HidLogStats | null>(null);
  const snapshot = () => props.controller.hidLog();
  const recording = () => snapshot()?.recording ?? false;
  const rows = state.hidRows;
  const afterSeq = state.hidAfterSeq;
  const invalidSlot = computed(() => slot().trim() !== "" && (!/^\d+$/.test(slot().trim()) || Number(slot()) > 255));
  const filter = computed(() => ({
    receiverSerial: serial().trim() || null,
    trackerSlot: slot().trim() ? Number(slot()) : null,
    category: category(),
    direction: direction(),
  }));
  let disposed = false;
  let copyTimer: ReturnType<typeof setTimeout> | null = null;
  let copyRequest = 0;
  cleanup(() => {
    disposed = true;
    if (copyTimer !== null) clearTimeout(copyTimer);
  });

  async function copy(entry?: HidLogEntry) {
    const request = ++copyRequest;
    if (copyTimer !== null) clearTimeout(copyTimer);
    copyStatus.set(null);
    const text = entry ? formatPacket(entry) : rows().map(formatPacket).join("\n\n");
    const result = await Clipboard.writeText(text).catch(() => "failed");
    if (disposed || request !== copyRequest) return;
    if (result === "failed") {
      copyStatus.set("failed");
      return;
    }
    copyStatus.set(entry?.seq ?? "visible");
    copyTimer = setTimeout(() => {
      copyStatus.set(null);
      copyTimer = null;
    }, 1500);
  }

  function resetCursor() {
    afterSeq.set(0);
    queryError.set("");
  }

  function resetFilters() {
    resetCursor();
    serial.set("");
    slot.set("");
    category.set(null);
    direction.set(null);
  }

  function clearList() {
    clearedSeq.set(Math.max(clearedSeq(), snapshot()?.total ?? 0, rows()[0]?.seq ?? 0));
    afterSeq.set(clearedSeq());
    rows.set([]);
  }

  effect(() => {
    if (paused()) return;
    const criteria = filter();
    const floor = clearedSeq();
    const blocked = invalidSlot() || action() === "record";
    let cancelled = false;
    let timer = setTimeout(refresh, 0);
    cleanup(() => {
      cancelled = true;
      clearTimeout(timer);
    });
    async function refresh() {
      if (!afterSeq() && rows().length) rows.set([]);
      if (blocked) return;
      const filtered = criteria.receiverSerial || criteria.trackerSlot !== null || criteria.category || criteria.direction;
      try {
        for (let i = 0; i < 4; i++) {
          const page = await props.controller.queryHidLog({ ...criteria, afterSeq: Math.max(afterSeq(), floor), limit: visibleLimit });
          if (cancelled) return;
          queryError.set("");
          if (!page.entries.length) break;
          const newest = [...page.entries].reverse();
          const previous = rows();
          for (let j = 0; j < previous.length && newest.length < visibleLimit; j++) newest.push(previous[j]!);
          rows.set(newest);
          // Only unfiltered pages can skip ahead by sequence without missing matches.
          const last = newest[0]!.seq;
          afterSeq.set(filtered ? last : Math.max(last, page.total - visibleLimit));
          if (!filtered || page.entries.length < visibleLimit || last >= page.total) break;
        }
      } catch (error) {
        if (cancelled) return;
        queryError.set(error instanceof Error ? error.message : String(error));
      }
      if (!cancelled) timer = setTimeout(refresh, 600);
    }
  });

  async function save(kind: "record" | "export") {
    if (action() || (kind === "record" && !snapshot())) return;
    action.set(kind);
    fileError.set("");
    try {
      if (kind === "record" && recording()) {
        stats.set(null);
        const result = await props.controller.stopHidLogRecording();
        if (disposed) return;
        stats.set(result);
      } else {
        const title = kind === "record" ? props.t("devices-dev-hid-start") : props.t("devices-dev-hid-export");
        const path = await props.pickSaveFile(title, `DangoFBT-${Date.now()}.hidlog`, [{ name: "HID", extensions: ["hidlog"] }]);
        if (!path || disposed) return;
        if (kind === "record") {
          await props.controller.startHidLogRecording(path);
          if (disposed) return;
          stats.set(null);
        } else {
          const result = await props.controller.exportHidLogRecent(path);
          if (!disposed) stats.set(result);
        }
      }
    } catch (error) {
      if (!disposed) fileError.set(error instanceof Error ? error.message : String(error));
    } finally {
      if (!disposed) action.set(null);
    }
  }

  return (
    <View class="min-w-0 gap-4">
      <Card class="min-w-0">
        <View class="flex-row flex-wrap items-center gap-2">
          <Button testID="dev-hid-pause" size="sm" icon={paused() ? "play" : "pause"}
            label={paused() ? props.t("devices-dev-hid-resume") : props.t("devices-dev-hid-pause")}
            onPress={() => paused.set(!paused())} />
          <If when={paused()}><Badge status="info" label={props.t("devices-dev-hid-paused")} /></If>
          <Button testID="dev-hid-clear" size="sm" label={props.t("devices-dev-hid-clear")}
            disabled={!rows().length} onPress={clearList} />
          <Button testID="dev-hid-copy-visible" size="sm" icon={copyStatus() === "visible" ? "check" : "copy"}
            label={copyStatus() === "visible" ? props.t("devices-dev-hid-copied") : props.t("devices-dev-hid-copy-visible")}
            disabled={!rows().length} onPress={() => { void copy(); }} />
          <Button testID="dev-hid-export" size="sm" icon="download" label={props.t("devices-dev-hid-export")}
            busy={action() === "export"} disabled={action() !== null} onPress={() => { void save("export"); }} />
          <Button testID="dev-hid-record" size="sm" variant={recording() ? "destructive" : "primary"} icon={recording() ? undefined : "record"}
            label={recording() ? props.t("devices-dev-hid-stop") : props.t("devices-dev-hid-start")}
            busy={action() === "record"} disabled={action() !== null || !snapshot()} onPress={() => { void save("record"); }} />
          <If when={recording()}><Badge status="info" label={props.t("devices-dev-hid-recording")} /></If>
        </View>
        <If when={copyStatus() === "failed"}>
          <Text accessibilityLiveRegion="polite" class="text-destructive">{props.t("devices-dev-hid-copy-error")}</Text>
        </If>
        <If when={fileError()}><Text accessibilityLiveRegion="polite" class="text-destructive">{fileError()}</Text></If>
        <If when={stats()}>
          {(saved) => <Text accessibilityLiveRegion="polite" class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-saved", {
            records: saved().records, reports: saved().reports, bytes: saved().bytes, dropped: saved().dropped,
          })}</Text>}
        </If>
        <View class="flex-row flex-wrap gap-3">
          <View class="min-w-40 flex-1 gap-1">
            <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-serial")}</Text>
            <Input testID="dev-hid-serial" size="sm" accessibilityLabel={props.t("devices-dev-hid-serial")}
              placeholder={props.t("devices-dev-hid-all")} value={serial()} onChange={({ value }) => { resetCursor(); serial.set(value); }} />
          </View>
          <View class="min-w-28 flex-1 gap-1">
            <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-slot")}</Text>
            <Input testID="dev-hid-slot" size="sm" accessibilityLabel={props.t("devices-dev-hid-slot")}
              accessibilityState={{ invalid: invalidSlot() }} placeholder={props.t("devices-dev-hid-all")}
              value={slot()} onChange={({ value }) => { resetCursor(); slot.set(value); }} />
          </View>
          <View class="min-w-40 flex-1 gap-1">
            <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-category")}</Text>
            <Select testID="dev-hid-category" size="sm" accessibilityLabel={props.t("devices-dev-hid-category")}
              items={[
                { value: "all", title: props.t("devices-dev-hid-all") },
                ...categories.map(value => ({ value, title: categoryTitle(value) })),
              ]}
              value={category() ?? "all"}
              onChange={({ value }) => { resetCursor(); category.set(categories.find(item => item === value) ?? null); }} />
          </View>
          <View class="min-w-28 flex-1 gap-1">
            <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-direction")}</Text>
            <Select testID="dev-hid-direction" size="sm" accessibilityLabel={props.t("devices-dev-hid-direction")}
              items={[
                { value: "all", title: props.t("devices-dev-hid-all") },
                { value: "in", title: props.t("devices-dev-hid-dir-in") },
                { value: "out", title: props.t("devices-dev-hid-dir-out") },
              ]}
              value={direction() ?? "all"} onChange={({ value }) => { resetCursor(); direction.set(value === "in" || value === "out" ? value : null); }} />
          </View>
        </View>
        <If when={invalidSlot()}><Text accessibilityLiveRegion="polite" class="text-destructive">{props.t("devices-dev-hid-slot-error")}</Text></If>
        <If when={queryError()}><Text accessibilityLiveRegion="polite" class="text-destructive">{queryError()}</Text></If>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Switch testID="dev-hid-show-hex" size="sm" label={props.t("devices-dev-hid-show-hex")}
            checked={showHex()} onChange={({ checked }) => showHex.set(checked)} />
          <If when={serial() || slot() || category() || direction()}>
            <Button testID="dev-hid-reset-filters" size="sm" variant="ghost"
              label={props.t("devices-dev-hid-reset-filters")} onPress={resetFilters} />
          </If>
          <If when={snapshot()}>
            {(current) => <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-counts", {
              total: current().total, dropped: current().dropped,
            })}</Text>}
          </If>
        </View>
        <If when={snapshot() && !invalidSlot() && !queryError() && !paused() && !rows().length}>
          <Text class={fieldLabel} style={typeSmStyle()}>{props.t("devices-dev-hid-empty")}</Text>
        </If>
      </Card>
      <View class="min-w-0">
        <Each of={rows()} key={entry => entry.seq}>
          {(entry) => (
            <View class="min-w-0 gap-1 border-t border-border py-2">
              <View class="flex-row items-center gap-2">
                <View class="min-w-0 flex-1 flex-row flex-wrap items-center gap-2">
                  <Text class="font-mono text-muted-foreground" style={typeSmStyle()}>{packetTime(entry())}</Text>
                  <Badge label={entry().interface} />
                  <Badge label={entry().direction === "in" ? props.t("devices-dev-hid-dir-in") : props.t("devices-dev-hid-dir-out")} />
                  <Text class="max-w-full font-mono text-foreground" style={typeSmStyle()}>{entry().receiverSerial ?? `#${entry().connectionId}`}</Text>
                  <Each of={entry().summaries}>
                    {(packet) => <Badge label={packetSummary(categoryTitle(packet().category), packet().trackerSlot)} />}
                  </Each>
                </View>
                <IconButton testID={`dev-hid-copy-${entry().seq}`} variant="ghost" size="sm"
                  icon={copyStatus() === entry().seq ? "check" : "copy"}
                  accessibilityLabel={props.t("devices-dev-hid-copy-packet", { seq: entry().seq })}
                  tooltip={<Tooltip label={props.t("devices-dev-hid-copy-packet", { seq: entry().seq })} />}
                  onPress={() => { void copy(entry()); }} />
              </View>
              <If when={entry().error}>
                {(message) => <Text class="text-destructive" style={typeSmStyle()}>{message()}</Text>}
              </If>
              <View selectable testID={`dev-hid-text-${entry().seq}`} class="min-w-0 gap-1">
                <Each of={entry().decoded ?? []}>
                  {(line) => <Text class="font-mono leading-relaxed text-foreground" style={typeSmStyle()}>{line()}</Text>}
                </Each>
                <If when={showHex() || !entry().decoded?.length}>
                  <Text class="font-mono leading-relaxed text-muted-foreground" style={typeSmStyle()}>{entry().hex}</Text>
                </If>
              </View>
            </View>
          )}
        </Each>
      </View>
    </View>
  );
}
