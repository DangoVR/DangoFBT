import { expect, test } from "nsh/test";
import type { Translate } from "../store";
import {
  formatSerialPortLabel,
  serialKindDisplayName,
  shortSerialSuffix,
  type SerialDeviceKind,
} from "./serialDisplay";

test("shortSerialSuffix preserves short serials and slices the last 8 Unicode code points", () => {
  expect(shortSerialSuffix("")).toBe("");
  expect(shortSerialSuffix("   ")).toBe("");
  expect(shortSerialSuffix("AABB1122")).toBe("AABB1122");
  expect(shortSerialSuffix("  0123456789  ")).toBe("0123456789");
  expect(shortSerialSuffix("0123456789A")).toBe("3456789A");
  expect(shortSerialSuffix("DD44EE55FF66")).toBe("EE55FF66");
  expect(shortSerialSuffix("SLIMENRF00123456789")).toBe("23456789");

  // Multi-byte BMP and astral-plane (surrogate pair) characters follow the UTF-8 <=10 byte
  // threshold (matching Rust `trimmed.len() <= 10`) without splitting mid-code-point.
  expect(shortSerialSuffix("设备1234")).toBe("设备1234");
  expect(shortSerialSuffix("设备123456")).toBe("设备123456");
  expect(shortSerialSuffix("设备1234567")).toBe("备1234567");
  expect(shortSerialSuffix("🌟🔥💧⚡🎯🚀")).toBe("🌟🔥💧⚡🎯🚀");
  expect(shortSerialSuffix("序列号1234567890")).toBe("34567890");
  const emojiSuffix = shortSerialSuffix("🌟🔥💧⚡🎯🚀🧩🎵🔧🔬💡");
  expect(emojiSuffix).toBe("⚡🎯🚀🧩🎵🔧🔬💡");
  expect(Array.from(emojiSuffix)).toHaveLength(8);
});

test("serialKindDisplayName covers every SerialDeviceKind with localization and English fallbacks", () => {
  const defaults: ReadonlyArray<readonly [SerialDeviceKind, string]> = [
    ["slimenrf-receiver", "SlimeNRF Receiver"],
    ["slimenrf-tracker", "SlimeNRF Tracker"],
    ["native-nrf", "Native nRF USB"],
    ["esp-bridge", "ESP serial bridge"],
    ["other", "USB Serial"],
  ];

  for (const [kind, expected] of defaults) {
    expect(serialKindDisplayName(kind)).toBe(expected);
  }
  expect(serialKindDisplayName(undefined)).toBe("USB Serial");
  expect(serialKindDisplayName(null)).toBe("USB Serial");
  expect(serialKindDisplayName("unknown-future-kind" as SerialDeviceKind)).toBe("USB Serial");
  expect(serialKindDisplayName("toString" as SerialDeviceKind)).toBe("USB Serial");

  // Pass-through mock translators (returning raw key) or empty strings fall back to English defaults.
  const identityT: Translate = (key) => key;
  const blankT: Translate = () => "   ";
  for (const [kind, expected] of defaults) {
    expect(serialKindDisplayName(kind, identityT)).toBe(expected);
    expect(serialKindDisplayName(kind, blankT)).toBe(expected);
  }

  const zhMap: Record<string, string> = {
    "settings-serial-kind-slimenrf_receiver": "SlimeNRF 接收器",
    "settings-serial-kind-slimenrf_tracker": "SlimeNRF 追踪器",
    "settings-serial-kind-native_nrf": "原生 nRF USB",
    "settings-serial-kind-esp_bridge": "ESP 串口桥接",
    "settings-serial-kind-other": "USB 串口",
  };
  const zhT: Translate = (key) => zhMap[key] ?? key;
  expect(serialKindDisplayName("slimenrf-receiver", zhT)).toBe("SlimeNRF 接收器");
  expect(serialKindDisplayName("slimenrf-tracker", zhT)).toBe("SlimeNRF 追踪器");
  expect(serialKindDisplayName("native-nrf", zhT)).toBe("原生 nRF USB");
  expect(serialKindDisplayName("esp-bridge", zhT)).toBe("ESP 串口桥接");
  expect(serialKindDisplayName("other", zhT)).toBe("USB 串口");
});

