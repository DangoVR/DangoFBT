import { expect, test } from "nsh/test";
import type { FirmwareCandidateSnapshot, RemoteFirmwareArtifact, RemoteFirmwareVersion } from "../../store/deviceManagement";
import {
  PRE_DFU_MEMORY_TTL_MS,
  inferBoardFamilyFromTarget,
  matchWiredArtifacts,
  wiredVariantSummary,
} from "./wiredBoardMatching";

const version: RemoteFirmwareVersion = {
  channel: "release",
  id: 100,
  name: "v261223",
  publishedAt: "2026-12-23T00:00:00Z",
  commit: "abc1234",
  url: "https://example.com/release/v261223",
};

function artifact(name: string, matchedBoardTargets?: readonly string[]): RemoteFirmwareArtifact {
  return {
    version,
    kind: "application",
    name,
    size: 256 * 1024,
    url: `https://example.com/files/${name}`,
    sha256: null,
    matchedBoardTargets,
  };
}

const releaseArtifacts: readonly RemoteFirmwareArtifact[] = [
  artifact("SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2", ["promicro_uf2/nrf52840/spi"]),
  artifact("SlimeNRF_ProMicro_StackedSmol_Tracker_I2C.uf2", ["promicro_uf2/nrf52840/i2c"]),
  artifact("SlimeNRF_ProMicro_StackedSmol_Tracker_SMSPI.uf2", ["promicro_uf2/nrf52840/smspi"]),
  artifact("SlimeNRF_ProMicro_Receiver.uf2", ["promicro_uf2/nrf52840"]),
  artifact("SlimeNRF_ProMicro_Receiver_DataCollect_CDC.uf2", ["promicro_uf2/nrf52840"]),
  artifact("SlimeNRF_XIAO_Tracker.uf2"),
  artifact("SlimeNRF_XIAO_New_Tracker.uf2"),
  artifact("SlimeNRF_XIAO_Receiver.uf2", ["xiao_ble/nrf52840"]),
  artifact("SlimeNRF_XIAO_Sense_Tracker.uf2", ["xiao_ble/nrf52840/sense"]),
  artifact("Mochi_Tracker.uf2", ["mochi_uf2/nrf52833"]),
  artifact("NiNi_SlimeVR_MAG_Tracker.uf2", ["nini_slimevr_mag_uf2/nrf52833"]),
  artifact("dangofbt-receiver-butterfly_p1.uf2", ["dangofbt_butterfly_p1/nrf52833/uf2"]),
  artifact("SlimeNRF_Holyiot_Dongle_Receiver.hex", ["holyiot-21017"]),
];

function uf2Candidate(boardId: string | null): FirmwareCandidateSnapshot {
  return {
    target: { bootloaderVolume: { kind: "uf2", volumeIdentity: "UF2-VOL" } },
    method: "uf2Single",
    kind: "application",
    boardId,
    currentVersion: null,
  };
}

function openDfuCandidate(boardId: string | null): FirmwareCandidateSnapshot {
  return {
    target: { bootloaderVolume: { kind: "openDfu", volumeIdentity: "COM5" } },
    method: "openDfu",
    kind: "application",
    boardId,
    currentVersion: null,
  };
}

test("infers multi-variant families from runtime board targets and bootloader IDs", () => {
  expect(inferBoardFamilyFromTarget("promicro_uf2/nrf52840/spi")).toBe("promicro");
  expect(inferBoardFamilyFromTarget("nRF52840-SlimeNRFTracker-ProMicro")).toBe("promicro");
  expect(inferBoardFamilyFromTarget("xiao_ble/nrf52840")).toBe("xiao");
  expect(inferBoardFamilyFromTarget("xiao_ble/nrf52840/sense")).toBeNull();
  expect(inferBoardFamilyFromTarget("mochi_uf2/nrf52833")).toBeNull();
});

