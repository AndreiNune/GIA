# Organização do repositório — Git Flow (modelo Atlassian)

Este documento segue o **Git Flow Workflow** descrito pelo Atlassian
(bitbucket.org/git-workflows), combinado com a estrutura de crates do
Documento de Projeto (§4). Vale para o código Rust, para o protótipo de
interface e para a documentação: tudo entra por `feature/*`, nada é enviado
direto para `main`.

---

## 1. Branches permanentes

| Branch | Para que existe | Recebe | Nunca recebe |
| --- | --- | --- | --- |
| `main` | Só o que está **pronto e entregue** | merges de `release/*` e `hotfix/*` | commits diretos |
| `develop` | Integração contínua do próximo marco | merges de `feature/*` | código sem teste |

`main` é sempre uma versão que existe de fato, com tag
(`v0.1.0-alpha.1`, `v0.2.0-alpha.2`…). `develop` é o estado do próximo
marco. O repositório do Guilume nasce com as duas.

## 2. Branches de apoio

### `feature/<escopo>-<descricao-curta>`
Sai de `develop`, volta para `develop`. Vida curta — dias, não semanas.

```
feature/ui-shell-navegacao
feature/ui-previa-descartaveis
feature/dm-store-schema-inicial
feature/dm-scanner-paralelo
```

Regra de escopo: **uma feature = um entregável verificável**. "UI" demais
numa branch só emperra a revisão.

### `release/<versao>`
Sai de `develop` quando as etapas do marco estão completas e testadas.
Nesta branch só entram correções de bug e ajustes de versão/documentação —
nada de feature nova. Ao final: merge em `main` (com tag) **e** merge de
volta em `develop`.

```
release/0.1.0-alpha
release/0.2.0-alpha
```

### `hotfix/<versao>`
Sai de `main` para corrigir defeito em versão publicada. Merge em `main`
(com tag) **e** em `develop`, para a correção não se perder.

```
hotfix/0.1.1-alpha
```

## 3. Fluxo completo

```
main      ●────────────●─────────────────●────────────●
           \          /                 /            /
            \   rel  /       hotfix    /   rel      /
             \      /         /        /   /        /
develop       ●──●──●──●──●───●───●────●───●────────●
                 \    /   \    /
feature           ●──●     ●──●
```

1. `git flow feature start ui-shell-navegacao` (ou `git switch -c`).
2. Commits pequenos, mensagem no imperativo: `adiciona rail de navegação`.
3. Abre Pull Request para `develop`; o PR precisa passar em
   `cargo test`, `cargo clippy -D warnings`, `cargo fmt --check` e, no
   protótipo, `npm run build`.
4. Revisão: uma pessoa revisa. Dois revisores para `dm-helper`,
   `dm-actions` e qualquer coisa que toque arquivos do usuário.
5. Merge com `--no-ff` (preserva o histórico da feature) e apaga a branch.

## 4. Convenção de commits

Formato curto, Conventional Commits adaptado:

```
<tipo>(<área>): <resumo no imperativo>

corpo opcional explicando o porquê
```

Tipos: `feat`, `fix`, `refactor`, `test`, `docs`, `style`, `chore`, `perf`.
Áreas: `ui`, `theme`, `daemon`, `store`, `scanner`, `actions`, `helper`,
`api`, `cli`, `mcp`, `docs`, `proto`.

Exemplos:

```
feat(theme): adiciona tokens das versões clara e escura
feat(ui): painel de prévia com metadados e motivo do descarte
fix(actions): pula item alterado desde a varredura
docs(git-flow): documenta branches e regras de release
```

## 5. Regras de proteção

* `main` e `develop`: push direto bloqueado; merge só por Pull Request.
* CI obrigatória em todo PR (`build`, `test`, `clippy`, `fmt`).
* Nenhum PR entra com `TODO` sem issue correspondente.
* Assinatura de commit recomendada (não obrigatória nesta fase).
* Tags de versão assinadas a partir de `v0.2.0-alpha`.

## 6. Como os marcos do documento viram branches

