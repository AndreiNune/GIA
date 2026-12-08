import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { StoreProvider } from "./lib/store";
import "./theme/global.css";
import "./theme/overrides.css";

// Aplica a versão salva antes do primeiro paint, para não piscar sem tema.
const saved = localStorage.getItem("diskmind.theme");
document.documentElement.dataset.theme = saved === "claro" || saved === "escuro" ? saved : "escuro";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <StoreProvider>
      <App />
    </StoreProvider>
  </StrictMode>,
);
