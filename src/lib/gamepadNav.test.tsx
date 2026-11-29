import type { Bounds, ViewRef } from "nsh";
import { expect, test } from "nsh/test";
import {
  clearFocusedForTest,
  dispatchGamepadAction,
  pickBestCandidate,
  pickFirstCandidate,
  registerFocusable,
} from "./gamepadNav";

function rect(x: number, y: number, width: number, height: number): Bounds {
  return { origin: { x, y }, size: { width, height } };
}

test("pickBestCandidate navigates spatially in all four directions", () => {
  const candidates = [
    { id: 1, bounds: rect(100, 100, 80, 32) },
    { id: 2, bounds: rect(220, 100, 80, 32) },
    { id: 3, bounds: rect(100, 160, 80, 32) },
    { id: 4, bounds: rect(20, 100, 60, 32) },
    { id: 5, bounds: rect(100, 40, 80, 32) },
  ];

  expect(pickBestCandidate(candidates[0].bounds, candidates, "right", 1)).toBe(2);
  expect(pickBestCandidate(candidates[0].bounds, candidates, "left", 1)).toBe(4);
  expect(pickBestCandidate(candidates[0].bounds, candidates, "down", 1)).toBe(3);
  expect(pickBestCandidate(candidates[0].bounds, candidates, "up", 1)).toBe(5);
  expect(pickFirstCandidate(candidates)).toBe(5);
});

test("dispatchGamepadAction moves focus, activates focused control, and handles back/section cycle", async () => {
  clearFocusedForTest();
  let focusedA = 0;
  let focusedB = 0;
  let activatedB = 0;
  let backs = 0;
  const cycles: number[] = [];

  const refA = {
    focus() { focusedA += 1; },
    async measure() { return { bounds: rect(0, 0, 80, 32), pagePosition: { x: 20, y: 20 } }; },
  } as unknown as ViewRef;

  const refB = {
    focus() { focusedB += 1; },
    async measure() { return { bounds: rect(0, 0, 80, 32), pagePosition: { x: 140, y: 20 } }; },
  } as unknown as ViewRef;

  const stopA = registerFocusable({ getRef: () => refA });
  const stopB = registerFocusable({ getRef: () => refB, activate: () => { activatedB += 1; } });

  try {
    const handlers = {
      onBack: () => { backs += 1; },
      onCycleSection: (delta: -1 | 1) => { cycles.push(delta); },
    };

    await dispatchGamepadAction("right", handlers);
    expect(focusedA).toBe(1);
    await dispatchGamepadAction("right", handlers);
    expect(focusedB).toBe(1);
    await dispatchGamepadAction("confirm", handlers);
    expect(activatedB).toBe(1);
    await dispatchGamepadAction("back", handlers);
    expect(backs).toBe(1);
    await dispatchGamepadAction("prevSection", handlers);
    await dispatchGamepadAction("nextSection", handlers);
    expect(cycles).toEqual([-1, 1]);
  } finally {
    stopA();
    stopB();
    clearFocusedForTest();
  }
});
