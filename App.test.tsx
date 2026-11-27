import { open, test } from "nsh/test";
import { NativeI18n, SlimeEngineSession } from "slimevr-native";

test("mounts SlimeVR shell with live in-process Rust engine and Fluent i18n", async () => {
  const locales = NativeI18n.locales();
  if (!locales.includes("en") || !locales.includes("zh-Hans")) {
    throw new Error(`Expected en and zh-Hans locales, got: ${locales.join(", ")}`);
  }
  const session = new SlimeEngineSession();
  if (!session.isAttached) {
    session.dispose();
    throw new Error("Expected SlimeEngineSession to attach to the in-process RunningServer");
  }
  const receipt = (await session.dispatchCommand({
    kind: "SetPauseTracking",
    paused: true,
  })) as { kind: string; acceptedRev?: number };
  if (receipt.kind !== "Applied" && receipt.kind !== "Unchanged") {
    session.dispose();
    throw new Error(`Unexpected command receipt: ${JSON.stringify(receipt)}`);
  }
  await session.dispatchCommand({ kind: "SetPauseTracking", paused: false });
  session.dispose();

  const app = await open("./App.tsx");
  await app.waitFor("main-layout");
});
