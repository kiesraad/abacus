import { codecovVitePlugin } from "@codecov/vite-plugin";
import { msw } from "msw/vite";
import { defineConfig, mergeConfig } from "vite";

import viteConfig from "./vite-prod.config.ts";

export default defineConfig((configEnv) =>
  mergeConfig(
    viteConfig(configEnv),
    defineConfig({
      plugins: [
        // Serve and emit the MSW worker script, startMockAPI() sets up the worker itself
        process.env.API_MODE === "mock" && msw({ mode: "worker-only" }),
        codecovVitePlugin({
          enableBundleAnalysis: process.env.CODECOV_TOKEN !== undefined,
          bundleName: "abacus-frontend",
          uploadToken: process.env.CODECOV_TOKEN,
        }),
      ],
      server: {
        port: 3000,
        proxy: {
          "/api": {
            target: process.env.API_HOST ?? "http://localhost:8080",
            changeOrigin: true,
          },
        },
      },
    }),
  ),
);
