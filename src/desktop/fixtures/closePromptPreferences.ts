import { DangoFbtEngineSession } from "dangofbt-native";

const getPreferences = DangoFbtEngineSession.prototype.getPreferences;
const fixturePreferences = new WeakMap<DangoFbtEngineSession, Record<string, unknown>>();

DangoFbtEngineSession.prototype.getPreferences = function (this: DangoFbtEngineSession) {
  return fixturePreferences.get(this) ?? {
    ...(getPreferences.call(this) as Record<string, unknown>),
    setupWizardHandled: true,
    closeBehavior: "ask",
    trayBehaviorConfigured: false,
    minimizeToTray: false,
  };
};

DangoFbtEngineSession.prototype.setPreference = function (this: DangoFbtEngineSession, key, value) {
  const next = { ...(this.getPreferences() as Record<string, unknown>), [key]: value };
  fixturePreferences.set(this, next);
  return next;
};
