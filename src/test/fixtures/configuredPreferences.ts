import { SlimeEngineSession } from "slimevr-native";

// Keep the live engine, but isolate these fixtures' GUI preference writes from
// the first-launch test, which verifies persistence in the real test directory.
const getPreferences = SlimeEngineSession.prototype.getPreferences;
const fixturePreferences = new WeakMap<SlimeEngineSession, Record<string, unknown>>();
SlimeEngineSession.prototype.getPreferences = function (this: SlimeEngineSession) {
  return fixturePreferences.get(this) ?? {
    ...getPreferences.call(this) as Record<string, unknown>,
    setupWizardHandled: true,
  };
};
SlimeEngineSession.prototype.setPreference = function (this: SlimeEngineSession, key, value) {
  const next = { ...this.getPreferences() as Record<string, unknown>, [key]: value };
  fixturePreferences.set(this, next);
  return next;
};
