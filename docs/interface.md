# Arquitetura da interface do DiskMind

Protótipo navegável em `apps/prototype` e esqueleto em Rust (`crates/dm-theme`,
`crates/dm-gui`). A interface é **um cliente do daemon** — ela nunca acessa o
banco nem o disco diretamente (§4 do Documento de Projeto).

---

## 1. Princípios que a interface não pode violar

1. **Nada é apagado ou movido sem plano visível e confirmação.** Nenhum botão
   da interface age direto sobre arquivos. Botões destrutivos abrem o fluxo de
   plano.
2. **Confirmação em duas etapas.** O texto fixo explica; digitar a palavra e
   confirmar autoriza. O token vale só para aquele plano exato.
3. **Selo de confiança em todo número que depende de admin.** Verde =
   verificado; âmbar = estimado.
4. **Pastas protegidas aparecem, mas nunca entram em plano.** A interface
   mostra o cadeado e desabilita a ação, com o motivo no `title`.
5. **O agente propõe; o humano autoriza.** Planos com origem `agente` nunca
   têm botão de confirmação automática e nunca aparecem com admin concedido.

## 2. Shell de navegação

```
┌──────┬────────────────┬─────────────────────────────────────────────┐
│ rail │ sidebar        │ topbar: migalhas · busca · selo admin · 🔔  │
│ 68px │ 248px          ├─────────────────────────────────────────────┤
│      │ Organizar      │                                             │
│  ◉   │  Painel        │  conteúdo da rota                           │
│  ▤   │  Volumes       │                                             │
│  ❏   │  Explorador    │                                             │
│  🗑  │  Categorias    │                                             │
│  ☑   │  Descartáveis  │                                             │
│  🛡  │ Proteger       │                                             │
│      │  Planos        │                                             │
│  ☀   │  Permissões    ├─────────────────────────────────────────────┤
│  ⚙   │ Sistema        │ statusbar: varredura · banco · daemon · helper│
└──────┴────────────────┴─────────────────────────────────────────────┘
```

* **Rail** — atalhos primários, tema e conta. Ícone ativo ganha barra de
  acento de 3 px e fundo tonal.
* **Sidebar** — navegação completa em três grupos (Organizar, Proteger,
  Sistema), com contadores e rodapé de ocupação do volume principal.
* **Topbar** — migalhas, busca global (`Ctrl K`), selo de admin da sessão e
  notificações.
* **Statusbar** — estado do daemon e do helper. É a prova visível de que a
  interface fala com o daemon por pipe, não por rede.

## 3. Rotas

| Rota | Entregável | Dados que exibe | Ação destrutiva permitida |
| --- | --- | --- | --- |
| `painel` | visão geral | KPIs, categorias, tarefas, atividade | não |
| `volumes` | volumes e GUID | capacidade, tipo, última varredura | não |
| `explorador` | árvore + lista/grade | arquivos com miniatura | não (só seleção) |
| `categorias` | agrupamento e regras | categorias, regras, correspondências | não |
| `descartaveis` | sugestões com motivo | pontuação, razões, filtros | não (prepara plano) |
| `planos` | fluxo completo | plano, prévia, token, histórico | sim, via plano |
| `permissoes` | admin sob demanda | catálogo, cartão, auditoria | revogar admin |
| `config` | preferências | aparência, varredura, prévia, agente | não |
| `design` | tokens das duas versões | paletas, componentes, ícones | não |

A única rota com poder de alterar arquivos é **`planos`** — e só na etapa de
execução, depois da confirmação.

## 4. Prévia de arquivo (funcionalidade adicional)

Painel lateral (`drawer`) aberto ao clicar em qualquer linha, miniatura ou
cartão de arquivo. Objetivo: **ver o conteúdo antes de decidir para onde o
arquivo vai**.

```
┌───────────────────────────────────────────────┬──────────────┐
│ título · caminho · tipo · tamanho · selo      │ Detalhes     │
├───────────────────────────────────────────────┤  metadados   │
│                                               │  do formato  │
│        conteúdo / prévia do arquivo           │              │
│        (imagem, 1ª página, quadro, onda)      │ Por que é    │
│                                               │ descartável  │
│                                               │  + motivos   │
│                                               │  + pontuação │
├───────────────────────────────────────────────┴──────────────┤
│ Abrir · Mostrar na pasta · Manter · Mover… · Apagar…         │
└──────────────────────────────────────────────────────────────┘
```

### Estratégia de prévia por formato

| Formato | Prévia | Custo |
| --- | --- | --- |
| imagem | miniatura 512 px + dimensões reais | baixo |
| PDF | 1ª página renderizada + trecho de texto | médio |
| documento/planilha | 1ª página/aba + trecho | médio |
| vídeo | quadro extraído + duração | médio |
| áudio | forma de onda + bitrate | baixo |
| código/texto | primeiras 20 linhas | baixo |
| instalador/compactado | ícone + metadados e conteúdo | nenhum |
| pasta protegida | cadeado + política aplicada | nenhum |

### Regras da prévia

* **Somente leitura.** Abrir a prévia não altera o arquivo e não envia
  conteúdo para a rede.
* **Gerada sob demanda**, na primeira abertura — não atrasa a varredura
  (configurável em Configurações → Prévia de arquivos).
* **Cache em disco** dentro da pasta do DiskMind; limpar o cache é seguro.
* **Miniaturas nas tabelas** (30 px) e nos cartões da grade, sempre clicáveis.
* **`Apagar…` e `Mover…` abrem o fluxo de plano**; nunca executam.
* **Protegido ou em uso → botões desabilitados** com o motivo visível.
* **`Manter`** remove o item das sugestões de descarte e fica registrado.

## 5. Estado e dados

O protótipo usa um store em React (`src/lib/store.tsx`) com:

* `theme` — `claro` | `escuro`, persistido em `localStorage["diskmind.theme"]`
  (mesma chave do tema egui);
* `route`, `preview`, `selected`, `plans`, `toasts`, `deferred`;
* dados de exemplo tipados em `src/data/mock.ts`, com o mesmo formato que a
  API JSON-RPC do daemon deve devolver.

Na implementação real, esse store vira o cliente do canal de interface
(§8.2): as operações são as mesmas da CLI, com eventos de progresso
empurrando atualizações para as telas.

## 6. Acessibilidade e ergonomia

* Foco visível com anel de 3 px em toda interação de teclado.
* `Esc` fecha a prévia e os diálogos; `Enter` confirma no campo de token.
* Alvos de clique com no mínimo 26 px de altura; tabelas com linhas de 36 px.
* Contraste: texto principal acima de 7:1, metadados acima de 4,5:1 (testado
  em `crates/dm-theme`, testes `texto_principal_tem_contraste_alto…`).
* `prefers-reduced-motion` desliga transições (Configurações → Aparência).
* Textos em português do Brasil, com vocabulário do glossário do documento.

## 7. Próximos passos de interface (Etapa 5)

1. Mapa de blocos (treemap) real no `painel` e no `explorador`.
2. Árvore virtualizada (>1 M itens) — o protótipo usa uma árvore fixa.
3. Cartão de consentimento como componente de primeira classe, com estados
   *autorizar nesta sessão / só desta vez / agora não* vindos do daemon.
4. Fila de tarefas com pausa, retomada e cancelamento reais.
5. Tradução de cada componente para `crates/dm-gui`, comparando lado a lado
   com o protótipo.