test("formatSerialPortLabel formats custom matched names with Unix vs Windows port ordering", () => {
  expect(
    formatSerialPortLabel({
      id: "COM3",
      label: "COM3 — SlimeNRF Receiver (VID:1209 PID:7690)",
      product: "Receiver SK",
      kind: "slimenrf-receiver",
      matchedDongleId: "AABBCC112233",
      matchedName: "Living Room Dongle",
    }),
  ).toBe("COM3 — Living Room Dongle (SlimeNRF Receiver)");

  expect(
    formatSerialPortLabel({
      id: "/dev/ttyACM0",
      label: "Receiver SK — /dev/ttyACM0 (VID:1209 PID:7690)",
      product: "Receiver SK",
      kind: "slimenrf-receiver",
      matchedDongleId: "AABBCC112233",
      matchedName: "Desk Dongle",
    }),
  ).toBe("Desk Dongle — /dev/ttyACM0 (SlimeNRF Receiver)");

  expect(
    formatSerialPortLabel({
      id: "hid-console:aabbcc112233",
      label: "SlimeNRF Receiver — aabbcc112233",
      kind: "slimenrf-receiver",
      matchedDongleId: "AABBCC112233",
      matchedName: "Living Room Dongle",
    }),
  ).toBe("hid-console:aabbcc112233 — Living Room Dongle (SlimeNRF Receiver)");

  const zhT: Translate = (key) =>
    key === "settings-serial-kind-slimenrf_receiver" ? "SlimeNRF 接收器" : key;
  expect(
    formatSerialPortLabel(
      {
        id: "/dev/ttyACM0",
        kind: "slimenrf-receiver",
        matchedDongleId: "AABBCC112233",
        matchedName: "桌面接收器",
      },
      zhT,
    ),
  ).toBe("桌面接收器 — /dev/ttyACM0 (SlimeNRF 接收器)");
});

test("formatSerialPortLabel formats unnamed matched dongles using product or localized kind fallback and S/N suffix", () => {
  expect(
    formatSerialPortLabel({
      id: "/dev/ttyACM0",
      label: "Receiver SK — /dev/ttyACM0 (VID:1209 PID:7690)",
      product: "Receiver SK",
      kind: "slimenrf-receiver",
      matchedDongleId: "DD44EE55FF66",
      matchedName: null,
    }),
  ).toBe("Receiver SK — /dev/ttyACM0 (S/N EE55FF66)");

  expect(
    formatSerialPortLabel({
      id: "COM3",
      label: "COM3 — Receiver SK (VID:1209 PID:7690)",
      product: "Receiver SK",
      kind: "slimenrf-receiver",
      matchedDongleId: "AABB1122",
      matchedName: "   ",
    }),
  ).toBe("COM3 — Receiver SK (S/N AABB1122)");

  expect(
    formatSerialPortLabel({
      id: "COM3",
      product: null,
      kind: "slimenrf-receiver",
      matchedDongleId: "DD44EE55FF66",
    }),
  ).toBe("COM3 — SlimeNRF Receiver (S/N EE55FF66)");

  const zhT: Translate = (key) =>
    key === "settings-serial-kind-native_nrf" ? "原生 nRF USB" : key;
  expect(
    formatSerialPortLabel(
      {
        id: "/dev/ttyACM1",
        product: "   ",
        kind: "native-nrf",
        matchedDongleId: "112233445566",
      },
      zhT,
    ),
  ).toBe("原生 nRF USB — /dev/ttyACM1 (S/N 33445566)");
});

test("formatSerialPortLabel falls back to rawLabel, label, or id for unmatched ports", () => {
  expect(
    formatSerialPortLabel({
      id: "COM9",
      rawLabel: "COM9 — Raw Hardware Label",
      label: "COM9 — Secondary Label",
      kind: "slimenrf-tracker",
      matchedDongleId: null,
    }),
  ).toBe("COM9 — Raw Hardware Label");

  expect(
    formatSerialPortLabel({
      id: "COM9",
      rawLabel: "   ",
      label: "COM9 — SlimeNRF Tracker (VID:1209 PID:7692)",
      kind: "slimenrf-tracker",
    }),
  ).toBe("COM9 — SlimeNRF Tracker (VID:1209 PID:7692)");

  expect(
    formatSerialPortLabel({
      id: "/dev/ttyUSB0",
      rawLabel: "",
      label: "  ",
      matchedDongleId: "   ",
    }),
  ).toBe("/dev/ttyUSB0");
});
