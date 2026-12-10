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
  CloseConfirmDialog,
  type CloseConfirmDialogProps,
} from "./CloseConfirmDialog";
export {
  countConnectedTrackers,
  formatNshShortcut,
  isWindowForeground,
  isWindowSurfaceVisible,
  readStartOnBoot,
  setupDesktopIntegrations,
  syncStartOnBoot,
  type ClosePromptAction,
  type ClosePromptMode,
  type ClosePromptState,
  type DesktopIntegrationHandle,
  type DesktopIntegrationOptions,
} from "./trayAndLifecycle";
