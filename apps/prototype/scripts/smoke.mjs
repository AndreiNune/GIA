/**
 * Teste de fumaça da interface.
 *
 * Roda depois do build, sem navegador: renderiza a aplicação em um DOM
 * simulado, percorre as dez telas e verifica
 *   1. que cada tela abre e mostra o conteúdo esperado;
 *   2. que nenhum termo interno do projeto aparece na tela;
 *   3. que o módulo de aparência realmente troca as cores;
 *   4. que o fluxo escolher → preparar → organizar funciona.
 *
 * Uso:  node scripts/smoke.mjs  [caminho/do/bundle.js]
 * Requer `happy-dom` (devDependency).
 */
import fs from "node:fs";
import path from "node:path";
import { Window } from "happy-dom";

const bundle =
  process.argv[2] ??
  path.join(
    "dist",
    "assets",
    fs
      .readdirSync("dist/assets")
      .filter((f) => f.startsWith("index-") && f.endsWith(".js"))
      .sort()
      .pop(),
  );

const win = new Window({ url: "http://localhost/" });
const doc = win.document;
doc.write("<!doctype html><html><body><div id=root></div></body></html>");

const errors = [];
console.error = (...a) => errors.push(a.map(String).join(" "));

const code = fs.readFileSync(bundle, "utf8").replace(/^import\{/, "const{");
const run = new Function(
  "window",
  "document",
  "navigator",
  "localStorage",
  "location",
  "HTMLElement",
  "HTMLInputElement",
  "Node",
  "MutationObserver",
  "getComputedStyle",
  "requestAnimationFrame",
  "cancelAnimationFrame",
  "setTimeout",
  "clearTimeout",
  "Event",
  "CustomEvent",
  "KeyboardEvent",
  "MouseEvent",
  code,
);
run(
  win,
  doc,
  win.navigator,
  win.localStorage,
  win.location,
  win.HTMLElement,
  win.HTMLInputElement,
  win.Node,
  win.MutationObserver,
  win.getComputedStyle.bind(win),
  0,
  0,
  setTimeout,
  clearTimeout,
  win.Event,
  win.CustomEvent,
  win.KeyboardEvent,
  win.MouseEvent,
);

const wait = (ms = 110) => new Promise((r) => setTimeout(r, ms));
await wait(400);

const root = doc.getElementById("root");
const failures = [];

const click = (sel, text) => {
  const el = [...root.querySelectorAll(sel)].find((e) => (e.textContent ?? "").trim().includes(text));
  if (!el) return false;
  el.dispatchEvent(new win.MouseEvent("click", { bubbles: true }));
  return true;
};
const setValue = (el, v) => {
  const setter = Object.getOwnPropertyDescriptor(win.HTMLInputElement.prototype, "value").set;
  setter.call(el, v);
  el.dispatchEvent(new win.Event("input", { bubbles: true }));
};
const style = () => doc.documentElement.style;
const screens = () => root.textContent ?? "";

/* 1. todas as telas abrem */
const TELAS = [
  ["Visão geral", "O que está ocupando"],
  ["Meus espaços", "Onde ficam os seus arquivos"],
  ["Arquivos", "toque em qualquer linha"],
  ["Assuntos", "Seus arquivos, agrupados"],
  ["Limpeza", "O que provavelmente pode sair"],
  ["Organizar", "Ver antes, decidir depois"],
  ["Permissão de administrador", "Quando o Guilume precisa"],
  ["Aparência", "Deixe o Guilume com a sua cara"],
  ["Como usar", "O que você pode fazer aqui"],
  ["Configurações", "Ajustes do Guilume"],
];
for (const [nav, marker] of TELAS) {
  if (!click(".nav-item", nav)) failures.push(`menu sem ${nav}`);
  await wait();
  if (!screens().includes(marker)) failures.push(`tela ${nav} sem conteúdo esperado`);
}

/* 2. nenhum termo interno na tela */
const INTERNOS = [
  "varredura", "MFT", "USN", "ETW", "GUID", "hash", "BLAKE3", "token",
  "daemon", "helper", "pipe nomeado", "SQLite", "prefetch", "thread",
  "lixeira permanente", "categoria",
];
const texto = screens().toLowerCase();
const vazados = INTERNOS.filter((t) => texto.includes(t.toLowerCase()));
if (vazados.length) failures.push(`termos internos na tela: ${vazados.join(", ")}`);

/* 3. aparência troca as cores e guarda por modo */
click(".nav-item", "Aparência");
await wait();
const antes = style().getPropertyValue("--primary").trim();
root.querySelectorAll(".swatch-btn")[2]?.dispatchEvent(new win.MouseEvent("click", { bubbles: true }));
await wait();
const depois = style().getPropertyValue("--primary").trim();
if (antes === depois) failures.push("cor principal não mudou");

const themeBtn = [...root.querySelectorAll(".rail__btn")].find((b) =>
  (b.getAttribute("data-tip") ?? "").includes("modo"),
);
const modo1 = doc.documentElement.dataset.theme;
themeBtn?.dispatchEvent(new win.MouseEvent("click", { bubbles: true }));
await wait();
if (modo1 === doc.documentElement.dataset.theme) failures.push("modo claro/escuro não trocou");
const corClaro = style().getPropertyValue("--primary").trim();
themeBtn?.dispatchEvent(new win.MouseEvent("click", { bubbles: true }));
await wait();
const corVoltaEscuro = style().getPropertyValue("--primary").trim();
if (corVoltaEscuro === corClaro) failures.push("cada modo deveria guardar a sua cor");

/* 4. cantos e tamanho de texto */
click(".nav-item", "Aparência");
await wait();
const sliders = [...root.querySelectorAll(".slider-row input[type=range]")];
if (sliders[1]) setValue(sliders[1], "100");
await wait();
if (!/1[4-6]px/.test(style().getPropertyValue("--r-lg"))) failures.push("cantos não mudaram");

/* 5. fluxo: escolher → preparar → organizar */
click(".nav-item", "Limpeza");
await wait();
const checks = [...root.querySelectorAll("tbody .check")];
checks.slice(0, 2).forEach((c) => c.dispatchEvent(new win.MouseEvent("click", { bubbles: true })));
await wait();
click(".btn--primary", "Preparar limpeza");
await wait();
if (!screens().includes("Confirmar e fazer")) failures.push("organização não foi preparada");

/* 6. prévia com motivo em linguagem simples */
click(".nav-item", "Limpeza");
await wait();
const rows = [...root.querySelectorAll("tbody tr")];
const linha = rows.find((r) => !/em uso|protegido/.test(r.textContent ?? ""));
linha?.dispatchEvent(new win.MouseEvent("click", { bubbles: true }));
await wait();
if (!screens().includes("Por que pode sair")) failures.push("prévia sem motivo da sugestão");

if (errors.length) failures.push(...errors.slice(0, 5));

if (failures.length) {
  console.log(`\n${failures.length} problema(s):`);
  failures.forEach((f) => console.log(`  ✗ ${f}`));
  process.exit(1);
}
console.log(`\n✓ ${TELAS.length} telas · nenhum termo interno · cores e fluxos ok`);
