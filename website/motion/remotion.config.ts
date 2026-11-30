import { Config } from "@remotion/cli/config";

Config.setVideoImageFormat("jpeg");
Config.setJpegQuality(92);
Config.setOverwriteOutput(true);
Config.setCodec("h264");
Config.setCrf(22);
Config.setPixelFormat("yuv420p");
Config.setConcurrency(2);

const browserExecutable =
  process.env.REMOTION_BROWSER_EXECUTABLE ||
  "/root/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome";
Config.setBrowserExecutable(browserExecutable);
