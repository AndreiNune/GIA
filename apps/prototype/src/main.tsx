import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { StoreProvider } from "./lib/store";
import { AppearanceProvider } from "./lib/appearance";
import "./theme/global.css";
import "./theme/overrides.css";
import "./theme/responsive.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <AppearanceProvider>
      <StoreProvider>
        <App />
      </StoreProvider>
    </AppearanceProvider>
  </StrictMode>,
);
