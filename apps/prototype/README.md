# Protótipo de interface do DiskMind

Aplicação React + Vite que serve como **especificação viva** da GUI: valida a
linguagem visual e os fluxos antes de traduzi-los para egui.

```bash
npm install
npm run dev     # http://localhost:5173
npm run build   # typecheck + build de produção
```

## O que explorar primeiro

1. **Trocar de versão** — ícone de sol/lua no rail (ou Configurações →
   Aparência). Clara = branco + azul-céu; escura = preto + dourado.
2. **Explorador** — clique na miniatura de um arquivo: abre a prévia com
   conteúdo, metadados e o motivo do descarte. Tente uma imagem, um PDF, um
   vídeo e um áudio.
3. **Prévia → Apagar…** — nada é apagado: abre a confirmação e prepara um
   plano. O botão fica desabilitado em arquivo protegido ou em uso.
4. **Descartáveis** — selecione itens e use *Preparar plano*.
5. **Planos e histórico** — *Confirmar e executar* exige digitar `CONFIRMAR`;
   planos grandes pedem a segunda confirmação.
6. **Permissões** — o cartão de consentimento mostra o texto fixo e a
   reescrita em linguagem simples, com autorizar só desta vez / nesta sessão /
   agora não.
7. **Sistema de design** — paletas, componentes, ícones e regras das duas
   versões.

## Estrutura

```
src/
├── components/     Shell, FilePreview, FileTable, ConfirmDialog, Toasts, ui base
├── pages/          uma tela por rota (Painel, Volumes, Explorador, …)
├── theme/          tokens.css (as duas versões) + global.css
├── data/mock.ts    dados de exemplo com o formato esperado da API do daemon
└── lib/            store global e formatação pt-BR
```

Ao mexer em cor, mexa em `src/theme/tokens.css` **e** em
`crates/dm-theme/src/palette.rs`. Não use cor literal em componente.
