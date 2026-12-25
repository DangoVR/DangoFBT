import { expect, open, test } from "nsh/test";
import { computeWelcomeIllustrationLayout } from "./OnboardingRouter";

function intersects(
  a: { x: number; y: number; width: number; height: number },
  b: { x: number; y: number; width: number; height: number },
): boolean {
  return a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
}

test("computeWelcomeIllustrationLayout switches cleanly between framed desktop and stacked compact modes", () => {
  const desktop = computeWelcomeIllustrationLayout(1280, 704);
  expect(desktop.mode).toBe("framed");
  expect(desktop.mascotWidth).toBeGreaterThanOrEqual(300);
  expect(desktop.mascotHeight).toBeGreaterThanOrEqual(200);
  expect(desktop.familyWidth).toBeGreaterThanOrEqual(400);
  expect(Math.abs(desktop.mascotWidth / desktop.mascotHeight - 883 / 614)).toBeLessThan(0.02);
  expect(Math.abs(desktop.familyWidth / desktop.familyHeight - 1269 / 332)).toBeLessThan(0.05);

  const shortDesktop = computeWelcomeIllustrationLayout(1280, 340);
  expect(shortDesktop.mode).toBe("stacked");

  const mobile = computeWelcomeIllustrationLayout(390, 740);
  expect(mobile.mode).toBe("stacked");
  expect(mobile.mascotWidth + mobile.familyWidth + 16).toBeLessThanOrEqual(390);
});

test("Welcome screen frames mascot and dango group along a shared floor without overlapping controls", async () => {
  for (const size of [{ width: 1280, height: 800 }, { width: 840, height: 640 }]) {
    const app = await open("../../test/fixtures/configuredApp.tsx", {
      ...size,
      platform: "linux",
      reducedMotion: true,
      host: { params: { startInSetup: true } },
    });
    await app.waitFor("id:onboarding-home-mascot");
    await app.waitFor("id:onboarding-home-family");

    const mascot = app.layout("id:onboarding-home-mascot")!;
    const family = app.layout("id:onboarding-home-family")!;
    const startBtn = app.layout("id:onboarding-start")!;
    const langSelect = app.layout("id:onboarding-language")!;

    expect(mascot.width).toBeGreaterThanOrEqual(size.width >= 1200 ? 300 : 190);
    expect(mascot.height).toBeGreaterThanOrEqual(size.width >= 1200 ? 200 : 130);
    expect(family.width).toBeGreaterThanOrEqual(size.width >= 1200 ? 360 : 220);
    expect(mascot.x + mascot.width).toBeLessThan(startBtn.x);
    expect(Math.abs((mascot.y + mascot.height) - (family.y + family.height))).toBeLessThanOrEqual(2);
    expect(intersects(mascot, startBtn)).toBe(false);
    expect(intersects(mascot, langSelect)).toBe(false);
    expect(intersects(family, startBtn)).toBe(false);
    expect(intersects(family, langSelect)).toBe(false);
  }
});

test("compact mobile Welcome screen stacks illustrations below CTA and Slime Set cards size tracker art cleanly", async () => {
  const mobile = await open("../../test/fixtures/configuredApp.tsx", {
    width: 390,
    height: 844,
    platform: "linux",
    reducedMotion: true,
    host: { params: { startInSetup: true } },
  });
  await mobile.waitFor("id:onboarding-home-mascot");
  await mobile.waitFor("id:onboarding-home-family");

  const mascot = mobile.layout("id:onboarding-home-mascot")!;
  const family = mobile.layout("id:onboarding-home-family")!;
  const startBtn = mobile.layout("id:onboarding-start")!;
  expect(mascot.y).toBeGreaterThanOrEqual(startBtn.y + startBtn.height);
  expect(family.x + family.width).toBeLessThanOrEqual(390);
  expect(Math.abs((mascot.y + mascot.height) - (family.y + family.height))).toBeLessThanOrEqual(2);

  await mobile.press("id:onboarding-start");
  await mobile.waitFor("id:onboarding-slime-set-slime-v1");
  const regularCard = mobile.layout("id:onboarding-slime-set-slime-v1")!;
  const butterflyCard = mobile.layout("id:onboarding-slime-set-butterfly")!;
  expect(regularCard.height).toBeGreaterThanOrEqual(160);
  expect(butterflyCard.height).toBeGreaterThanOrEqual(160);
});
