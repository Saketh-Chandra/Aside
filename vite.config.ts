import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import fs from "node:fs";
import path from "node:path"
import tailwindcss from "@tailwindcss/vite"

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

function includeDevelopmentPackages() {
  return (
    process.env.TAURI_ENV_DEBUG === "true" ||
    process.env.NODE_ENV !== "production"
  );
}

function asidePackages() {
  return {
    name: "aside-packages",
    closeBundle() {
      if (includeDevelopmentPackages()) {
        return;
      }

      const charsDir = path.resolve(__dirname, "dist/characters");
      if (!fs.existsSync(charsDir)) {
        return;
      }

      for (const entry of fs.readdirSync(charsDir)) {
        if (entry !== "scout") {
          fs.rmSync(path.join(charsDir, entry), {
            recursive: true,
            force: true,
          });
        }
      }
    },
  };
}

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [react(), tailwindcss(), asidePackages()],
  envPrefix: ["VITE_", "TAURI_ENV_"],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
        protocol: "ws",
        host,
        port: 1421,
      }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: [
        "**/src-tauri/**",
        "**/Docs/asserts/**",
        "**/*.glb",
      ],
    },
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  build: {
    rollupOptions: {
      input: {
        main: path.resolve(__dirname, "index.html"),
        settings: path.resolve(__dirname, "settings.html"),
        onboarding: path.resolve(__dirname, "onboarding.html"),
      },
    },
  },
}));
