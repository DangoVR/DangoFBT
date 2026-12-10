import { SlimeEngineSession } from "slimevr-native";

const getPreferences = SlimeEngineSession.prototype.getPreferences;
const fixturePreferences = new WeakMap<SlimeEngineSession, Record<string, unknown>>();

SlimeEngineSession.prototype.getPreferences = function (this: SlimeEngineSession) {
  return fixturePreferences.get(this) ?? {
    ...(getPreferences.call(this) as Record<string, unknown>),
    setupWizardHandled: true,
    closeBehavior: "ask",
    trayBehaviorConfigured: false,
    minimizeToTray: false,
  };
};

SlimeEngineSession.prototype.setPreference = function (this: SlimeEngineSession, key, value) {
  const next = { ...(this.getPreferences() as Record<string, unknown>), [key]: value };
  fixturePreferences.set(this, next);
  return next;
};
