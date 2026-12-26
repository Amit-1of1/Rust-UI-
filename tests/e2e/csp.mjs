// Every web app must load and work under a strict Content-Security-Policy, one without
// 'unsafe-eval' (docs/SECURITY_POLICY.md). Before atoll-primitives stopped using
// `document::eval` on the web, the gallery aborted while loading under this policy.
//
// Each page is served with the policy below as a response header (added here, so any static
// server works). The check fails on any CSP violation, any page error, or an app that never
// shows its ready selector. On the gallery it then uses the overlays whose scripts used to
// need `eval`: focus traps, Escape and outside-click dismissal, exit animations.
//
// Usage: serve the built apps, then
//   APPS="gallery=http://localhost:8765/ docs=http://localhost:8769/" node csp.mjs
import { launch } from "./engine.mjs";
import assert from "node:assert/strict";

export const POLICY = [
  "default-src 'self'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "font-src 'self' data:",
  "connect-src 'self'",
  "object-src 'none'",
  "base-uri 'self'",
].join("; ");

// name -> selector that exists once the wasm has started and rendered the page.
const READY = {
  gallery: ".gallery-main > .gallery-section:last-child",
  site: "#pricing",
  docs: ".docs-main",
  dashboard: "body[data-ready='1'] .db-main",
  booking: "body[data-ready='1'] .tr-main",
  showcase: "body[data-ready='1'] .sc-main",
};

const apps = (process.env.APPS ?? `gallery=${process.env.GALLERY_URL ?? "http://localhost:8765/"}`)
  .split(/\s+/)
  .filter(Boolean)
  .map((pair) => pair.split("="));

const browser = await launch();
const failures = [];

async function open(url) {
  const page = await browser.newPage({ viewport: { width: 1100, height: 800 } });
  const problems = [];
  page.on("pageerror", (e) => problems.push(`page error: ${e.message.split("\n")[0]}`));
  page.on("console", (m) => {
    if (m.type() === "error" && /Content.Security.Policy|unsafe-eval|EvalError/i.test(m.text())) {
      problems.push(`console: ${m.text().split("\n")[0]}`);
    }
  });
  // Violations are reported to the page as events; collect them before any script runs.
  await page.addInitScript(() => {
    window.__csp = [];
    document.addEventListener("securitypolicyviolation", (e) => {
      window.__csp.push(`${e.violatedDirective} blocked ${e.blockedURI || "inline"} (${e.sourceFile || "?"}:${e.lineNumber})`);
    });
  });
  // The policy belongs on the HTML document; every other request goes through untouched.
  await page.route("**/*", async (route) => {
    if (route.request().resourceType() !== "document") return route.continue();
    try {
      const response = await route.fetch();
      const headers = { ...response.headers(), "content-security-policy": POLICY };
      await route.fulfill({ response, headers });
    } catch {
      // The page closed while the request was in flight.
    }
  });
  await page.goto(url);
  return { page, problems };
}

async function collect(page, problems) {
  const violations = await page.evaluate(() => window.__csp ?? []).catch(() => []);
  return [...problems, ...violations.map((v) => `CSP violation: ${v}`)];
}

// Each app starts and renders without breaking the policy.
for (const [name, url] of apps) {
  const selector = READY[name];
  assert.ok(selector, `csp: unknown app "${name}" (known: ${Object.keys(READY).join(", ")})`);
  const { page, problems } = await open(url);
  try {
    await page.waitForSelector(selector);
    await page.waitForTimeout(1500);
  } catch (e) {
    problems.push(`never became ready (${selector}): ${e.message.split("\n")[0]}`);
  }
  const found = await collect(page, problems);
  // Self-check: the policy is really in force and violations really get reported. An inline
  // script added now must be blocked (and that one report is expected, so not counted).
  const enforced = await page.evaluate(async () => {
    const before = window.__csp?.length ?? 0;
    const s = document.createElement("script");
    s.textContent = "window.__inlineRan = true";
    document.head.appendChild(s);
    await new Promise((r) => setTimeout(r, 200));
    const reported = (window.__csp?.length ?? 0) > before;
    window.__csp?.splice(before);
    return reported && !window.__inlineRan;
  });
  if (!enforced) found.push("the policy was not in force (an inline script ran or no violation was reported)");
  console.log(`csp: ${name}: ${found.length ? found.length + " problem(s)" : "loads cleanly"}`);
  for (const f of found) failures.push(`${name}: ${f}`);
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await page.close();
}

// The gallery's overlays still trap focus and close under the policy.
const gallery = apps.find(([name]) => name === "gallery");
if (gallery) {
  const base = gallery[1];
  const { page, problems } = await open(base + "#dialog");
  await page.waitForSelector(READY.gallery);
  await page.waitForTimeout(800);
  const inside = (role) =>
    page.evaluate((role) => {
      const box = document.querySelector(`[role="${role}"]`);
      return !!box && box.contains(document.activeElement);
    }, role);
  const count = (role) => page.locator(`[role="${role}"]`).count();

  // Dialog: focus moves in and Tab stays in (focus trap), Escape closes (document listener).
  await page.getByRole("button", { name: "Open dialog", exact: true }).first().click();
  await page.waitForSelector('[role="dialog"]');
  await page.waitForTimeout(300);
  assert.ok(await inside("dialog"), "dialog: focus moved into the dialog");
  for (let i = 0; i < 6; i++) await page.keyboard.press("Tab");
  assert.ok(await inside("dialog"), "dialog: Tab keeps focus inside (focus trap)");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(600);
  assert.equal(await count("dialog"), 0, "dialog: Escape closed it and the exit animation ended");

  // Alert dialog: the same focus trap.
  await page.goto(base + "#alert_dialog");
  await page.waitForSelector(READY.gallery);
  await page.waitForTimeout(500);
  await page.getByRole("button", { name: "Show Alert Dialog", exact: true }).first().click();
  await page.waitForSelector('[role="alertdialog"]');
  await page.waitForTimeout(300);
  assert.ok(await inside("alertdialog"), "alert dialog: focus moved inside");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(600);
  assert.equal(await count("alertdialog"), 0, "alert dialog: Escape closed it");

  // Popover: a click outside closes it (document pointerdown listener).
  await page.goto(base + "#popover");
  await page.waitForSelector(READY.gallery);
  await page.waitForTimeout(500);
  await page.getByRole("button", { name: "Open popover", exact: true }).first().click();
  await page.waitForSelector('[role="dialog"]');
  await page.mouse.click(5, 790);
  await page.waitForTimeout(600);
  assert.equal(await count("dialog"), 0, "popover: a click outside closed it");

  const found = await collect(page, problems);
  console.log(`csp: gallery overlays: ${found.length ? found.length + " problem(s)" : "focus trap, Escape and outside click work"}`);
  for (const f of found) failures.push(`gallery overlays: ${f}`);
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await page.close();
}

await browser.close();
if (failures.length) {
  console.log(`\n${failures.length} problem(s) under "${POLICY}":`);
  for (const f of failures) console.log(`  ${f}`);
  process.exit(1);
}
console.log(`csp: every app works under "${POLICY}"`);
