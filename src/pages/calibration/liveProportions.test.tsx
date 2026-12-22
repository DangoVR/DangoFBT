import { expect, test } from "nsh/test";
import { mockStore } from "../../test/fixtures/engineStore";
import { createLiveProportionsAdapter, parseImportedProportions, resolveProportionUpdate } from "./liveProportions";
import type { ProportionMeasurement } from "./BodyProportionsManualPage";

test("export includes entered stature, never a standing estimate from eye height", async () => {
  let standing: number | null = null;
  let measured = 1.61;
  const files: Array<{ standingHeight?: number; eyeHeightMetres: number; eyeHeightSource: string }> = [];
  const snapshot = () => ({
    standingHeightMetres: standing ?? measured / 0.936,
    hasStandingHeight: standing !== null,
    eyeHeightMetres: measured,
    eyeHeightSource: "measured",
    measurements: [{ bone: "UPPER_LEG", metres: 0.477, minMetres: 0, maxMetres: 2.5 }],
  });
  const handle = createLiveProportionsAdapter({
    store: mockStore(),
    getUserProportions: snapshot,
    setUserHeight: snapshot,
    setBoneProportions: snapshot,
    cancelHeightCalibration: snapshot,
    cancelStepMounting: snapshot,
    saveHeight(kind, metres) {
      if (kind === "eye") measured = metres;
      else standing = kind === "clear" ? null : metres;
      return snapshot();
    },
    pickExportFile: async ({ suggestedName }) => suggestedName,
    exportProportions(json, path) { files.push(JSON.parse(json)); return path; },
  });
  const options = { epoch: 3, suggestedName: "body-proportions.json", mimeType: "application/json" } as const;
  await handle.onExport(options);
  expect(files[0]?.standingHeight).toBeUndefined();
  await handle.onSaveHeight({ kind: "standing", metres: 1.75, epoch: 3 });
  await handle.onExport(options);
  expect(files[1]?.standingHeight).toBe(1.75);
  expect(files[1]?.eyeHeightMetres).toBe(1.61);
  expect(files[1]?.eyeHeightSource).toBe("measured");
  await handle.onSaveHeight({ kind: "clear", metres: 0, epoch: 3 });
  expect(handle.hasStandingHeight()).toBe(false);
  expect(handle.eyeHeightMetres()).toBe(1.61);
  handle.dispose();
});

