import { signal, token, type Signal, type TextStyle } from "nsh";
import type { HidLogCategory, HidLogEntry, RawCaptureSource, VqfParams, VqfSettings } from "./host";

declare module "nsh" {
  interface Tokens {
    "special": string;
    "success": string;
    "warning-text": string;
    "type-sm": number;
  }
}

export const typeSmStyle = (): TextStyle => ({ fontSize: token("type-sm") });
export const warningSmStyle = (): TextStyle => ({
  fontSize: token("type-sm"),
  color: token("warning-text"),
});

export type DevToolsSubTab = "hidlog" | "capture" | "vqf";

export interface DevToolsWorkspaceState {
  readonly subTab: Signal<DevToolsSubTab>;
  readonly hidSerial: Signal<string>;
  readonly hidSlot: Signal<string>;
  readonly hidCategory: Signal<HidLogCategory | null>;
  readonly hidDirection: Signal<HidLogEntry["direction"] | null>;
  readonly hidPaused: Signal<boolean>;
  readonly hidShowHex: Signal<boolean>;
  readonly hidClearedSeq: Signal<number>;
  readonly hidRows: Signal<readonly HidLogEntry[]>;
  readonly hidAfterSeq: Signal<number>;
  readonly rawSource: Signal<RawCaptureSource | null>;
  readonly vqfDraft: Signal<VqfSettings | null>;
  readonly vqfEmptyParam: Signal<keyof VqfParams | null>;
}

/** Keeps non-destructive DevTools selections, filters, and drafts across tab switches. */
export function createDevToolsWorkspaceState(): DevToolsWorkspaceState {
  return {
    subTab: signal<DevToolsSubTab>("hidlog"),
    hidSerial: signal(""),
    hidSlot: signal(""),
    hidCategory: signal<HidLogCategory | null>(null),
    hidDirection: signal<HidLogEntry["direction"] | null>(null),
    hidPaused: signal(false),
    hidShowHex: signal(false),
    hidClearedSeq: signal(0),
    hidRows: signal<readonly HidLogEntry[]>([]),
    hidAfterSeq: signal(0),
    rawSource: signal<RawCaptureSource | null>(null),
    vqfDraft: signal<VqfSettings | null>(null),
    vqfEmptyParam: signal<keyof VqfParams | null>(null),
  };
}
