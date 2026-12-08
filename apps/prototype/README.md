# Protótipo de interface do DiskMind

Aplicação React + Vite que serve como **especificação viva** da GUI: valida a
linguagem visual e os fluxos antes de traduzi-los para egui.

```bash
npm install
npm run dev     # http://localhost:5173
npm run build   # typecheck + build de produção
```

## O que explorar primeiro

1. **Aparência** — troque a cor principal (8 prontas ou a sua), mexa no tom do
   fundo, nos cantos e no tamanho do texto. Cada modo (claro/escuro) guarda a
   sua própria cor.
2. **Aparência → Cores dos assuntos** — pinte cada assunto e escolha o ícone.
   A cor acompanha o assunto em todas as telas.
3. **Arquivos** — toque na miniatura de um arquivo: abre a prévia com conteúdo,
   informações e o motivo da sugestão. Tente uma imagem, um documento, um vídeo
   e uma música.
4. **Prévia → Apagar…** — nada é apagado: abre a confirmação e prepara a
   limpeza. O botão fica desabilitado em pasta protegida ou arquivo em uso.
5. **Limpeza** — escolha itens e use *Preparar limpeza*.
6. **Organizar** — *Confirmar e fazer* exige digitar `CONFIRMAR`; listas
   grandes pedem uma segunda confirmação.
7. **Permissão de administrador** — o pedido de acesso explica o que será
   feito, o impacto e o que muda se você recusar.
8. **Guia** — o passo a passo de cada uma dessas coisas.
9. **Configurações → Navegação** — esconda as partes que você não usa.

## Estrutura

```
src/
├── components/     Shell, FilePreview, FileTable, ConfirmDialog, Toasts, ui base
├── pages/          uma tela por módulo (Visao, Espacos, Arquivos, Aparencia, …)
├── theme/          tokens.css (paleta da casa) + global.css + color.ts
├── data/           dados de exemplo, módulos ligáveis e conteúdo do Guia
└── lib/            aparência (cores do usuário), store e formatação pt-BR
```

Cores: a paleta da casa fica em `src/theme/tokens.css`, mas **toda cor em uso
vem de `buildPalette`** (`src/lib/appearance.tsx`), que deriva a paleta da cor
escolhida pelo usuário. Não use cor literal em componente. Se mexer na lógica
de derivação, ajuste também `crates/dm-theme/src/custom.rs` — há testes de
contraste nos dois lados.
