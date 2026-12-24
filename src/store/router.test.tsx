import { expect, test } from "nsh/test";
import { buildSearchDestinationsIndex, SETTINGS_SEARCH_DESTINATIONS } from "../components/QuickSearchDialog";
import { createRouter } from "./router";

test("router alonePage distinguishes standalone sidebar routes from onboarding wizard", () => {
  const router = createRouter("/");
  expect(router.alonePage()).toBe(true);

  // Direct navigation from sidebar enters standalone mode (no wizard chrome / double title).
  router.navigate("/onboarding/trackers-assign", { alonePage: true });
  expect(router.route()).toBe("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(true);

  // Entering /onboarding/home switches into wizard mode and stays false across wizard steps.
  router.navigate("/onboarding/home");
  expect(router.alonePage()).toBe(false);
  router.navigate("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(false);

  // Returning to Home resets standalone state for future direct opens.
  router.navigate("/");
  expect(router.alonePage()).toBe(true);
  router.navigate("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(true);
});

test("router goBack restores wizard alonePage context and Quick Search indexes individual settings and non-Settings routes", () => {
  const router = createRouter("/onboarding/home", 1200);
  expect(router.alonePage()).toBe(false);
  router.navigate("/onboarding/mounting/choose");
  expect(router.alonePage()).toBe(false);
  router.navigate("/settings/tracking", { highlight: "Skating correction" });
  expect(router.alonePage()).toBe(true);
  expect(router.highlightedSetting?.()?.label).toBe("Skating correction");

  expect(router.goBack()).toBe(true);
  expect(router.route()).toBe("/onboarding/mounting/choose");
  expect(router.alonePage()).toBe(false);
  expect(router.highlightedSetting?.()).toBeNull();

  const indexed = buildSearchDestinationsIndex(SETTINGS_SEARCH_DESTINATIONS, (key) => key);
  expect(indexed.some((item) => item.route === "/")).toBe(true);
  expect(indexed.some((item) => item.route === "/checklist")).toBe(true);
  expect(indexed.some((item) => item.route === "/onboarding/mounting/choose")).toBe(true);
  const skating = indexed.find((item) => item.id === "/settings/tracking#settings-general-fk_settings-leg_tweak-skating_correction");
  expect(skating?.route).toBe("/settings/tracking");
  expect(skating?.highlightLabel).toBe("settings-general-fk_settings-leg_tweak-skating_correction");
});

test("router registerBeforeNavigate guards navigate and goBack with identity-safe unregister", async () => {
  const router = createRouter("/onboarding/body-proportions/manual");
  router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: true });
  expect(router.route()).toBe("/onboarding/body-proportions/game-offsets");

  let allow = false;
  let calls = 0;
  let resolvePending: ((ok: boolean) => void) | null = null;
  const unregisterFirst = router.registerBeforeNavigate!(() => {
    calls += 1;
    if (allow) return true;
    return new Promise<boolean>((resolve) => { resolvePending = resolve; });
  });

  // Async guard blocks navigation until resolved; re-entrant calls are ignored while in flight.
  router.navigate("/");
  router.navigate("/settings/tracking");
  expect(calls).toBe(1);
  expect(router.route()).toBe("/onboarding/body-proportions/game-offsets");
  resolvePending!(false);
  await Promise.resolve();
  expect(router.route()).toBe("/onboarding/body-proportions/game-offsets");

  // Registering a second guard and unregistering the first leaves the second intact.
  let secondCalls = 0;
  const unregisterSecond = router.registerBeforeNavigate!(() => {
    secondCalls += 1;
    return Promise.resolve(true);
  });
  unregisterFirst();

  // goBack() is also guarded and returns true when handled.
  expect(router.goBack()).toBe(true);
  expect(router.route()).toBe("/onboarding/body-proportions/game-offsets");
  await Promise.resolve();
  expect(secondCalls).toBe(1);
  expect(router.route()).toBe("/onboarding/body-proportions/manual");

  unregisterSecond();
  allow = true;
  router.navigate("/");
  expect(router.route()).toBe("/");
});
