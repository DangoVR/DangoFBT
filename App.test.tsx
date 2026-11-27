import { open, test } from "nsh/test";

test("mounts SlimeVR shell", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("SlimeVR Rust + NSH Shell (home)");
});