test("liveProportions resolves length, groupLength, groupRatio, and validated imports", async () => {
  const sample: ProportionMeasurement[] = [
    { bone: "UPPER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
    { bone: "LOWER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
  ];
  expect(resolveProportionUpdate(sample, { kind: "length", bone: "UPPER_LEG", metres: 0.45 })).toEqual({ UPPER_LEG: 0.45 });

  const scaled = resolveProportionUpdate(sample, { kind: "groupLength", group: "legs", metres: 1.0 });
  expect(Math.abs(scaled.UPPER_LEG! - 0.5)).toBeLessThan(1e-6);
  expect(Math.abs(scaled.LOWER_LEG! - 0.5)).toBeLessThan(1e-6);

  const rebalanced = resolveProportionUpdate(sample, { kind: "groupRatio", group: "legs", bone: "UPPER_LEG", ratio: 0.6 });
  expect(Math.abs(rebalanced.UPPER_LEG! + rebalanced.LOWER_LEG! - 0.84)).toBeLessThan(1e-6);
  expect(Math.abs(rebalanced.UPPER_LEG! / 0.84 - 0.6)).toBeLessThan(1e-6);

  const imported = parseImportedProportions(JSON.stringify({ version: 1, bones: { UPPER_LEG: 0.48, UNKNOWN: 1.0 } }), sample);
  expect(Math.abs(imported.UPPER_LEG! - 0.48)).toBeLessThan(1e-6);
  expect(resolveProportionUpdate(sample, { kind: "armFromControllers" })).toEqual({ __FROM_CONTROLLERS__: 1 });

  let savedHeight = 1.7;
  let hipHeight = 0.87;
  let kneeHeight = 0.48;
  let armReady = true;
  const calls: string[] = [];
  const snapshot = () => ({
    eyeHeightMetres: savedHeight * 0.936,
    skeletonEyeHeightMetres: savedHeight * 0.936,
    standingHeightMetres: savedHeight,
    skeletonStandingHeightMetres: savedHeight,
    customProportions: false,
    macroProportions: {
      hipHeightMetres: hipHeight,
      hipMinMetres: 0.55,
      hipMaxMetres: 1.05,
      kneeHeightMetres: kneeHeight,
      kneeMinMetres: 0.32,
      kneeMaxMetres: 0.62,
      legRatio: 0.58,
      kneeRatio: 0.52,
    },
    armFromControllersAvailable: armReady,
    measurements: sample,
    heightCalibration: { status: "None" },
    stepMounting: { status: "None" },
  });
  const handle = createLiveProportionsAdapter({
    store: mockStore(),
    getUserProportions: snapshot,
    setUserHeight: (h, epoch) => {
      calls.push(`height:${h}:${epoch}`);
      savedHeight = h;
      return snapshot();
    },
    setMacroProportions: (hip, knee, epoch) => {
      calls.push(`macro:${hip ?? ""}:${knee ?? ""}:${epoch}`);
      if (hip !== null) hipHeight = hip;
      if (knee !== null) kneeHeight = knee;
      return snapshot();
    },
    setBoneProportions: (updates, reset, epoch) => {
      calls.push(`props:${Object.keys(updates).join(",")}:${reset}:${epoch}`);
      if (reset) return snapshot();
      return {
        ...snapshot(),
        customProportions: true,
        skeletonStandingHeightMetres: updates.UPPER_LEG === undefined ? savedHeight : 1.832,
      };
    },
    cancelHeightCalibration: snapshot,
    cancelStepMounting: snapshot,
  });

  expect(handle.standingHeightMetres()).toBe(1.7);
  expect(handle.macroProportions()?.hipHeightMetres).toBe(0.87);
  expect(handle.armFromControllersAvailable()).toBe(true);
  await handle.onApplyHeight({ heightMetres: 1.8, epoch: 3 });
  expect(handle.standingHeightMetres()).toBe(1.8);
  await handle.onSetMacroProportions({ hipHeightMetres: 0.91, kneeHeightMetres: 0.50, epoch: 3 });
  expect(handle.macroProportions()?.hipHeightMetres).toBe(0.91);
  expect(handle.macroProportions()?.kneeHeightMetres).toBe(0.50);
  await expect(handle.onSetMacroProportions({ hipHeightMetres: 0.85, epoch: 2 })).rejects.toThrow("The active profile changed.");
  await expect(handle.onApplyHeight({ heightMetres: 1.9, epoch: 2 })).rejects.toThrow("The active profile changed.");
  await handle.onChangeProportions({ update: { kind: "armFromControllers" }, epoch: 3 });
  expect(handle.skeletonStandingHeightMetres()).toBe(1.8);
  await handle.onChangeProportions({ update: { kind: "length", bone: "UPPER_LEG", metres: 0.45 }, epoch: 3 });
  expect(handle.skeletonStandingHeightMetres()).toBe(1.832);
  expect(handle.standingHeightMetres()).toBe(1.8);
  await handle.onResetDefaults({ epoch: 3 });
  expect(handle.skeletonStandingHeightMetres()).toBe(1.8);
  expect(calls).toEqual([
    "height:1.8:3",
    "macro:0.91:0.5:3",
    "props:__FROM_CONTROLLERS__:false:3",
    "props:UPPER_LEG:false:3",
    "props::true:3",
  ]);
  armReady = false;
  handle.refresh();
  expect(handle.armFromControllersAvailable()).toBe(false);
  handle.dispose();
});
