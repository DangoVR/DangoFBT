import { SlimeEngineSession } from "slimevr-native";

// Keep the live engine, but isolate these fixtures' GUI preference and locale
// state from App.test.tsx, which mutates the real test directory in parallel.
const getPreferences = SlimeEngineSession.prototype.getPreferences;
const onUiState = SlimeEngineSession.prototype.onUiState;
const setLocale = SlimeEngineSession.prototype.setLocale;

const fixturePreferences = new WeakMap<SlimeEngineSession, Record<string, unknown>>();
const fixtureLocale = new WeakMap<SlimeEngineSession, string>();
const fixtureUiListeners = new WeakMap<SlimeEngineSession, Set<(state: Record<string, unknown>) => void>>();
const lastUiState = new WeakMap<SlimeEngineSession, Record<string, unknown>>();

function sessionLocale(session: SlimeEngineSession): string {
  return fixtureLocale.get(session) ?? "en";
}

function emitIsolatedLocale(session: SlimeEngineSession, locale: string): void {
  fixtureLocale.set(session, locale);
  const prev = lastUiState.get(session);
  if (!prev) return;
  const next = { ...prev, locale };
  lastUiState.set(session, next);
  for (const listener of fixtureUiListeners.get(session) ?? []) {
    listener(next);
  }
}

SlimeEngineSession.prototype.getPreferences = function (this: SlimeEngineSession) {
  return fixturePreferences.get(this) ?? {
    ...getPreferences.call(this) as Record<string, unknown>,
    setupWizardHandled: true,
    locale: sessionLocale(this),
  };
};

SlimeEngineSession.prototype.setPreference = function (this: SlimeEngineSession, key, value) {
  const next = { ...this.getPreferences() as Record<string, unknown>, [key]: value };
  fixturePreferences.set(this, next);
  if (key === "locale" && typeof value === "string") {
    emitIsolatedLocale(this, value);
  }
  return next;
};

SlimeEngineSession.prototype.onUiState = function (this: SlimeEngineSession, listener) {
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

SlimeEngineSession.prototype.setLocale = function (this: SlimeEngineSession, locale: string) {
  if (typeof locale === "string" && locale.length > 0) {
    emitIsolatedLocale(this, locale);
    return;
  }
  setLocale.call(this, locale);
};
