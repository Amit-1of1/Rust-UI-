// Opening and closing overlays must not leave event listeners behind. Before the focus-trap fix
// (atoll-primitives c73bb60) every dialog open added one keydown listener to the dialog element
// and every popover open nearly two; after 600 opens a Tab press ran 580 handlers.
// Counts listeners through the Chrome DevTools Protocol, so it runs on Chromium only.
// Usage: serve the built gallery, then `GALLERY_URL=http://localhost:8765/ node leaks.mjs`.
import { launch, ENGINE } from "./engine.mjs";
import assert from "node:assert/strict";

if (ENGINE !== "chromium") {
  console.log(`leaks: skipped on ${ENGINE} (listener counts need Chromium's DevTools protocol)`);
  process.exit(0);
}

// [gallery section, trigger button]: overlays that trap focus or listen on the document.
const OVERLAYS = [
  ["#dialog", "Open dialog"],
  ["#popover", "Open popover"],
  ["#alert_dialog", "Show Alert Dialog"],
  ["#sheet", "Right"],
];
const WARM = 5;
const CYCLES = 40;
// A few listeners may be created lazily on the first opens; growth per cycle is what leaks.
const TOLERANCE = 3;

const browser = await launch();
const page = await browser.newPage({ viewport: { width: 1100, height: 800 } });
const base = process.env.GALLERY_URL ?? "http://localhost:8765/";
const cdp = await page.context().newCDPSession(page);

async function listeners() {
  await cdp.send("HeapProfiler.collectGarbage");
  const { result } = await cdp.send("Runtime.evaluate", { expression: "document" });
  const { listeners } = await cdp.send("DOMDebugger.getEventListeners", { objectId: result.objectId, depth: -1, pierce: true });
  const { result: win } = await cdp.send("Runtime.evaluate", { expression: "window" });
  const { listeners: onWindow } = await cdp.send("DOMDebugger.getEventListeners", { objectId: win.objectId });
  return listeners.length + onWindow.length;
}

let checked = 0;
for (const [hash, name] of OVERLAYS) {
  await page.goto(base + hash);
  await page.waitForSelector(".gallery-main > .gallery-section:last-child");
  await page.waitForTimeout(800);
  const trigger = page.getByRole("button", { name, exact: true }).first();
  if (!(await trigger.count())) {
    console.log(`leaks: no "${name}" button on ${hash}, skipped`);
    continue;
  }
  await trigger.scrollIntoViewIfNeeded();
  const cycle = async () => {
    await trigger.click();
    await page.waitForTimeout(80);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(80);
  };
  for (let i = 0; i < WARM; i++) await cycle();
  const before = await listeners();
  for (let i = 0; i < CYCLES; i++) await cycle();
  const after = await listeners();
  console.log(`leaks: ${hash} "${name}": ${before} -> ${after} listeners after ${CYCLES} more opens`);
  assert.ok(after - before <= TOLERANCE, `${hash}: ${after - before} listeners left behind by ${CYCLES} open/close cycles`);
  checked++;
}
assert.ok(checked >= 2, "at least two overlays were checked");
await browser.close();
