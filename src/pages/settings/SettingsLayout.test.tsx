import { expect, open, test, type AccessibilityNode } from "nsh/test";

function selectedLinks(node: AccessibilityNode): string[] {
  if (node.role === "link") return node.selected ? [node.name] : [];
  return node.children.flatMap(selectedLinks);
}

test("switching Settings pages keeps the scrolled link under the pointer", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1200,
    height: 760,
    platform: "macos",
  });
  const vmc = "id:settings-nav--settings-osc-vmc";
  const logs = "id:settings-nav--settings-logs";
  const background = (row: string) => app.viewStyle(row)!.backgroundColor;

  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor(vmc);
  const idle = background(vmc);
  await app.press(vmc);
  await app.waitFor("id:vmc-status-card");
  expect(app.accessibility(vmc)!.selected).toBe(true);

  // Put Logs where VMC was. If navigation remounts the Scroll at its top,
  // the stationary pointer will end up back over VMC after the click.
  const separation = app.layout(logs)!.y - app.layout(vmc)!.y;
  expect(separation).toBeGreaterThan(0);
  await app.scroll(vmc, separation);
  await app.hover(logs);
  const logsY = app.layout(logs)!.y;
  const highlight = background(logs);
  expect(highlight).not.toBe(idle);

  await app.press(logs);
  await app.wait(250); // Let the native hit test and any control transition settle without moving the mouse.
  expect(selectedLinks(app.accessibility("id:settings-layout")!)).toEqual([app.accessibility(logs)!.name]);
  expect(app.layout(logs)!.y).toBe(logsY); // Headless reports the scrolled position.
  expect(background(vmc)).toBe(idle);
  expect(background(logs)).toBe(highlight);

  await app.hover(vmc);
  expect(background(vmc)).toBe(highlight);
  expect(background(logs)).toBe(highlight); // Selected, no longer hovered.
  await app.hover("id:settings-sidebar-search");
  expect(background(vmc)).toBe(idle);
  expect(background(logs)).toBe(highlight);
});

test("compact Settings navigation uses dropdown below 800px and sidebar at 800px+", async () => {
  const compact = await open("../../test/fixtures/configuredApp.tsx", {
    width: 720,
    height: 760,
    platform: "linux",
  });
  await compact.waitFor("id:nav-/settings");
  await compact.press("id:nav-/settings");
  await compact.waitFor("id:settings-section-select");
  expect(compact.accessibility("id:settings-sidebar-search")).toBeNull();
  // Compact settings hides the duplicate heading because the top selector displays the section.
  expect(compact.accessibility("id:settings-section-heading")).toBeNull();
  // Overscroll hints stay hidden until actively pulling or scrolling past an edge.
  expect(compact.accessibility("id:settings-pull-prev-indicator")).toBeNull();
  expect(compact.accessibility("id:settings-pull-next-indicator")).toBeNull();
  expect(compact.accessibility("id:settings-overscroll-container")).not.toBeNull();

  // Navigating to Stay Aligned and Logs keeps both sections wrapped in the overscroll container.
  await compact.press("id:settings-section-next");
  await compact.press("id:settings-section-next");
  await compact.waitFor("id:settings-overscroll-container");
  expect(compact.accessibility("id:settings-pull-next-indicator")).toBeNull();

  const medium = await open("../../test/fixtures/configuredApp.tsx", {
    width: 840,
    height: 760,
    platform: "linux",
  });
  await medium.waitFor("id:nav-/settings");
  await medium.press("id:nav-/settings");
  await medium.waitFor("id:settings-sidebar-search");
  expect(medium.accessibility("id:settings-section-select")).toBeNull();
  expect(medium.accessibility("id:settings-section-heading")).not.toBeNull();
  expect(medium.accessibility("id:settings-pull-prev-indicator")).toBeNull();
  expect(medium.accessibility("id:settings-pull-next-indicator")).toBeNull();
});
