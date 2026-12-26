import { expect, test } from "nsh/test";
import { formatAvatarDisplay, maskAvatarId } from "./avatarDisplay";

test("maskAvatarId redacts middle characters while preserving avtr_ prefix and anchors", () => {
  expect(maskAvatarId("avtr_12345678-90ab-cdef-1234-567890abcdef")).toBe("avtr_1234****cdef");
  expect(maskAvatarId("avtr_guard_test")).toBe("avtr_guar****test");
  expect(maskAvatarId("avtr_anime")).toBe("avtr_an****me");
  expect(maskAvatarId("avtr_foot")).toBe("avtr_f****t");
  expect(maskAvatarId("avtr_a")).toBe("avtr_a");
  expect(maskAvatarId("custom-avatar-id-99")).toBe("cust****d-99");
  expect(maskAvatarId("short")).toBe("sh****rt");
});

test("formatAvatarDisplay combines remarks with masked or revealed avatar IDs", () => {
  const id = "avtr_12345678-90ab-cdef-1234-567890abcdef";
  expect(formatAvatarDisplay(id)).toBe("avtr_1234****cdef");
  expect(formatAvatarDisplay(id, "  ")).toBe("avtr_1234****cdef");
  expect(formatAvatarDisplay(id, "Main Cat")).toBe("Main Cat (avtr_1234****cdef)");
  expect(formatAvatarDisplay(id, "Main Cat", true)).toBe(`Main Cat (${id})`);
  expect(formatAvatarDisplay(id, null, true)).toBe(id);
});
