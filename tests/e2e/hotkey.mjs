// Ctrl+K opens the command palette from anywhere on the page (ui::hooks::use_hotkey).
// GALLERY_URL=... node hotkey.mjs
import { launch } from "./engine.mjs";

const url = process.env.GALLERY_URL ?? "http://localhost:8765/";
const browser = await launch();
const page = await browser.newPage();
await page.goto(url);
await page.waitForSelector(process.env.READY_SELECTOR ?? ".gallery-main > .gallery-section:last-child");

let failed = 0;
const check = (ok, msg) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${msg}`);
  if (!ok) failed++;
};

const palette = page.getByRole("combobox").and(page.locator("[placeholder='Search commands...']"));
await page.locator("body").click({ position: { x: 5, y: 5 } });
check(!(await palette.isVisible()), "palette starts closed");
await page.keyboard.press("Control+k");
await palette.waitFor({ state: "visible", timeout: 3000 }).catch(() => {});
check(await palette.isVisible(), "Ctrl+K opens the palette");
check(await palette.evaluate((el) => el === document.activeElement), "focus moves into the palette");
await page.keyboard.press("Escape");
await palette.waitFor({ state: "hidden", timeout: 3000 }).catch(() => {});
check(!(await palette.isVisible()), "Escape closes it");
await page.keyboard.press("Control+Shift+k");
await page.waitForTimeout(300);
check(!(await palette.isVisible()), "Ctrl+Shift+K is left alone");

// Gallery only: the sidebar's Ctrl+B goes through the same hook. A toggle reads the state it
// flips, which once re-ran the hook's effect forever and froze the page.
if (await page.locator(".gallery-main").count()) {
  const base = page.url().split("#")[0];
  await page.goto(`${base}#block/dashboard_01`);
  const sidebar = page.locator("[data-slot=sidebar]").first();
  await sidebar.waitFor({ timeout: 10000 });
  const state = () => sidebar.getAttribute("data-state");
  const start = await state();
  await page.locator("body").click({ position: { x: 600, y: 5 } });
  await page.keyboard.press("Control+b");
  await page.waitForTimeout(300);
  const once = await state();
  check(once !== start, `Ctrl+B toggles the sidebar (${start} -> ${once})`);
  await page.keyboard.press("Control+b");
  await page.waitForTimeout(300);
  check((await state()) === start, "a second Ctrl+B toggles it back");
  const responsive = await Promise.race([page.evaluate(() => 1), new Promise((r) => setTimeout(() => r(0), 2000))]);
  check(responsive === 1, "the page still responds after the shortcut");
}

await browser.close();
if (failed) {
  console.error(`${failed} hotkey check(s) failed`);
  process.exit(1);
}
