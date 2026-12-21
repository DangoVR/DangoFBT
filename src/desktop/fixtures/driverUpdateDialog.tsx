import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { DriverUpdateDialog } from "../DriverUpdateDialog";

interface FixtureParams {
  locale?: string;
  checkResponses?: string[];
  checkError?: string;
  withIgnore?: boolean;
  ignoreError?: string;
}

const params = (host.params ?? {}) as FixtureParams;
const locale = params.locale ?? "en";
const queue = [...(params.checkResponses ?? ["missing"])];
const checkCalls = signal(0);
const ignoreCalls = signal(0);
const steamvrExitSeq = signal(0);
host.on("steamvrExit", () => {
  steamvrExitSeq.update((seq) => seq + 1);
});

const t = (key: string) => NativeI18n.format(locale, key);

const check = async (): Promise<string> => {
  checkCalls.update((count) => count + 1);
  if (params.checkError) {
    throw new Error(params.checkError);
  }
  if (queue.length > 1) {
    return queue.shift() ?? "";
  }
  return queue[0] ?? "";
};

const ignore = params.withIgnore === false
  ? undefined
  : async () => {
    ignoreCalls.update((count) => count + 1);
    if (params.ignoreError) {
      throw new Error(params.ignoreError);
    }
    return "";
  };

mount(() => (
  <Window id="main" title="Driver update dialog fixture">
    <View testID="driver-update-fixture" class="flex-1 gap-2 bg-background p-4">
      <View testID="check-calls">
        <Text>{String(checkCalls())}</Text>
      </View>
      <View testID="ignore-calls">
        <Text>{String(ignoreCalls())}</Text>
      </View>
      <DriverUpdateDialog t={t} check={check} ignore={ignore} steamvrExitSeq={() => steamvrExitSeq()} />
    </View>
  </Window>
));
