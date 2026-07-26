import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

const mayChu = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: mayChu || false,
    hmr: mayChu
      ? {
          protocol: "ws",
          host: mayChu,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
