import { expect, open, test } from "nsh/test";
import { initial, device } from "./fixtures/remoteStatus";
import { forwardedCount, remoteReceiver, type HidForwardStatus } from "../../store/hidForward";

const entry = "./fixtures/remoteReceivers.tsx";

test("HID host validates the port, cancels links and waits for both approvals", async () => {
  const app = await open(entry, {
    width: 870, height: 940, platform: "macos", host: {},
    modules: {
      "nsh/base": { "AlertDialog.show": async () => ({ action: "revoke" }) },
      "nsh": { "Clipboard.writeText": async () => "written" },
    },
  });
  await app.waitFor("id:hid-listen");
  expect(app.accessibility("id:hid-port")?.label).toBe("UDP port");
  await app.clear("id:hid-port");
  await app.type("id:hid-port", "65536");
  expect(app.enabled("id:hid-listen")).toBe(false);
  await app.clear("id:hid-port");
  await app.type("id:hid-port", "21121");
  await app.press("id:hid-listen");
  await app.waitFor("text:UDP 21121");
  await app.waitFor("id:hid-local-addr-192.0.2.3:21121");
  await app.press("id:hid-local-addr-100.64.0.9:21121");
  await app.press("id:hid-copy");
  await app.waitFor("id:hid-cancel-link");
  await app.waitFor("text:createLink:100.64.0.9:21121");
  await app.press("id:hid-cancel-link");
  await app.waitUntil(() => !app.shows("id:hid-cancel-link"));
  await app.press("id:hid-copy");
  await app.waitFor("id:hid-cancel-link");
  await app.host.send("expired", true);
  expect(app.shows("id:hid-cancel-link")).toBe(false);
  await app.host.send("pending", true);
  await app.waitFor("text:08AF5612");
  await app.press("id:hid-approve-test");
  await app.waitFor("text:Waiting for the other device…");
  expect(app.shows("id:hid-approve-test")).toBe(false);
  await app.host.send("paired", true);
  await app.waitFor("text:Network loss 1.6%");
  expect(app.shows("text:Radio loss 0.4%")).toBe(true);
  expect(app.shows("text:RTT 2.2 ms")).toBe(true);
  expect(app.shows("text:Redundancy Copy-1")).toBe(true);
  await app.press("id:hid-redundancy");
  await app.waitFor("text:Force Copy-2");
  await app.press("text:Force Copy-2");
  await app.waitFor("text:redundancy:copy2");
  await app.waitFor("text:Redundancy Copy-2");
  await app.press("id:hid-redundancy");
  await app.waitFor("text:Off");
  await app.press("text:Off");
  await app.waitFor("text:redundancy:off");
  await app.waitFor("text:Redundancy Off");
  await app.press("id:hid-forget-fixture");
  await app.waitUntil(() => !app.shows("id:hid-forget-fixture"));
  await app.press("id:hid-stop");
  await app.waitFor("id:hid-listen");
});

test("HID relay gates local network access and supports discovery, rejection and manual entry", async () => {
  const app = await open(entry, { width: 390, height: 875, platform: "android", host: { params: { denied: true, light: true } } });
  await app.waitFor("id:hid-permission");
  expect(app.shows("id:hid-listen")).toBe(false);
  await app.press("id:hid-permission");
  await app.waitFor("id:hid-battery-opt");
  expect(app.shows("text:Optimized")).toBe(true);
  await app.press("id:hid-battery-opt");
  await app.waitFor("text:Unrestricted");
  expect(app.shows("id:hid-battery-opt")).toBe(false);
  await app.press("role:tab[Forward]");
  await app.waitFor("id:hid-target");
  await app.type("id:hid-target", "192.0.2.");
  await app.press("id:hid-keep-awake");
  await app.waitFor("text:keepAwake");
  await app.press("id:hid-browse");
  await app.waitFor("id:hid-discovered-fixture");
  expect(app.value("id:hid-target")).toBe("192.0.2.");
  expect(app.shows("id:hid-approve-test")).toBe(false);
  await app.press("id:hid-discovered-fixture");
  await app.waitFor("text:192.0.2.42:21120");
  await app.host.send("pending", true);
  await app.press("id:hid-reject-test");
  await app.waitUntil(() => !app.shows("id:hid-sas"));
  await app.press("id:hid-stop");
  await app.waitFor("id:hid-target");
  await app.clear("id:hid-target");
  await app.type("id:hid-target", "bad");
  await app.press("id:hid-connect");
  await app.waitFor("text:Enter a valid host address and port or a pairing link.");
  await app.clear("id:hid-target");
  await app.type("id:hid-target", "[2001:db8::1]:21120");
  await app.press("id:hid-connect");
  await app.waitFor("text:[2001:db8::1]:21120");
  await app.host.send("error", "hid-forward-pin-changed");
  await app.waitFor("text:The host identity changed. Verify the device before forgetting its saved identity.");
  await app.host.send("error", "hid-forward-denied");
  await app.waitFor("text:Pairing was rejected or expired. Start again on both devices.");
});

test("HID notification counts only outgoing receivers and badges only incoming ones", () => {
  const status: HidForwardStatus = { ...initial, mode: "relay", devices: [device] };
  expect(forwardedCount(status)).toBe(1);
  expect(remoteReceiver(status, "rx")).toBe(undefined);
  const host = { ...status, mode: "host" } as const;
  expect(forwardedCount(host)).toBe(0);
  expect(remoteReceiver(host, "rx")?.dongleId).toBe("rx");
  expect(remoteReceiver(host, "another")).toBe(undefined);
});
