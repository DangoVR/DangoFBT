import { expect, test } from "nsh/test";
import { createLiveFirmwareBackend } from "./liveFirmwareBackend";

test("liveFirmwareBackend stages local bin, lists OTA candidates, enqueues, and retries", async () => {
  const targets = [
    { id: "AA:BB:CC:DD:EE:FF", label: "SlimeVR AA:BB", boardId: "BOARD_SLIMEVR", currentVersion: "0.4.0", method: "ota", host: "192.168.1.50", port: 8266 },
  ];
  let jobs: unknown[] = [];
  const calls: string[] = [];
  const fw = createLiveFirmwareBackend({
    firmwareTargets: () => targets,
    firmwareJobs: () => jobs,
    firmwareStageLocalImage: (name, bytes) => {
      calls.push(`stage:${name}:${bytes.length}`);
      return { artifactId: "art-1", label: name };
    },
    firmwareEnqueueOta: (selected, artifactId, version) => {
      calls.push(`enqueue:${selected.map((s) => s.id).join(",")}:${artifactId}:${version}`);
      jobs = [{
        id: "job-1",
        target: targets[0],
        version,
        stage: "failed",
        error: "timeout",
      }];
      return jobs;
    },
    firmwareRetry: (jobId) => {
      calls.push(`retry:${jobId}`);
      jobs = [{
        id: "job-2",
        target: targets[0],
        version: "tracker.bin",
        stage: "complete",
      }];
      return jobs;
    },
    pickLocalBinFile: async () => ({ name: "tracker.bin", bytes: new Uint8Array([0xe9, 0x01, 0x02, 0x03]) }),
  });

  expect(fw.updateBackend.candidates()).toEqual([]);
  await fw.updateBackend.pickLocalImage!();
  expect(fw.updateBackend.selectedLocalImage?.()).toBe("tracker.bin");
  const candidates = fw.updateBackend.candidates()!;
  expect(candidates).toHaveLength(1);
  expect(candidates[0]!.availableVersion).toBe("tracker.bin");

  await fw.updateBackend.enqueue(candidates);
  expect(fw.updateBackend.jobs()[0]!.progress).toEqual({ stage: "failed", error: "timeout", percent: undefined });

  await fw.updateBackend.retry("job-1");
  expect(fw.updateBackend.jobs()[0]!.progress).toEqual({ stage: "complete" });
  expect(calls).toEqual([
    "stage:tracker.bin:4",
    "enqueue:AA:BB:CC:DD:EE:FF:art-1:tracker.bin",
    "retry:job-1",
  ]);
  expect(fw.toolBackend.targets("BOARD_SLIMEVR")).toHaveLength(1);
  expect(fw.toolBackend.targets("BOARD_NODEMCU")).toHaveLength(0);
  fw.dispose();
});

test("liveFirmwareBackend tool flash settles cleanly when job disappears or fails", async () => {
  const otaTarget = {
    id: "AA:BB:CC:DD:EE:FF",
    label: "SlimeVR AA:BB",
    boardId: null as string | null,
    currentVersion: "0.4.0",
    method: "ota" as const,
    host: "192.168.1.50",
    port: 8266 as const,
  };
  let jobs: unknown[] = [];
  let pollCalls = 0;
  const fw = createLiveFirmwareBackend({
    firmwareTargets: () => [
      otaTarget,
      { id: "serial:/dev/ttyUSB0", label: "USB", boardId: null, method: "serial", port: "/dev/ttyUSB0" },
    ],
    firmwareJobs: () => {
      pollCalls += 1;
      return pollCalls >= 2 ? [] : jobs;
    },
    firmwareStageLocalImage: (name) => ({ artifactId: "art-2", label: name }),
    firmwareEnqueueOta: (_selected, _artifactId, version) => {
      jobs = [{ id: "job-transient", target: otaTarget, version, stage: "uploading", percent: 25 }];
      return jobs;
    },
    firmwareRetry: () => jobs,
  });

  // Only OTA targets with matching or null boardId are exposed by toolBackend.targets.
  expect(fw.toolBackend.targets("BOARD_SLIMEVR").map((t) => t.id)).toEqual(["AA:BB:CC:DD:EE:FF"]);

  await expect(
    fw.toolBackend.flash({ artifactId: "art-2", target: otaTarget }, () => {}),
  ).rejects.toThrow("Firmware transfer job is no longer tracked.");
  fw.dispose();
});