test("matches 1:1 UF2 and OpenDFU boards uniquely without memory", () => {
  const mochi = matchWiredArtifacts(uf2Candidate("mochi"), releaseArtifacts, null, 10_000);
  expect(mochi.kind).toBe("unique");
  if (mochi.kind === "unique") {
    expect(mochi.option.artifact.name).toBe("Mochi_Tracker.uf2");
    expect(mochi.fromPreDfuMemory).toBe(false);
  }

  const holyiot = matchWiredArtifacts(openDfuCandidate("holyiot-21017"), releaseArtifacts, null, 10_000);
  expect(holyiot.kind).toBe("unique");
  if (holyiot.kind === "unique") {
    expect(holyiot.option.artifact.name).toBe("SlimeNRF_Holyiot_Dongle_Receiver.hex");
  }

  const xiaoSense = matchWiredArtifacts(uf2Candidate("nRF52840-SeeedXiaoSense-v1"), releaseArtifacts, null, 10_000);
  expect(xiaoSense.kind).toBe("unique");
  if (xiaoSense.kind === "unique") {
    expect(xiaoSense.option.artifact.name).toBe("SlimeNRF_XIAO_Sense_Tracker.uf2");
  }
});

test("never guesses for directly plugged multi-variant UF2 boards without pre-DFU memory", () => {
  const promicro = matchWiredArtifacts(
    uf2Candidate("nRF52840-SlimeNRFTracker-ProMicro"),
    releaseArtifacts,
    null,
    10_000,
  );
  expect(promicro.kind).toBe("variants");
  if (promicro.kind === "variants") {
    const names = promicro.options.map((opt) => opt.artifact.name);
    expect(names).toEqual([
      "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2",
      "SlimeNRF_ProMicro_StackedSmol_Tracker_I2C.uf2",
      "SlimeNRF_ProMicro_StackedSmol_Tracker_SMSPI.uf2",
      "SlimeNRF_ProMicro_Receiver.uf2",
    ]);
  }
});

test("uses fresh pre-DFU memory to uniquely disambiguate ProMicro tracker and receiver", () => {
  const trackerMemory = {
    recordedAtMs: 1_000,
    boardFamilyHint: "promicro",
    exactBoardTarget: "promicro_uf2/nrf52840/spi",
    role: "tracker" as const,
    label: "Left Thigh",
  };
  const resolved = matchWiredArtifacts(
    uf2Candidate("nRF52840-SlimeNRFTracker-ProMicro"),
    releaseArtifacts,
    trackerMemory,
    1_000 + PRE_DFU_MEMORY_TTL_MS - 1,
  );
  expect(resolved.kind).toBe("unique");
  if (resolved.kind === "unique") {
    expect(resolved.option.artifact.name).toBe("SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2");
    expect(resolved.fromPreDfuMemory).toBe(true);
    expect(resolved.memoryDeviceLabel).toBe("Left Thigh");
    expect(resolved.alternatives.length).toBeGreaterThan(0);
  }

  // Expired pre-DFU memory falls back safely to explicit variant picker
  const expired = matchWiredArtifacts(
    uf2Candidate("nRF52840-SlimeNRFTracker-ProMicro"),
    releaseArtifacts,
    trackerMemory,
    1_000 + PRE_DFU_MEMORY_TTL_MS + 1,
  );
  expect(expired.kind).toBe("variants");
});

test("formats concise readable variant summaries", () => {
  expect(wiredVariantSummary(releaseArtifacts[0])).toBe("Tracker · StackedSmol SPI");
  expect(wiredVariantSummary(releaseArtifacts[2])).toBe("Tracker · StackedSmol SMSPI");
  expect(wiredVariantSummary(releaseArtifacts[3])).toBe("Receiver");
  expect(wiredVariantSummary(releaseArtifacts[5])).toBe("Tracker · Original wiring");
  expect(wiredVariantSummary(releaseArtifacts[6])).toBe("Tracker · New wiring");
});

