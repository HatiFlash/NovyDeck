import { defineConfig, devices } from "@playwright/test";

const port = process.env.PLAYWRIGHT_PORT || "8766";
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: "./tests",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: true,
  use: { baseURL, trace: "retain-on-failure", launchOptions: { executablePath: process.env.CHROMIUM_PATH || undefined, args: ["--enable-unsafe-swiftshader"] } },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: { command: `python3 -m http.server ${port} --directory out --bind 127.0.0.1 2>/dev/null`, url: baseURL, reuseExistingServer: true, timeout: 15_000 },
});
