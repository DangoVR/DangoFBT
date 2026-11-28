export {
  createAudioController,
  createResetFeedbackObserver,
  perceptualVolume,
  resetSoundTypeOf,
  synthesizeXylophoneWav,
  type AudioFeedbackSettings,
  type ResetSoundType,
  type SlimeAudioController,
} from "./audio";
export {
  countConnectedTrackers,
  formatNshShortcut,
  isWindowSurfaceVisible,
  readStartOnBoot,
  setupDesktopIntegrations,
  syncStartOnBoot,
  type DesktopIntegrationHandle,
  type DesktopIntegrationOptions,
} from "./trayAndLifecycle";