test("supports CI extensionless artifacts, dangofbt targets, XIAO role filtering, ignoredVolumeIds and nicenano safety", () => {
  const ciArtifacts: readonly RemoteFirmwareArtifact[] = [
    artifact("dangofbt-tracker-promicro_spi", ["dangofbt_promicro_spi/nrf52840/uf2"]),
    artifact("dangofbt-tracker-promicro_i2c", ["dangofbt_promicro_i2c/nrf52840/uf2"]),
    artifact("SlimeNRF_Holyiot_Dongle_Receiver", ["holyiot-21017"]),
  ];

  // dangofbt_* target disambiguates extensionless CI ProMicro artifacts.
  const dangofbtMem = {
    recordedAtMs: 1_000,
    boardFamilyHint: inferBoardFamilyFromTarget("dangofbt_promicro_spi/nrf52840/uf2"),
    exactBoardTarget: "dangofbt_promicro_spi/nrf52840/uf2",
    role: "tracker" as const,
    label: "Left ankle",
    ignoredVolumeIds: ["OLD-VOL"],
  };
  expect(dangofbtMem.boardFamilyHint).toBe("promicro");
  const ciProMicro = matchWiredArtifacts(uf2Candidate("nRF52840-SlimeNRFTracker-ProMicro"), ciArtifacts, dangofbtMem, 5_000);
  expect(ciProMicro.kind).toBe("unique");
  if (ciProMicro.kind === "unique") {
    expect(ciProMicro.option.artifact.name).toBe("dangofbt-tracker-promicro_spi");
  }

  // Pre-existing volume mounted before Enter DFU must not consume preDfuMemory.
  const preexisting = matchWiredArtifacts(
    { ...uf2Candidate("nRF52840-SlimeNRFTracker-ProMicro"), target: { bootloaderVolume: { kind: "uf2", volumeIdentity: "OLD-VOL" } } },
    ciArtifacts,
    dangofbtMem,
    5_000,
  );
  expect(preexisting.kind).toBe("variants");

  // Extensionless CI OpenDFU artifact matches holyiot-21017.
  const ciOpenDfu = matchWiredArtifacts(openDfuCandidate("holyiot-21017"), ciArtifacts, null, 5_000);
  expect(ciOpenDfu.kind).toBe("unique");
  if (ciOpenDfu.kind === "unique") {
    expect(ciOpenDfu.option.artifact.name).toBe("SlimeNRF_Holyiot_Dongle_Receiver");
  }

  // XIAO tracker pre-DFU filters out Receiver firmware while keeping both tracker wiring choices.
  const xiaoTrackerMem = {
    recordedAtMs: 1_000,
    boardFamilyHint: "xiao",
    exactBoardTarget: "xiao_ble/nrf52840",
    role: "tracker" as const,
    label: "XIAO Hip",
  };
  const xiaoTracker = matchWiredArtifacts(uf2Candidate("nRF52840-SeeedXiao-v1"), releaseArtifacts, xiaoTrackerMem, 5_000);
  expect(xiaoTracker.kind).toBe("variants");
  if (xiaoTracker.kind === "variants") {
    expect(xiaoTracker.options.map((o) => o.artifact.name)).toEqual([
      "SlimeNRF_XIAO_Tracker.uf2",
      "SlimeNRF_XIAO_New_Tracker.uf2",
    ]);
  }

  // XIAO receiver pre-DFU uniquely resolves Receiver even with normalized matchedBoardTargets ["xiao_ble/nrf52840"].
  const xiaoReceiverMem = {
    recordedAtMs: 1_000,
    boardFamilyHint: "xiao",
    exactBoardTarget: "xiao_ble/nrf52840",
    role: "receiver" as const,
    label: "XIAO Dongle",
  };
  const xiaoReceiver = matchWiredArtifacts(uf2Candidate("nRF52840-SeeedXiao-v1"), releaseArtifacts, xiaoReceiverMem, 5_000);
  expect(xiaoReceiver.kind).toBe("unique");
  if (xiaoReceiver.kind === "unique") {
    expect(xiaoReceiver.option.artifact.name).toBe("SlimeNRF_XIAO_Receiver.uf2");
  }

  // Bootloader-conversion-only nRF52840-nicenano never matches ProMicro application firmware.
  expect(matchWiredArtifacts(uf2Candidate("nRF52840-nicenano"), releaseArtifacts, null, 5_000).kind).toBe("unknown");

  // Missing catalog 1:1 entries now match uniquely.
  expect(matchWiredArtifacts(uf2Candidate("nini-mag-tracker"), releaseArtifacts, null, 5_000).kind).toBe("unique");
  expect(matchWiredArtifacts(uf2Candidate("slimevr-receiver-p1"), releaseArtifacts, null, 5_000).kind).toBe("unique");
});
