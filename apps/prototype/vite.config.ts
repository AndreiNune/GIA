import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  server: {
    host: "0.0.0.0",
    port: 5173,
    strictPort: true,
    // O preview do Arena abre a app a partir de um host proxied (*.e2b.app).
    allowedHosts: true,
    hmr: { clientPort: 443 },
  },
});