| Etapa (§11) | Marco | Features | Branch de release |
| --- | --- | --- | --- |
| 1 | estrutura, volumes, banco | `dm-core-tipos`, `dm-store-migracoes`, `dm-platform-volumes` | `release/0.1.0-alpha` |
| 2 | leitura dos discos, árvore, busca | `gl-scanner-leitura`, `gl-cli-busca` (feito); `gl-scanner-incremental` (Etapa 4) | `release/0.1.0-alpha` |
| 3 | categorização | `dm-categorize-regras`, `dm-cli-categorias` | `release/0.1.0-alpha` (Alpha 0.1, só CLI) |
| 4 | daemon, API, MCP, esqueleto do helper | `dm-api-jsonrpc`, `dm-daemon-pipe`, `dm-helper-consentimento` | `release/0.2.0-alpha` |
| **5** | **GUI: árvore, mapa de blocos, filtros, tarefas, cartão de consentimento** | **`ui-shell-navegacao`**, **`ui-explorador-previa`**, `ui-descartaveis-planos`, `ui-cartao-consentimento` | **`release/0.3.0-alpha`** |
| 6 | apps, último uso, duplicatas | `dm-usage-apps`, `dm-categorize-duplicatas` | `release/0.1.0-beta` |
| 7 | reorganização assistida | `dm-actions-planos`, `dm-actions-desfazer` | `release/0.2.0-beta` |
| 8 | capacidades reais de admin | `dm-helper-mft`, `dm-helper-usn`, `dm-helper-handles` | `release/0.3.0-beta` |
| 9 | Linux e macOS | `dm-platform-linux`, `dm-platform-macos` | `release/1.0.0` |

### Features desta entrega

`feature/ui-shell-navegacao` entrega:

* o shell de navegação completo (rail, sidebar, topbar, statusbar);
* o sistema de design com as duas versões (clara e escura);
* a prévia de arquivo, que é a base de `ui-explorador-previa` e
  `ui-descartaveis-planos`;
* o esqueleto do tema em egui (`crates/gl-theme`, `crates/gl-gui`).

`feature/ui-aparencia-modular` entrega:

* o módulo de aparência com cor principal escolhida pelo usuário, tom do fundo,
  cantos, contornos, tamanho de texto e animações (`ui-aparencia-cores`);
* cores e ícones por assunto, aplicados em toda a interface
  (`ui-assuntos-cores`);
* o Guia com passo a passo de cada funcionalidade (`ui-guia`);
* a navegação montada a partir de módulos ligáveis (`ui-navegacao-modular`);
* a limpeza de linguagem técnica da interface (`docs/linguagem-de-uso`).

As telas restantes ganham implementação definitiva em
`ui-descartaveis-planos` e `ui-cartao-consentimento`.

## 7. Estrutura de diretórios do repositório

```
GIA/
├── Cargo.toml                  # workspace Rust (adiado até a Etapa 1)
├── README.md
├── apps/
│   └── prototype/              # protótipo navegável da GUI (React + Vite)
│       ├── src/
│       │   ├── components/     # shell, prévia, tabela, ui base
│       │   ├── pages/          # uma pasta/arquivo por rota
│       │   ├── theme/          # tokens.css + global.css
│       │   ├── data/           # dados de exemplo tipados
│       │   └── lib/            # store, formatação
│       └── public/samples/     # miniaturas de exemplo (SVG)
├── crates/
│   ├── gl-core/                # tipos e regras (sem Windows, sem banco, sem tela)
│   ├── gl-platform/            # discos, pastas protegidas, caminhos do Windows
│   ├── gl-store/               # banco SQLite + migrações
│   ├── gl-scanner/             # leitura dos discos e gravação em lote
│   ├── gl-cli/                 # binário guilume (volumes, diagnosticar, assuntos)
│   ├── gl-theme/               # tokens e temas claro/escuro para egui
│   └── gl-gui/                 # binário guilume-gui (shell de navegação)
└── docs/
    ├── git-flow.md             # este documento
    ├── interface.md            # arquitetura da interface e rotas
    └── design-system.md        # tokens, componentes e mapa web → egui
```

Quando a Etapa 1 começar, os demais crates (`dm-core`, `dm-platform`,
`dm-store`, `dm-scanner`, `dm-categorize`, `dm-usage`, `dm-actions`,
`dm-api`, `dm-daemon`, `dm-cli`, `dm-mcp`, `dm-helper`) ocupam `crates/` na
ordem do documento, cada um pela sua feature branch.

## 8. Checklist do Pull Request

- [ ] A branch saiu de `develop` e volta para `develop`.
- [ ] O título do PR diz o que muda para quem usa o programa.
- [ ] Testes automáticos passando; teste novo para comportamento novo.
- [ ] `cargo fmt --check` e `cargo clippy -- -D warnings` limpos.
- [ ] Se mexeu em token de design, atualizou **os dois** lados
      (`appearance.tsx`/`custom.rs` e `gl-theme`).
- [ ] `npm run build && npm run smoke` passa (10 telas, nenhum termo interno).
- [ ] Nenhum termo técnico novo apareceu na tela (ver `docs/guia.md`, item 3).
- [ ] Se mexeu em fluxo destrutivo, o PR descreve como o token de
      consentimento foi exercitado.
- [ ] Documento de Projeto atualizado se a implementação divergiu do plano
      (§11: o documento reflete o que existe de fato).
