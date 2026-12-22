import { expect, test } from "nsh/test";
import { droppedFilePath } from "./fileDropPath";

test("a dropped file URL gives its local path, on Windows and elsewhere", () => {
  expect(droppedFilePath("file:///C:/Users/some%20one/tools.nshpkg")).toBe(
    "C:/Users/some one/tools.nshpkg",
  );
  expect(droppedFilePath("file://localhost/C:/Users/me/tools.nshpkg")).toBe(
    "C:/Users/me/tools.nshpkg",
  );
  expect(droppedFilePath("file:///home/me/%E6%8F%92%E4%BB%B6/tools.nshpkg")).toBe(
    "/home/me/插件/tools.nshpkg",
  );
  expect(droppedFilePath("file://fileserver/share/my%20ext/tools.nshpkg")).toBe(
    "//fileserver/share/my ext/tools.nshpkg",
  );
});

test("a web link or a malformed URL is no file", () => {
  expect(droppedFilePath("https://example.com/tools.nshpkg")).toBeNull();
  expect(droppedFilePath("file:///C:/%zz")).toBeNull();
});
