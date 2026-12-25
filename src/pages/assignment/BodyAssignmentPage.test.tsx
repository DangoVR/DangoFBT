import { expect, open, test, type App } from "nsh/test";

async function assignment() {
  const app = await open("../../test/fixtures/assignmentAndArms.tsx", { width: 1380, height: 960, platform: "linux" });
  await app.waitFor("id:body-slot-LeftUpperLeg");
  return app;
}

function center(app: App, selector: string) {
  const rect = app.layout(selector);
  if (!rect) throw new Error(`Missing ${selector}`);
  return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
}

async function dragTo(app: App, source: string, target: string) {
  const from = center(app, source);
  const to = center(app, target);
  await app.drag(source, { x: to.x - from.x, y: to.y - from.y });
}

function expectAt(app: App, tracker: string, bone: string) {
  const point = center(app, tracker);
  const slot = app.layout(`id:body-slot-${bone}`)!;
  expect(point.x).toBeGreaterThan(slot.x);
  expect(point.x).toBeLessThan(slot.x + slot.width);
  expect(point.y).toBeGreaterThan(slot.y);
  expect(point.y).toBeLessThan(slot.y + slot.height);
}

test("dragging down a column swaps both assignments and one undo restores them", async () => {
  const app = await assignment();
  await dragTo(app, "id:body-slot-LeftUpperLeg", "id:body-slot-LeftLowerLeg");
  expectAt(app, "Tracker 60704", "LeftLowerLeg");
  expectAt(app, "Tracker 60705", "LeftUpperLeg");
  await app.press("onboarding-assign_trackers-undo");
  expectAt(app, "Tracker 60704", "LeftUpperLeg");
  expectAt(app, "Tracker 60705", "LeftLowerLeg");
  expect(app.shows("onboarding-assign_trackers-undo")).toBe(false);
});

test("release outside a slot cancels, an empty slot moves, and the sidebar unassigns", async () => {
  const app = await assignment();
  await dragTo(app, "Tracker 60704", "id:body-figure-stage-viewport");
  expectAt(app, "Tracker 60704", "LeftUpperLeg");
  expect(app.shows("onboarding-assign_trackers-undo")).toBe(false);
  await dragTo(app, "Tracker 60704", "id:body-slot-UpperChest");
  expectAt(app, "Tracker 60704", "UpperChest");
  await dragTo(app, "Tracker 60704", "onboarding-assign_trackers-drag_description");
  expect(app.shows("id:slot-occupant-UpperChest-tracker")).toBe(false);
  expect(center(app, "Tracker 60704").x).toBeLessThan(app.layout("id:body-figure-stage-viewport")!.x);
});

test("dragging a wrist row swaps only the selected device class", async () => {
  const app = await assignment();
  for (const role of ["controller", "tracker"]) {
    await dragTo(app, `id:slot-occupant-LeftHand-${role}`, `id:slot-occupant-RightHand-${role}`);
    expectAt(app, "Left Controller", "RightHand");
    expectAt(app, "Right Controller", "LeftHand");
    expectAt(app, "Tracker 60701", role === "controller" ? "LeftHand" : "RightHand");
    expectAt(app, "Tracker 60703", role === "controller" ? "RightHand" : "LeftHand");
  }
});

test("Arabic moves the assignment panel but leaves hand targets on their anatomical sides", async () => {
  const app = await open("../../test/fixtures/assignmentAndArms.tsx", {
    width: 1380, height: 960, platform: "linux", host: {},
  });
  await app.waitFor("id:body-slot-LeftUpperLeg");
  await app.host.send("uiLocale", "ar");
  await app.waitUntil(() => center(app, "id:tab-assign").x > center(app, "id:tab-manual-props").x);
  expect(center(app, "onboarding-assign_trackers-drag_description").x).toBeGreaterThan(center(app, "id:body-figure-stage-viewport").x);
  expect(center(app, "id:body-slot-LeftHand").x).toBeLessThan(center(app, "id:body-slot-RightHand").x);
  await app.press("onboarding-assign_trackers-tab-fingers");
  await app.waitFor("id:body-slot-RightIndexDistal");
  expect(center(app, "id:body-slot-RightIndexDistal").x).toBeLessThan(center(app, "id:body-slot-RightRingDistal").x);
});

test("finger joint and toe rows can be dragged to other slots", async () => {
  const app = await assignment();
  await app.press("onboarding-assign_trackers-tab-fingers");
  await dragTo(app, "id:body-slot-RightIndexDistal", "id:body-slot-RightMiddleDistal");
  expectAt(app, "Tracker 60707", "RightMiddleDistal");
  await app.press("onboarding-assign_trackers-tab-toes");
  await dragTo(app, "id:body-slot-RightMiddleToe", "id:body-slot-RightRingToe");
  expectAt(app, "Tracker 60708", "RightRingToe");
});
