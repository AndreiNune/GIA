# DiskMind

> Nome provisório (`DiskMind` / `Guia` — pendência 1 do Documento de Projeto).
> Estado: **Etapa 5 — interface**. O protótipo navegável está pronto; o
> programa em si ainda não foi implementado.

O DiskMind ajuda a entender e organizar o que está guardado nos seus discos:
inventaria, mostra o que ocupa mais espaço, agrupa por categoria, aponta o que
provavelmente é descartável — sempre explicando o motivo — e só move ou apaga
depois de um plano visível e da sua confirmação.

**Regra de ouro: nada é apagado ou movido sem um plano visível e a sua
confirmação.**

---

## O que existe neste repositório hoje

| Caminho | O que é | Estado |
| --- | --- | --- |
| `apps/prototype` | Protótipo navegável da GUI (React + Vite), com as duas versões de interface e todas as telas de navegação | pronto para avaliar |
| `crates/dm-theme` | Tokens e temas claro/escuro para egui, testes de contraste | esqueleto funcional |
| `crates/dm-gui` | Shell de navegação em egui/eframe (`diskmind-gui`) | esqueleto |
| `docs/git-flow.md` | Organização Git Flow (modelo Atlassian) deste repositório | pronto |
| `docs/interface.md` | Arquitetura da interface, rotas e a funcionalidade de prévia | pronto |
| `docs/design-system.md` | Tokens, componentes e mapa web → egui | pronto |

Os crates do núcleo (`dm-core`, `dm-store`, `dm-scanner`, `dm-daemon`,
`dm-helper`…) ainda não existem: eles começam na Etapa 1, cada um pela sua
feature branch.

## Rodar o protótipo

```bash
cd apps/prototype
npm install
npm run dev      # http://localhost:5173
```

```bash
npm run build    # typecheck + build de produção em dist/
```

## Rodar o esqueleto em Rust

Requer toolchain Rust e, no Windows, as Ferramentas de Build do Visual Studio
com "Desenvolvimento para desktop com C++" (§12.2 do documento).

```bash
cargo run -p dm-gui      # abre a janela com o shell de navegação
cargo test -p dm-theme   # contraste dos dois temas
```

> O workspace `Cargo.toml` entra junto com a Etapa 1. Até lá, compile de
> dentro de `crates/dm-gui`. As versões de `egui`/`eframe` (0.30) devem ser
> confirmadas no momento de criar o projeto.

## As duas versões da interface

* **Clara** — branco + azul-céu, com transições de tonalidade do azul pálido
  (fundos) ao azul profundo (texto de marca e ação).
* **Escura** — preto + amarelo/dourado, com o dourado reservado a marca, ação,
  foco e dados em destaque — nunca como fundo grande.

A troca está no rail (ícone de sol/lua), em Configurações → Aparência e na
rota Sistema de design. A preferência fica em `localStorage["diskmind.theme"]`.

## Navegação

Painel · Volumes · Explorador · Categorias · Descartáveis · Planos e
histórico · Permissões · Configurações · Sistema de design.

**A única tela com poder de alterar arquivos é Planos** — e só depois da
confirmação com token. Todas as outras apenas mostram e preparam.

## Prévia de arquivos

Ao clicar em qualquer arquivo (linha, miniatura ou cartão), abre um painel
lateral com o conteúdo e os metadados do formato: imagem, primeira página de
PDF, quadro de vídeo, forma de onda de áudio, primeiras linhas de código.
Serve para **ver antes de decidir** se o arquivo vai ser mantido, movido ou
apagado — e os botões da prévia nunca executam nada: eles abrem o fluxo de
plano.

## Fluxo de segurança da interface

```
selecionar → criar plano → ver prévia → confirmar com token → executar → registrar
```

Sem atalho. Se o plano mudar, o token deixa de valer. Item alterado desde a
varredura é pulado. Pastas protegidas nunca entram. Exclusão vai para a
Lixeira; permanente exige confirmação separada e nunca é oferecida ao agente.

## Organização do trabalho

Git Flow (modelo Atlassian): branches permanentes `main` e `develop`;
branches de apoio `feature/*`, `release/*` e `hotfix/*`. Detalhes, convenção de
commits, regras de proteção e o mapa de marcos → branches estão em
[`docs/git-flow.md`](docs/git-flow.md).

## Documento de Projeto

`DiskMind — Documento de Projeto` v0.1 (08/12/2026) é a fonte de verdade sobre
arquitetura, protocolo do helper, capacidades de admin e etapas. Onde a
implementação divergir do plano, o documento é atualizado — e não o contrário.
