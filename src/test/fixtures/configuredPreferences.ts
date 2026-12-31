import { DangoFbtEngineSession } from "dangofbt-native";
import { host } from "nsh";

// Keep the live engine, but isolate these fixtures' GUI preference and locale
// state from App.test.tsx, which mutates the real test directory in parallel.
const getPreferences = DangoFbtEngineSession.prototype.getPreferences;
const onUiState = DangoFbtEngineSession.prototype.onUiState;
const setLocale = DangoFbtEngineSession.prototype.setLocale;

if (host.params.startInSetup || host.params.zeroMountingTapDelay) {
  const getEngineSettings = DangoFbtEngineSession.prototype.getEngineSettings;
  const mounting = host.params.startInSetup
    ? { mountingMethod: "unknown" }
    : { mountingMethod: "pose", mountingResetDelaySeconds: 0 };
  DangoFbtEngineSession.prototype.getEngineSettings = function (this: DangoFbtEngineSession) {
    const snapshot = getEngineSettings.call(this) as { values: Record<string, unknown> };
    return { ...snapshot, values: { ...snapshot.values, ...mounting } };
  };
}

if (host.params.startInSetup) {
  const getUserProportions = DangoFbtEngineSession.prototype.getUserProportions;
  DangoFbtEngineSession.prototype.getUserProportions = function (this: DangoFbtEngineSession) {
    const profile = getUserProportions.call(this) as Record<string, unknown>;
    return { ...profile, hasStandingHeight: false, eyeHeightSource: "estimated", customProportions: false };
  };
}

const fixturePreferences = new WeakMap<DangoFbtEngineSession, Record<string, unknown>>();
const fixtureLocale = new WeakMap<DangoFbtEngineSession, string>();
const fixtureUiListeners = new WeakMap<DangoFbtEngineSession, Set<(state: Record<string, unknown>) => void>>();
const lastUiState = new WeakMap<DangoFbtEngineSession, Record<string, unknown>>();

function sessionLocale(session: DangoFbtEngineSession): string {
  return fixtureLocale.get(session) ?? (typeof host.params.uiLocale === "string" ? host.params.uiLocale : "en");
}

function emitIsolatedLocale(session: DangoFbtEngineSession, locale: string): void {
  fixtureLocale.set(session, locale);
  const prev = lastUiState.get(session);
  if (!prev) return;
  const next = { ...prev, locale };
  lastUiState.set(session, next);
  for (const listener of fixtureUiListeners.get(session) ?? []) {
    listener(next);
  }
}

DangoFbtEngineSession.prototype.getPreferences = function (this: DangoFbtEngineSession) {
  return fixturePreferences.get(this) ?? {
    ...getPreferences.call(this) as Record<string, unknown>,
    setupWizardHandled: !host.params.startInSetup,
    locale: sessionLocale(this),
  };
};

DangoFbtEngineSession.prototype.setPreference = function (this: DangoFbtEngineSession, key, value) {
  const next = { ...this.getPreferences() as Record<string, unknown>, [key]: value };
  fixturePreferences.set(this, next);
  if (key === "locale" && typeof value === "string") {
    emitIsolatedLocale(this, value);
  }
  return next;
};

DangoFbtEngineSession.prototype.onUiState = function (this: DangoFbtEngineSession, listener) {
  let set = fixtureUiListeners.get(this);
  if (!set) {
    set = new Set();
    fixtureUiListeners.set(this, set);
  }
  const emitDirect = (state: Record<string, unknown>) => {
    listener(state as Parameters<typeof listener>[0]);
  };
  set.add(emitDirect);
  const stop = onUiState.call(this, (raw) => {
    const state = raw !== null && typeof raw === "object"
      ? { ...(raw as Record<string, unknown>), locale: sessionLocale(this) }
      : raw;
    if (state !== null && typeof state === "object") {
      lastUiState.set(this, state as Record<string, unknown>);
    }
    listener(state as Parameters<typeof listener>[0]);
  });
  return () => {
    set?.delete(emitDirect);
    stop();
  };
};

DangoFbtEngineSession.prototype.setLocale = function (this: DangoFbtEngineSession, locale: string) {
  if (typeof locale === "string" && locale.length > 0) {
    emitIsolatedLocale(this, locale);
    return;
  }
  setLocale.call(this, locale);
};
