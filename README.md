# Guilume

> **O guia dos seus arquivos.** Nome provisório (até o registro de marca).
> Estado: **interface pronta, núcleo em início** — o protótipo navegável está
> pronto; a Etapa 1 (estrutura, volumes e banco) está começando.

O Guilume ajuda você a entender e organizar o que está guardado nos seus
discos: mostra o que ocupa espaço, agrupa por assunto, aponta o que
provavelmente pode sair — sempre explicando o motivo — e só move ou apaga
depois de mostrar a lista e receber a sua confirmação.

**A regra que nunca muda: nada é movido ou apagado sem você ver e confirmar.**

---

## Primeiros passos

Se você acabou de abrir o Guilume:

1. **Meus espaços** — confira se seus discos, o pendrive e a nuvem aparecem e
   toque em *Procurar arquivos*.
2. **Visão geral** — veja o que ocupa mais espaço e o que pode sair.
3. **Aparência** — escolha a cor principal, o modo claro ou escuro e as cores
   dos seus assuntos.

O **Guia** (no menu) tem o passo a passo de cada uma dessas coisas, em
linguagem simples.

## O que você pode fazer

| Parte | O que faz |
| --- | --- |
| **Visão geral** | Um retrato do disco: espaço em uso, assuntos, buscas em andamento |
| **Meus espaços** | Seus discos, pendrives e a nuvem, com o quanto ainda cabe |
| **Arquivos** | Navegar pelas pastas e ver o conteúdo antes de decidir |
| **Assuntos** | Criar assuntos (Jogos, Fotos, Trabalho…) com cor e ícone próprios |
| **Limpeza** | Sugestões do que pode sair, sempre com o motivo |
| **Organizar** | Ver, confirmar, fazer e desfazer — com histórico |
| **Permissão de administrador** | Quando o Windows exige um acesso extra e por quê |
| **Aparência** | Cores da aplicação e cores dos assuntos |
| **Guia** | Passo a passo de tudo, em linguagem simples |
| **Configurações** | Quais partes aparecem no menu, busca, prévia, assistente, seus dados |

A única tela que altera arquivos é **Organizar** — e só depois da sua
confirmação.

## Cores do seu jeito

Não há tema fixo. Você escolhe:

* a **cor principal** (8 sugestões ou a cor que quiser);
* o **tom do fundo**, os **cantos**, os **contornos** e o **tamanho do texto**;
* **claro ou escuro** — cada modo guarda a sua própria cor;
* a cor e o **ícone de cada assunto**.

O Guilume ajusta sozinho o que for preciso para o texto continuar legível, em
qualquer cor. Detalhes em [`docs/aparencia.md`](docs/aparencia.md).

## Ver os arquivos antes de decidir

Toque em qualquer arquivo — linha, miniatura ou cartão — e abre uma prévia com
o conteúdo: foto, primeira página de documento, quadro de vídeo, forma de onda
de música, começo de um código. Ao lado, as informações do arquivo e o motivo
da sugestão. Os botões da prévia nunca agem direto: eles preparam a
organização para você confirmar.

## Como o Guilume se protege (e protege você)

```
escolher → preparar → conferir → confirmar → fazer → guardar no histórico
```

Sem atalho. Se algo mudar até a hora de fazer, o arquivo fica de fora. Pastas
do sistema e pastas de programas nunca entram. O que sai vai para a Lixeira.
Sugestões do assistente nunca se confirmam sozinhas.

## Este repositório

| Caminho | O que é |
| --- | --- |
| `apps/prototype` | Protótipo navegável da interface (React + Vite) |
| `crates/gl-core` | Os tipos e as regras: disco, arquivo, assunto, confirmação |
| `crates/gl-platform` | O que fala com o Windows: discos, pastas protegidas, onde ficam os dados |
| `crates/gl-store` | Banco local (SQLite) com o índice dos discos |
| `crates/gl-scanner` | Leitura dos discos: percorre, filtra e grava em lote |
| `crates/gl-cli` | `guilume.exe` — diagnóstico e automação pela linha de comando |
| `crates/gl-theme` | Cores e temas da interface em Rust (egui), incluindo cor personalizada |
| `crates/gl-gui` | Janela do Guilume em egui |
| `docs/git-flow.md` | Como o trabalho é organizado (Git Flow, modelo Atlassian) |
| `docs/interface.md` | Arquitetura da interface, telas e prévia de arquivos |
| `docs/aparencia.md` | Cores personalizadas, assuntos e a regra de linguagem |
| `docs/design-system.md` | Tokens, componentes e a ponte entre protótipo e Rust |
| `docs/etapa-1.md` | Estrutura, discos e banco: decisões e o que ainda falta |
| `docs/etapa-2.md` | Leitura dos discos, árvore e busca |

### Rodar a interface

```bash
cd apps/prototype
npm install
npm run dev      # http://localhost:5173
npm run build    # verificação de tipos + build
```

### Rodar o núcleo em Rust

Requer Rust (1.76 ou mais novo) e, no Windows, as Ferramentas de Build do
Visual Studio com "Desenvolvimento para desktop com C++".

```bash
cargo test --workspace              # regras, proteção, banco, leitura, busca
cargo run -p gl-cli -- volumes      # discos conectados
cargo run -p gl-cli -- ler C:       # lê o disco e guarda o inventário
cargo run -p gl-cli -- maiores C:   # os maiores arquivos
cargo run -p gl-cli -- pastas C:    # as pastas que mais ocupam
cargo run -p gl-cli -- buscar nota  # procura pelo nome
cargo run -p gl-cli -- abrir C: 3   # abre o 3º de "maiores" no Explorer
cargo run -p gl-cli -- diagnosticar # onde ficam os dados, estado do banco
cargo run -p gl-gui                 # janela do Guilume
```

O binário se chama `guilume` (veja `crates/gl-cli/Cargo.toml`), então
`cargo run -p gl-cli -- maiores C:` e `guilume maiores C:` fazem a mesma
coisa. A diferença é que `cargo run` compila antes e funciona em qualquer
cópia do repositório, e `guilume` sozinho só existe depois de instalado:

```bash
cargo install --path crates/gl-cli   # instala em %USERPROFILE%\.cargo\bin
```

Se `cargo install` compilar mas o comando continuar "não reconhecido",
`%USERPROFILE%\.cargo\bin` não está no PATH. Para usar só nesta sessão do
PowerShell:

```powershell
$env:Path += ";$env:USERPROFILE\.cargo\bin"
```

> Por que compilar no Windows: a listagem de discos usa a API do sistema
> (`GetLogicalDrives`, `GetDiskFreeSpaceEx`). Fora do Windows o código compila
> e os testes passam, usando discos simulados.

## Organização do trabalho

Git Flow (modelo Atlassian): `main` e `develop` permanentes; `feature/*`,
`release/*` e `hotfix/*` de apoio. Convenção de commits, proteções e o mapa de
cada etapa do documento → branch estão em
[`docs/git-flow.md`](docs/git-flow.md).

## Sobre o documento de projeto

`Guilume — Documento de Projeto` v0.1 é a fonte de verdade sobre arquitetura,
segurança e etapas. Ele é interno: os termos técnicos de lá (varredura, MFT,
plano, token, helper) não aparecem na tela do usuário. Onde a implementação
divergir do plano, o documento é atualizado — e não o contrário.
