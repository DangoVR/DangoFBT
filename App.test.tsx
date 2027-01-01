import { expect, open, test } from "nsh/test";
import { NativeI18n, DangoFbtEngineSession } from "dangofbt-native";

test("mounts DangoFBT shell with live in-process Rust engine and Fluent i18n", async () => {
  const locales = NativeI18n.locales();
  if (!locales.includes("en") || !locales.includes("zh-Hans")) {
    throw new Error(`Expected en and zh-Hans locales, got: ${locales.join(", ")}`);
  }
  const session = new DangoFbtEngineSession();
  if (!session.isAttached) {
    session.dispose();
    throw new Error("Expected DangoFbtEngineSession to attach to the in-process RunningServer");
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

test("first launch opens Setup Wizard until a skip is confirmed, then reopens Home", async () => {
  const initialPreferences = new DangoFbtEngineSession();
  const { locale } = initialPreferences.getPreferences() as { locale: string };
  initialPreferences.dispose();
  const nextLocale = locale === "de" ? "en" : "de";
  const languageOption = nextLocale === "de" ? "text:Deutsch" : "text:English";
  const translatedWelcome = `text:${NativeI18n.format(nextLocale, "onboarding-home")}`;
  const launch = () => open("./App.tsx", { width: 1280, height: 800, platform: "linux" });
  const first = await launch();
  await first.waitFor("id:onboarding-start");
  await first.press("id:onboarding-language");
  await first.waitFor("id:onboarding-language-search");
  await first.keyboard.press("escape");
  await first.waitUntil(() => !first.shows("id:onboarding-language-search"));
  expect(first.dialogs()).toHaveLength(0);
  await first.press("id:onboarding-language");
  await first.type("id:onboarding-language-search", nextLocale === "de" ? "Deut" : "Engl");
  await first.waitFor(languageOption);
  await first.press(languageOption);
  await first.waitFor(translatedWelcome);
  await first.press("id:onboarding-start");
  expect(first.shows("id:onboarding-start")).toBe(false);
  first.onDialog((dialog) => dialog.buttons[0] ?? null); // Continue setup
  await first.keyboard.press("escape");
  expect(first.dialogs()).toHaveLength(1);
  expect(first.shows("id:onboarding-stepper")).toBe(true);
  await first.quitRequest();
  await DangoFbtEngineSession.shutdownServer();

  const wizard = await launch();
  await wizard.waitFor("id:onboarding-start");
  await wizard.waitFor(translatedWelcome);
  wizard.onDialog((dialog) => dialog.buttons[1] ?? null); // Confirm skip
  await wizard.press("id:onboarding-skip");
  await wizard.waitFor("id:home-page");
  const fromTitleBar = nextLocale === "en" ? "zh-Hans" : "en";
  await wizard.press("id:topbar-language");
  await wizard.press(fromTitleBar === "en" ? "text:English" : "text:简体中文");
  await wizard.waitFor(`label:${NativeI18n.format(fromTitleBar, "navbar-settings")}`);
  await wizard.quitRequest();
  await DangoFbtEngineSession.shutdownServer();

  const preferences = new DangoFbtEngineSession();
  const saved = preferences.getPreferences() as { locale: string };
  preferences.setPreference("locale", locale); // Leave the isolated profile's other UI tests in their original language.
  preferences.dispose();
  expect(saved.locale).toBe(fromTitleBar);
  const message = (key: string) => `text:${NativeI18n.format(locale, key)}`;

  const configured = await launch();
  await configured.waitFor("id:home-page");
  expect(configured.shows("id:onboarding-stepper")).toBe(false);
  await configured.press("id:nav-/settings");
  await configured.waitFor("id:settings-nav--settings-advanced");
  expect(configured.shows(message("navbar-onboarding"))).toBe(false);
  await configured.press("id:settings-nav--settings-advanced");
  await configured.press("id:settings-advanced-open-wizard");
  await configured.waitFor("id:onboarding-start");
  await configured.press("id:topbar-home");
  await configured.waitFor("id:home-page");
  expect(configured.dialogs()).toHaveLength(0);

  await configured.press("id:nav-/settings");
  await configured.press("id:settings-sidebar-search");
  await configured.type(message("settings-sidebar-search-hint"), NativeI18n.format(locale, "navbar-onboarding"));
  await configured.keyboard.press("enter");
  await configured.waitFor("id:onboarding-start");
  await configured.press("id:topbar-home");

  await configured.setViewport(720, 800);
  await configured.press("id:nav-/settings");
  await configured.press("id:settings-section-select");
  await configured.scroll(message("settings-sidebar-resets"), 600);
  await configured.waitFor(message("settings-utils-advanced"));
  expect(configured.shows(message("navbar-onboarding"))).toBe(false);
  await configured.press(message("settings-utils-advanced"));
  await configured.press("id:settings-advanced-open-wizard");
  await configured.waitFor("id:onboarding-start");
  await configured.quitRequest();
  await DangoFbtEngineSession.shutdownServer();
});

test("the wide title-bar logo bypasses setup without confirmation and the next launch opens Home", async () => {
  const preferences = new DangoFbtEngineSession();
  preferences.setPreference("setupWizardHandled", false);
  preferences.dispose();

  const launch = () => open("./App.tsx", { width: 1280, height: 800, platform: "linux" });
  const app = await launch();
  await app.waitFor("id:onboarding-start");
  await app.press("id:topbar-home");
  await app.waitFor("id:home-page");
  expect(app.dialogs()).toHaveLength(0);
  await app.quitRequest();
  await DangoFbtEngineSession.shutdownServer();

  const relaunched = await launch();
  await relaunched.waitFor("id:home-page");
});

test("VR setup offers avatar fitting after physical proportions and reopens Home", async () => {
  const preferences = new DangoFbtEngineSession();
  const { locale } = preferences.getPreferences() as { locale: string };
  preferences.setPreference("setupWizardHandled", false);
  preferences.dispose();

  const launch = () => open("./App.tsx", { width: 1280, height: 800, platform: "linux", reducedMotion: false });
  const text = (key: string) => `text:${NativeI18n.format(locale, key)}`;

  try {
    const app = await launch();
    const next = () => app.press("id:onboarding-next");

    await app.waitFor("id:onboarding-start");
    await app.press("id:onboarding-start");
    await app.press(text("onboarding-quiz-slimeset-answer-dongle"));
    await app.press(text("onboarding-dongle-skip"));
    await app.waitFor("id:body-figure-stage");
    expect(app.dialogs()).toHaveLength(0);
    await next();
    await app.waitFor("id:mounting-choose-manual");
    expect(app.shows("id:step-headset-requirement")).toBe(true);
    await app.press("id:mounting-pause-step");
    await app.waitFor("id:mounting-resume-step");
    await app.press("id:mounting-pause-pose");
    await app.press("id:mounting-resume-step");
    expect(app.shows("id:mounting-pause-step")).toBe(true);
    expect(app.shows("id:mounting-resume-pose")).toBe(true);
    for (const method of ["step", "pose", "manual"]) {
      const button = app.layout(`id:mounting-choose-${method}`)!;
      expect(button.width).toBeGreaterThanOrEqual(140);
      expect(button.height).toBeGreaterThanOrEqual(48);
    }
    expect(app.shows("id:mounting-preview-manual")).toBe(false);
    expect(app.shows(text("step_mounting-motion-Step-description"))).toBe(true);
    expect(app.shows(text("onboarding-manual_mounting-description"))).toBe(true);
    expect(app.shows("id:onboarding-skip")).toBe(true);
    app.onDialog((dialog) => dialog.buttons[0] ?? null); // Continue setup
    await app.keyboard.press("escape");
    expect(app.dialogs()).toHaveLength(1);
    await app.press("id:mounting-choose-manual");
    await next();
    await app.press(text("onboarding-quiz-usage-answer-VRC"));
    await app.press(text("onboarding-quiz-runtime-answer-standalone"));
    await app.waitFor("id:body-proportions-scaled");
    await next();
    await app.waitFor("id:onboarding-bridge");
    expect(app.shows("id:onboarding-game-fit")).toBe(true);
    await next();
    await app.waitFor("id:home-page");
    await app.quitRequest();
    await DangoFbtEngineSession.shutdownServer();

    const relaunched = await launch();
    await relaunched.waitFor("id:home-page");
    await relaunched.press("id:nav-/settings");
    await relaunched.press("id:settings-nav--settings-advanced");
    await relaunched.press("id:settings-advanced-open-wizard");
    await relaunched.press("id:onboarding-jump-proportions");
    await relaunched.waitFor("id:body-proportions-scaled");
    await relaunched.press("id:onboarding-next");
    await relaunched.press("id:onboarding-game-fit");
    await relaunched.waitFor("id:game-torso-more");
    await relaunched.press("id:game-torso-more");
    relaunched.onDialog((dialog) => dialog.buttons[0] ?? null);
    await relaunched.press("id:topbar-home");
    expect(relaunched.dialogs()).toHaveLength(1);
    expect(relaunched.shows("id:body-proportions-game-offsets")).toBe(true);
    expect(relaunched.enabled("id:game-offsets-apply")).toBe(true);
    relaunched.onDialog((dialog) => dialog.buttons[1] ?? null);
    await relaunched.press("id:onboarding-next");
    await relaunched.waitFor("id:home-page");
  } finally {
    // Wait for any in-flight quitRequest shutdown, then restore default engine settings
    // (vrcEnabled=false, mountingMethod=UNKNOWN) so sibling UI tests see clean defaults.
    await DangoFbtEngineSession.shutdownServer();
    const cleanup = new DangoFbtEngineSession();
    cleanup.resetSettings("server");
    cleanup.dispose();
  }
});
