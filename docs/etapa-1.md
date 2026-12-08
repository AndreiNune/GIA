# Etapa 1 — estrutura, discos e banco

> Objetivo do documento de projeto: *"criar o esqueleto do projeto, listar os
> volumes e o banco de dados"*. Sem varredura, sem interface completa: o chão
> onde as próximas etapas pisam.

---

## 1. O que entrou

```
Cargo.toml                    workspace (uma versão, um perfil de release)
crates/
├── gl-core/                  tipos e regras — sem Windows, sem banco, sem tela
│   ├── volume.rs             Volume, VolumeKind, FileSystem
│   ├── file.rs               EntryKind, FileRecord, pode_ser_organizado()
│   ├── category.rs           Category (assunto) e validação de nome/cor
│   ├── action.rs             ActionKind e Confirmation (a regra de ouro)
│   ├── size.rs               format_size / parse_size em pt-BR
│   ├── ids.rs                VolumeId, FolderId, FileId, CategoryId
│   └── lib.rs                Error com user_message()
├── gl-platform/              o que depende do Windows
│   ├── volumes.rs            listar() + listar_simulado()
│   ├── protected.rs          pastas que nunca entram
│   ├── paths.rs              %LOCALAPPDATA%\Guilume\
│   └── win.rs                GetLogicalDrives, GetDiskFreeSpaceEx, …
├── gl-store/                 banco SQLite
│   ├── migrations/001_…sql   esquema inicial
│   ├── migracoes.rs          aplicação versionada
│   ├── volumes.rs            salvar/ler discos
│   └── assuntos.rs           assuntos, regras e contagens
├── gl-cli/                   guilume.exe (volumes, diagnosticar, assuntos)
├── gl-theme/                 cores e temas (entrega anterior, agora gl-*)
└── gl-gui/                   janela egui (entrega anterior, agora gl-*)
```

A regra que guiou a divisão: **cada crate só conhece o que está abaixo dele**.

```
        gl-gui      gl-cli        (falam com o usuário)
           \          /
            gl-store              (guarda)
                |
          gl-platform             (fala com o Windows)
                |
             gl-core              (sabe as regras)
```

`gl-core` não depende de nada além de `serde` e `thiserror`. Isso é o que
permite testar as regras de proteção e de confirmação em qualquer máquina —
inclusive nesta, que não tem Windows.

## 2. Decisões e por quê

| Decisão | Motivo |
| --- | --- |
| `Confirmation` em vez de `bool` | Não existe jeito de "passar `true` sem querer": a prova só nasce da palavra digitada |
| Nome de pasta protegida em `gl-platform`, não no banco | A lista muda com o Windows, não com o usuário; um banco desatualizado não deveria proteger menos |
| `online` no banco, marcado a cada leitura | Pendrive removido não pode desaparecer do histórico nem mentir "conectado" |
| Base 1000 e vírgula decimal | Bate com o Explorador do Windows: "6,8 GB", não "6.8 GiB" |
| Sem `unsafe` fora de `win.rs` | `#![warn(unsafe_code)]` no crate; a exceção é um arquivo só, revisável |
| Sem `ON DELETE CASCADE` de arquivos para assuntos | Apagar um assunto não pode apagar arquivo do disco |
| WAL no SQLite | A leitura de disco pode gravar enquanto a tela lê, sem travar |

## 3. O esquema do banco

Nove tabelas, todas em `migrations/001_inicial.sql`:

| Tabela | Guarda | Linhas esperadas |
| --- | --- | --- |
| `volumes` | discos e pendrives | 1–10 |
| `pastas` | árvore de pastas com tamanho acumulado | 10 mil – 200 mil |
| `arquivos` | um por arquivo | 200 mil – 2 milhões |
| `assuntos` | assuntos criados | 3–20 |
| `regras_assunto` | o que entra em cada assunto | 3–40 |
| `arquivo_assunto` | ligação calculada arquivo↔assunto | milhões |
| `planos` / `plano_itens` | o que a pessoa confirmou fazer | centenas |
| `schema_version` | versão do esquema | 1 |

**Por que um banco de índice e não varrer toda vez**: uma varredura completa de
um SSD de 1 TB leva minutos; uma consulta indexada leva milissegundos. O
usuário pergunta "o que ocupa espaço?" dezenas de vezes por sessão.

**Tamanho esperado**: ~1 milhão de arquivos ≈ 300–500 MB no banco. Cabe em
`LOCALAPPDATA` e é reconstruível — apagar o arquivo não perde nada do usuário.

## 4. A interface de uso (CLI)

```
C:\> guilume diagnosticar
Guilume 0.1.0

  Dados         C:\Users\Ana\AppData\Local\Guilume
  Banco         C:\Users\Ana\AppData\Local\Guilume\guilume.db (existente)
  Versão        1 · 348 KB em disco
  Discos        3 conhecidos
  Assuntos      0 criados
  Proteção      pastas do sistema protegidas

Se algo aqui parecer errado, copie esta saída ao pedir ajuda.
```

`guilume diagnosticar` foi feito para ser o primeiro passo do suporte: responde
onde ficam os dados, se o banco abre e se a proteção está ativa — sem pedir
para o usuário procurar pasta escondida.

## 5. O que **não** está pronto

| Item | Etapa |
| --- | --- |
| Ler pastas e arquivos (a varredura) | 2 |
| Calcular tamanho de pasta em segundo plano | 2 |
| Hash de conteúdo para achar cópias | 3 |
| Daemon e API JSON-RPC entre GUI e núcleo | 2 |
| Interface ligada a dados reais (hoje: protótipo com dados de exemplo) | 4 |
| Lixeira, desfazer, movimentação de verdade | 5 |

## 6. Como conferir

```bash
cargo test --workspace     # regras, proteção, banco, formatação
cargo run -p gl-cli -- volumes
cargo run -p gl-cli -- diagnosticar
```

Os testes não tocam em disco real nem em `LOCALAPPDATA`: usam banco em memória
e discos simulados (`gl_platform::listar_simulado`). Os únicos testes que
escrevem arquivo usam `tempfile` e apagam no fim.

## 7. Pendências honestas

1. **Não compilado.** Este ambiente não tem toolchain Rust nem acesso a
   crates.io. O código foi revisado linha a linha, mas a primeira execução de
   `cargo test` no Windows pode revelar ajustes — em especial a assinatura de
   `windows-sys 0.52` em `win.rs`.
2. **`windows-sys` é a única dependência "de sistema"** e a única com `unsafe`.
   Se o build reclamar de features, é em `Cargo.toml` do `gl-platform`.
3. **`Cargo.lock` ainda não existe** — será gerado no primeiro `cargo build` e
   deve ser commitado (é um binário de aplicação, não biblioteca).
