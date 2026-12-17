import { expect, test } from "nsh/test";
import { createEngineStore, type OverviewDelta } from "../store";

test("OverviewDelta trackingPaused updates store.trackingPaused() without any UiState event", () => {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const store = createEngineStore({
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
    },
    onUiState() {
      return () => {};
    },
    async dispatchCommand() {
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  });

  expect(store.trackingPaused()).toBe(false);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [], trackingPaused: true });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [] });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [], trackingPaused: false });
  expect(store.trackingPaused()).toBe(false);
  overviewRef.current?.({ initial: true, updatedTrackers: [], removedTrackers: [], trackingPaused: true });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: true, updatedTrackers: [], removedTrackers: [] });
  expect(store.trackingPaused()).toBe(false);
  store.dispose();
});
