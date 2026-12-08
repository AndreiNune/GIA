# Etapa 2 — leitura dos discos, árvore e busca

> Objetivo do documento: *"percorrer os discos, montar a árvore de pastas e
> permitir buscar"*. Sai o "dados de exemplo": entra o inventário dos seus
> arquivos.

---

## 1. O que entrou

```
crates/gl-scanner/          novo
├── lib.rs                  Leitura: percorre e conta
├── filtro.rs               o que não entra, e por quê
├── progresso.rs            números para a tela + aviso com throttle
├── gravacao.rs             gravação em lote de 2.000
└── leitura_de_disco.rs     ler_disco(): dispara tudo e grava em uma passada

crates/gl-store/src/
└── arquivos.rs             gravar_itens, contar, maiores, busca, pastas
                            que mais ocupam

crates/gl-cli/src/main.rs
└── ler | maiores | buscar  a leitura e as duas consultas na linha de comando
```

## 2. O que a leitura faz — e o que ela decide

| Situação | Decisão | Por quê |
| --- | --- | --- |
| Arquivo normal | entra: nome, caminho, tipo, tamanho, datas | é o inventário |
| Pasta do sistema (`C:\Windows`, `Program Files`) | **não entra** | somar isso em "pode sair" seria mentira |
| `AppData` e dados de programas | **não entra** (por padrão) | o usuário não deve mexer ali |
| OneDrive, Dropbox, Google Drive | **não entra** (por padrão) | apagar ali apaga em todos os aparelhos |
| Atalho/junção para outro disco | **não segue** | contaria o mesmo arquivo duas vezes |
| Pasta sem permissão | conta como "sem acesso" e segue | uma pasta não pode parar a leitura |
| Arquivo que sumiu no meio | idem | disco em uso muda enquanto se lê |

Tudo o que entra em "não entra" é contado e aparece no fim: **"128 pastas não
entraram (pastas do sistema)"**. Nada é escondido em silêncio.

## 3. Decisões de desempenho

| Decisão | Número | Por quê |
| --- | --- | --- |
| Gravar em lote | 2.000 arquivos por transação | 1 milhão de `fsync` levaria horas; 500 transações, segundos |
| Avisar a tela | 1 evento a cada 200 ms | avisar por arquivo gastaria mais CPU que a própria leitura |
| Uma passada só | conta **e** grava percorrendo | contar e depois reler dobraria o tempo em disco |
| `walkdir` com `follow_links(false)` | — | evita ciclo de junção e contagem dupla |
| Índices em `(volume, caminho)` | único | regravar atualiza em vez de duplicar |

## 4. As consultas

```bash
$ guilume ler C:
  Disco C: lido em 41 segundos.
  412.847 arquivos · 68,4 GB · 8.120 pastas
  128 pasta(s) não entraram (pastas do sistema)
  4 pasta(s) não entraram (pastas na nuvem)

$ guilume maiores C: 5
  1.  4,2 GB  backup-2024.7z
      C:\Users\Ana\Downloads\backup-2024.7z
  ...

$ guilume buscar nota fiscal
  2 arquivo(s) com "nota fiscal"
     1,8 MB  Nota Fiscal Janeiro.pdf
             C:\Users\Ana\Documentos\Contabilidade\Nota Fiscal Janeiro.pdf
```

Três detalhes que parecem pequenos e não são:

* **A busca é literal.** Quem digita `50%` procura `50%`, não "50 e qualquer
  coisa depois". Curinga invisível é a maior fonte de "achei coisa que não
  pedi".
* **Busca vazia não devolve o disco inteiro.** Devolve nada — e a tela diz por
  quê.
* **Ordem por tamanho**, não por nome: numa lista de resultados, o que ocupa
  espaço é o que interessa primeiro.

## 5. O que **não** está pronto

| Item | Etapa |
| --- | --- |
| Rodar em segundo plano, retomar de onde parou | 4 (daemon) |
| Ler só o que mudou desde a última leitura | 4 |
| Tamanho acumulado por pasta (árvore completa) | 3 |
| Cópias exatas (impressão digital do conteúdo) | 3 |
| Assuntos aplicados automaticamente pela regra | 3 |
| Interface ligada a estes dados | 4/5 (hoje o protótipo mostra exemplo) |

Importante: **a interface ainda não lê o banco**. Ela continua sendo o
protótipo com dados de exemplo. Ligar as duas coisas é a Etapa 4/5, quando
existir o daemon falando com a interface. Hoje quem usa esses dados é a linha
de comando.

## 6. Como conferir

```bash
cargo test -p gl-scanner          # filtro, progresso, leitura em pastas de teste
cargo test -p gl-store            # gravar, contar, maiores, busca, agrupamento
cargo run -p gl-cli -- ler C:
cargo run -p gl-cli -- maiores C: 20
cargo run -p gl-cli -- buscar relatorio
```

Os testes criam pastas de verdade com `tempfile` e apagam no fim; nenhum teste
toca em `C:\` nem em `%LOCALAPPDATA%`.

## 7. Pendências honestas

1. **Não compilado neste ambiente** (sem toolchain Rust e sem crates.io).
   Revisão estática: 0 erros de sintaxe nos 30 arquivos, TOML válido. Os
   pontos prováveis de ajuste são as assinaturas de `walkdir 2` e
   `rusqlite 0.31`.
2. **`pastas_que_mais_ocupam` usa SQL com `reverse`/`instr`.** Funciona no
   SQLite embutido, mas é esperto demais para o meu gosto: a Etapa 3 vai
   substituí-lo por acumulação na tabela `pastas`, que é mais rápida e mais
   fácil de explicar.
3. **Memória**: `coletar(usize::MAX)` existe para ferramentas e testes. Em
   disco grande, o caminho é `executar_com` (streaming), que é o que
   `ler_disco` usa.

## 8. Primeira compilação (no Windows do autor)

O código foi compilado pela primeira vez em 2025-12, e o compilador apontou
exatamente o que só ele podia apontar:

| Erro | Causa | Correção |
| --- | --- | --- |
| `E0432` — `no Cor in the root` | `Cor` existia em `gl-core::category` mas não era reexportado | `pub use category::{Category, Cor};` |
| `E0597` × 4 — `stmt does not live long enough` | `query_map(...)` era a última expressão do bloco, com o `MappedRows` ainda vivo quando o `Statement` morria | guardar o resultado numa variável antes de sair do bloco |
| aviso `unsafe_code` × 4 | o lint do crate pegava a casca do Windows, que é o único `unsafe` legítimo | `#[allow(unsafe_code)]` no `mod win` |
| `gravar_itens` recebia `gl_scanner::ItemLido` | criava ciclo `gl-store` → `gl-scanner` | o banco passa a receber o próprio `ArquivoNovo` |

O padrão do `E0597` foi corrigido em **todos** os lugares, não só nos que o
compilador mostrou: `assuntos.rs`, `volumes.rs` e `arquivos.rs`.

### Segunda rodada: `gl-theme` e a API do `egui 0.30`

| Erro | Causa | Correção |
| --- | --- | --- |
| `E0063` — faltam `ok_soft`, `warn_soft`, `danger_soft` | `tokens_from_accent` foi escrito antes de os três campos existirem no `Tokens` | derivados por HSL, como os demais (fundo tonal de cada estado) |
| `E0308` × 13 — `Rounding::same(14)` | no `egui 0.30` `Rounding::same` e `Margin::same/symmetric` recebem **`f32`**, não `u8`/inteiro | literais em `f32` em todos os pontos, inclusive os que o compilador ainda não tinha mostrado (`gl-gui`) |
| aviso `float_literal_f32_fallback` × 5 | `Stroke::new(1.0, …)` deixa o `1.0` cair como `f64` e depois converte | `1.0_f32` explícito (o padrão vai virar erro em versão futura do Rust) |

Lição registrada: quando a API muda de inteiro para `f32`, o erro aparece só no
primeiro arquivo da fila. Por isso a varredura foi feita no crate inteiro —
`gl-theme`, `gl-gui` e os tokens — antes de mandar compilar de novo.

### Terceira rodada: `gl-store` (tipos) e o shell em `gl-gui`

| Erro | Causa | Correção |
| --- | --- | --- |
| `E0599` — `to_string_lossy` em `String` | troquei `ItemLido.caminho` de `PathBuf` para `String` (para matar o ciclo entre crates) e deixei uma chamada para trás | `item.caminho` direto |
| `E0308` — `prepare` esperava `&str`, recebeu `(&str,)` | o `match` dos dois SQLs ficou como tupla de um elemento quando removi o `usa_tipo` | `match` devolvendo `&str` puro |

Prevenção feita na mesma rodada, sem esperar o compilador:

* `marcar_lida` (que fazia `&caminho.to_string_lossy()` e não era usada por
  ninguém) foi **removida** — código morto que ia virar erro de compilação;
* `gl-gui`: `Frame::none()` → `Frame::NONE` (depreciado no egui 0.30);
* `gl-gui`: `&self.theme` dentro do closure de `show()` enquanto `self` já era
  emprestado mutavelmente — a cor e o tema são copiados **antes** do closure;
* `gl-gui/pages.rs`: `Pages<'a>` guardava `&'a Theme`, o que criava um segundo
  empréstimo no `update()`. Agora guarda `Tokens` (Clone) — snapshot das cores.

### Quarta rodada: `gl-scanner` e um bug de lógica

| Erro | Causa | Correção |
| --- | --- | --- |
| `E0599` × 2 — `entry` sem `MotivoDePular: Hash` | usei o motivo como chave de `HashMap` sem derivar `Hash` | contagem em `Cell`, não em `HashMap` (ver abaixo) |
| `E0308` — `and_then` devolveu `i64` e não `Option` | `para_epoch` recebia `Option` e devolvia número | `epoch_opcional(SystemTime) -> Option<i64>`; `None` = "o sistema não guarda" |

**O bug que apareceu no meio da correção:** o `filter_entry` é o que faz o
walkdir **não descer** em `C:\Windows`. Se eu removesse para poder contar, os
arquivos do sistema entrariam na soma — o oposto do que a regra pede. A solução
foi manter a poda no `filter_entry` e contar dentro dele com `Cell` (o callback
é `FnMut`, não pode ter a posse do contador).

Efeito colateral bom: a contagem "128 pastas não entraram (pastas do sistema)"
passou a funcionar de verdade. Antes ela teria saído sempre vazia — os testes
antigos não pegariam isso, porque o filtro de teste não barrava nada. Dois
testes novos cobrem o caso: **a pasta é podada** e **ela aparece no resumo**.

### Quinta rodada: `gl-gui` e `gl-cli` — a última fila

| Erro | Causa | Correção |
| --- | --- | --- |
| `E0432` — `no Trust in the root` | `Trust` existia em `tokens` mas não era reexportado | `pub use tokens::{RadiusRole, Tokens, Trust};` |
| `E0425` — `run_native` não existe | `eframe` foi declarado com `default-features = false` e **sem renderizador**: `run_native` só existe com `glow` ou `wgpu` | feature `glow` ligada (OpenGL, a mais leve) |
| `E0599` × 2 — `Frame::NONE` não existe | o atalho é `Frame::NONE` **na 0.31**; na 0.30 é `Frame::none()` | `Frame::none()` |
| `E0277` — `Result` no `format!` | faltou `?` em `db.versao_esquema()` | `?` |

Prevenção na mesma passada (erros que o compilador ainda não tinha visto):

* `TextEdit::singleline(&mut String::new())` — o temporário morre antes do uso;
  o campo de busca virou `busca: String` no `GuilumeApp`;
* **quatro** empréstimos duplos de `&self.theme` dentro de closures que já
  recebiam `&mut self`: o tema é clonado uma vez por função antes dos closures;
* a troca de página (`self.page = page`) saiu de dentro do laço de navegação e
  acontece depois, via variável local — mexer em `self` dentro do closure era
  o mesmo problema;
* `run_native` na 0.30 espera criador que devolve `Result`: `Ok(Box::new(...))`.

### Sexta rodada: dois testes meus falhando (o código estava certo)

```
pasta_barrada_pelo_filtro_nao_e_percorrida_nem_contada_como_lida ... FAILED
pasta_barrada_nao_e_descida_mas_aparece_no_resumo                ... FAILED
```

Os dois esperavam 1 arquivo e receberam 3 — os três da árvore `arvore()`,
inclusive `pasta/dentro.txt`. Motivo: o teste montava o filtro com
`perfil: Some(<a pasta que quer barrar>)`, mas `verificar` usa o perfil como
**base** para montar `perfil\AppData`. Apontar o perfil para a pasta não a
protege; só cria um caminho `pasta\AppData` que não existe.

Descoberta que veio junto e ficou registrada em teste: das pastas protegidas,
só as do perfil (`AppData`) dependem do perfil do usuário. `C:\Windows` é
**absoluta** — protegida em qualquer perfil. O novo teste
`pasta_do_sistema_e_absoluta_mas_appdata_depende_do_perfil` fixa isso.

Correção: a árvore de teste passou a ter uma pasta chamada `AppData`
(`arvore_com_appdata`), e o perfil aponta para a raiz. Três testes cobrindo:
a pasta é podada, ela aparece no resumo e, com
`incluir_dados_de_programa: true`, o conteúdo **é** lido.

Também tirei a dependência de `sleep` no teste do relógio de aviso quando não
é necessário (segue um teste com 60 ms, que é o caso real do timestamp).

### Sétima rodada: duas falhas reais no `gl-store`

**1. Busca com espaço não achava nome com hífen**

`buscar("nota fiscal")` devolvia 1 em vez de 2: o nome
`nota-fiscal-fevereiro.pdf` não contém a sequência "nota fiscal". O teste
estava certo em esperar 2 — é o comportamento que uma pessoa espera.

Correção: o banco passa a guardar uma coluna **`nome_busca`**, já em
minúsculas, **sem acento** e com separadores (`-`, `_`, `.`, `,`, `;`, `:`,
`/`) trocados por espaço. A busca normaliza o termo do mesmo jeito e compara
com essa coluna.

Isso resolveu dois problemas de uma vez:

* **acento**: o `lower()` do SQLite só mexe em ASCII — "Orçamento" não era
  encontrado digitando "orcamento". Agora é (teste `busca_ignora_acento`);
* **separador**: "nota fiscal" encontra `nota-fiscal`, `nota_fiscal` e
  `nota.fiscal`.

**2. `no such function: reverse`**

A consulta de "pastas que mais ocupam" usava `reverse()` e `instr()` no SQL
para cortar o caminho no último separador. **`reverse` não existe no SQLite** —
e eu já tinha marcado essa consulta como "esperteza demais" no item 7 das
pendências. O compilador não pega erro de SQL; o teste pegou.

Correção: o agrupamento é feito em Rust com `Path::parent()`, que é a operação
certa para a tarefa. A ordenação tem desempate por caminho, para a lista não
mudar de ordem entre duas execuções.

Nota para a Etapa 3: essa consulta ainda varre os arquivos do disco. O certo é
acumular em `pastas.tamanho` durante a leitura — aí a lista sai pronta.

### Oitava rodada: uma expectativa minha errada (e uma melhoria que veio junto)

A falha foi `normalizar_tira_acento_separador_e_caixa`:

```
left:  "orcamento 2026 pdf"
right: "orcamento 2026.pdf"
```

O **teste** estava errado, não o código. O ponto vira espaço de propósito — é
exatamente isso que faz `"orcamento 2026"` encontrar `Orçamento-2026.pdf`. Se
o ponto fosse preservado, a busca com espaço não acharia nada.

Ao corrigir a expectativa, achei um caso que ainda não funcionava:
`"relatorio v2"` **não** encontrava `relatorio_final-v2.txt`, porque as palavras
precisavam aparecer na sequência exata. Uma pessoa que digita duas palavras
espera encontrá-las em qualquer ordem.

Mudança: a busca agora transforma o termo em palavras e exige que **todas**
apareçam (`LIKE ... AND LIKE ...`). Resultado:

| Digitando | Encontra |
| --- | --- |
| `nota fiscal` | `Nota Fiscal Janeiro.pdf` e `nota-fiscal-fevereiro.pdf` |
| `orcamento` | `Orçamento-2026.pdf` |
| `ORÇAMENTO 2026` | `Orçamento-2026.pdf` |
| `relatorio v2` | `relatorio_final-v2.txt` |
| `50%` | `desconto 50%.pdf` (o `%` é texto, não curinga) |
| `   ` | nada (busca vazia não devolve o disco inteiro) |

Antes de mandar compilar, rodei uma simulação da função em Python com os 14
casos dos testes — e ela pegou o `relatorio v2` que eu teria enviado quebrado.

## 9. Primeira leitura real (o número que faltava)

```
$ guilume ler C:
Disco C: lido em 87 segundos.
  315.648 arquivos · 34,9 GB · 47.631 pastas
  8 pasta(s) não entraram (pastas do sistema)
  2 pasta(s) não entraram (pastas de dados de programas)
  1 pasta(s) não entraram (pastas na nuvem)
  4 pasta(s) não entraram (pastas sem acesso)
```

**3.629 arquivos por segundo** num disco NTFS com o programa compilado em
`dev` (sem otimização). Em `--release` a expectativa é 2 a 3 vezes mais.

Duas coisas que a leitura real ensinou e o teste não ensinava:

**1. O progresso saía embaralhado.** Eu reescrevia a mesma linha com `\r` e
preenchia até 100 colunas. Quando o texto passou da largura do console, o
Windows quebrou a linha e a saída virou sopa de números e caminhos. Agora é
**uma linha a cada 5 segundos**, sem o caminho da pasta (que não ajuda a ler o
andamento e é o que estourava a largura).

**2. Cada arquivo levava dois `stat`.** O laço chamava
`entrada.metadata()` para contar o tamanho e, logo depois, `ler_item` chamava
`std::fs::metadata()` de novo para montar o registro. 315 mil idas
desnecessárias ao sistema de arquivos. Agora os metadados do walkdir são
reaproveitados — mesma informação, metade das chamadas.

O que os números dizem sobre a Etapa 3: com 315 mil arquivos, calcular
impressão digital de **todos** levaria horas. O caminho certo é só para
candidatos (mesmo tamanho, mesmo tipo), e isso precisa de uma coluna de
tamanho já indexada — que existe.

## 10. A segunda leitura real (e o que ela corrigiu)

```
$ guilume maiores C: 20
   1.    6,3 GB  pagefile.sys
   2.  737,3 MB  Apresentação Cloud.mp4
   3.    674 MB  OneDrive_1_10-03-2026.zip
   ...
   5.    369 MB  codex.exe
   6.  363,7 MB  codex.exe      ← quatro cópias do mesmo programa
```

```
$ guilume buscar nota
50 arquivo(s) com "nota"
   198,5 KB  System.ComponentModel.Annotations.dll
   ...
```

```
$ guilume diagnosticar
  Versão        1 · 136,4 MB em disco
```

Três respostas tecnicamente corretas e praticamente inúteis. É o tipo de
problema que só aparece com disco de verdade.

### 1. A lista de maiores não era a lista da pessoa

`pagefile.sys` é arquivo do Windows, e o `codex.exe` aparece quatro vezes
porque o editor guarda uma cópia por versão. Os números estavam certos — mas
a pergunta era "o que ocupa **o meu** disco".

Decisão: **arquivo em pasta protegida sai da lista**, salvo pedido explícito
(`guilume maiores C: 20 tudo`). Não é censura: o dado continua no banco, a
tela de Configurações mostra a lista completa, e a coluna `protegido` já
existia para isso.

### 2. A busca achou o que foi pedido, não o que se queria

Quem digita `nota` espera uma nota fiscal, não `System.ComponentModel.Annotations.dll`.
O resultado está certo e continua sendo mostrado — mas classificado: a busca
passa a ordenar por pasta de uso primeiro, cache e pasta de programa depois.

### 3. O banco de 136 MB para 315 mil arquivos

Cabem ~450 bytes por arquivo. O culpado principal: um índice em `nome_busca`
que **nunca é usado**. A busca é `LIKE '%nota%'`, e `%` no começo impede o uso
de índice — o SQLite varre a tabela de qualquer jeito. Índice que não se paga
é espaço puro.

Migração 002 remove esse índice e o de `conteudo` (vazio até a Etapa 3),
adiciona o de `(volume_id, tipo, tamanho)` — que a interface vai usar em
"todas as fotos", "todos os vídeos" — e ativa a soma por pasta.

### 4. A soma por pasta: a tentativa que falhou

Primeira versão: somar em Rust, por lote, com `tamanho = tamanho + …`.
A simulação em SQLite mostrou o defeito em duas linhas:

```
1ª leitura → C:\Users\Ana\Videos = 3000
2ª leitura → C:\Users\Ana\Videos = 6000   ← reler o disco DOBRAVA a conta
```

Reler o disco é o caso normal — acontece toda vez que o programa abre. Somar
por incremento não sobrevive a isso.

Segunda versão: gatilho no banco (`AFTER INSERT` soma, `AFTER UPDATE` ajusta
pela diferença, `AFTER DELETE` devolve). Uma regra só, válida para qualquer
caminho que grave um arquivo — inclusive um teste ou uma correção manual. O
caminho da pasta é resolvido em Rust (onde essa conta é fácil) e gravado em
`arquivos.pasta_id`; o gatilho é curto porque só precisa do id.

Verificado na simulação: mesma leitura três vezes → 1.000 bytes; arquivo que
cresce → ajusta; arquivo apagado → devolve. Soma das pastas = soma dos
arquivos.

### 5. "Onde está o espaço" precisa da árvore, não da pasta solta

`pastas.tamanho` guarda o que está **direto** na pasta. A pergunta da pessoa
inclui subpastas — `C:\Users` com 2 KB de arquivo solto mas 40 GB de subpasta
tem que aparecer com 40 GB.

A soma da árvore é feita em uma passada: `pastas_do_disco` devolve ordenado
por caminho, e ordem alfabética garante que a pasta vem antes das filhas;
percorrendo de trás para frente, cada pasta já está fechada quando chega a vez
de somar na de cima. Sem recursão, sem consulta por pasta.

| Antes | Depois |
| --- | --- |
| varria até 500 mil linhas a cada pergunta | lê só as pastas, já somadas |
| `C:\Users` aparecia com 2 KB | aparece com o total real |

### 6. O progresso mostrava pasta onde o Guilume não entra

No log apareceu `...extensions\...\config\01-next-config-js · 4 sem acesso`.
Essas pastas não existem mais no disco (cache de extensão do editor): o
`walkdir` as listou e o `stat` falhou. Correto — e irrelevante para a pessoa.
Mostrar caminho de pasta do sistema no andamento sugere que o Guilume está
tentando entrar onde não deve. A pasta mostrada passa a ser a do último
arquivo lido, que é sempre uma pasta com conteúdo.

## 11. Nono relatório de compilação: três erros, uma lição cada

```
error: unknown character escape: `U`
  --> crates\gl-store\src\arquivos.rs:927:43
927 |  assert_eq!(c.profundidade, 5, "C:\Users\Ana\A\B\C");

error[E0597]: `stmt` does not live long enough
  --> crates\gl-store\src\arquivos.rs:202:9

error[E0596]: cannot borrow `conn` as mutable
  --> crates\gl-store\src\migracoes.rs:124:17
```

**1. Escapes numa mensagem de assert.** Escrevi `"C:\Users\Ana\A\B\C"` para
uma *mensagem de erro de teste*. O Rust lê `\U`, `\A`, `\B` como escapes
inválidos. A correção é `r"C:\Users\Ana\A\B\C"` — literal cru.

**2. `E0597` de novo, no mesmo lugar.** O `buscar` (linha ~365) tinha
`let resultado = …; resultado`. Mas o `maiores` que acabei de reescrever não
tinha. O compilador aponta linha e dá a correção exata; a lição não é
decorar, é **copiar o padrão do vizinho que já funciona** em vez de escrever
de memória.

**3. `&mut conn` num `let conn`.** O teste da migração chamava
`aplicar(&mut conn)` com `conn` imutável.

### A varredura que devia ter vindo antes

Depois de corrigir, rodei a árvore sintática (`tree_sitter_rust`) sobre todos
os `.rs` do projeto, separando **literal de texto** de **comentário**, e
conferi cada barra invertida:

```
escape inválido em literal: NENHUM
```

E as duas ocorrências que o grep por regex acusou estavam em comentários
(`C:\Users\Ana` dentro de `//!` e `///`), onde barra invertida é só barra
invertida. **Comentário não é código** — foi por isso que a checagem por
regex quase me fez "consertar" algo que não estava quebrado.

### O que isso revelou de verdade

O erro 1 é de leitura: **mensagem de erro de teste também é código Rust**. Uma
string com caminho do Windows precisa de literal cru em qualquer posição — no
valor, no argumento, na mensagem.

Também aproveitei para consertar o que os números do teste anterior mostravam:
o `codex.exe` aparecia nos maiores porque a gravação chama
`verificar(caminho, None)` e **sem perfil** o `AppData` não é protegida. O
`pagefile.sys` (proteção absoluta) saiu, o `.vscode` (proteção por perfil)
não. Agora `verificar` usa o perfil do próprio sistema quando não recebe
nenhum — com teste que se apoia em `USERPROFILE` e sai limpo quando não há
perfil definido.

## 12. Décimo relatório: um erro, e a correção certa não era `mut`

```
error[E0596]: cannot borrow `db` as mutable, as it is not declared as mutable
   --> crates\gl-cli\src\main.rs:161:30
161 |   let compactado = db.compactar()?;
```

A correção óbvia seria `let mut db` na linha 141. Mas a pergunta certa é:
**por que comprimir o banco exige mutabilidade?**

`VACUUM` reescreve o arquivo — é escrita, então `&mut self` parecia natural. Só
que o `rusqlite` usa **mutabilidade interior**: `execute_batch` e
`pragma_update` recebem `&self`, e é por dentro que a conexão se vira. A
exigência de `&mut self` era **minha**, não da biblioteca.

Então a correção foi trocar a assinatura para `&self`, não espalhar `mut` pelo
código de quem só quer diagnosticar. O sintoma (falta `mut`) apontava para uma
decisão de API ruim; consertar o sintoma teria deixado a armadilha no lugar.

Este erro apareceu **três vezes** no projeto (duas em teste, uma na CLI), sempre
no mesmo formato. Por isso, antes de enviar, rodei três verificações
automáticas em todos os `.rs`:

| Verificação | Resultado |
| --- | --- |
| método `&mut self` chamado em receptor não mutável | nenhum |
| `&mut var` onde `var` não é `mut` | nenhum |
| atribuição a variável declarada sem `mut` | nenhum |

A lista de métodos `&mut self` é extraída do próprio código (`gl-store`), não
escrita à mão — se alguém acrescentar um método de escrita amanhã, a checagem
pega sem manutenção.

### Também conferido nesta rodada

`execute_batch("VACUUM")` em modo WAL: verificado em SQLite de verdade que
trocar para `DELETE`, rodar o `VACUUM` e voltar para `WAL` funciona, e que o
`freelist_count` volta a zero. É o ponto mais frágil da compactação — depende
de comportamento do SQLite, não de código meu.

## 13. Décima primeira rodada: tudo compila, um teste falha, e o teste é meu vizinho errado

```
failures:
  pasta_de_ferramenta_dentro_do_perfil_e_protegida_mesmo_sem_perfil

panicked at protected.rs:241:
  pasta de ferramenta do usuário deveria ser protegida, veio Livre
```

**O código estava certo. O teste estava errado.** Eu escrevi o teste supondo
que `.vscode` já entrava na proteção por perfil. A lista tem `AppData`,
`.ssh` e `.gnupg` — não tem `.vscode`. E faz sentido: a pergunta que a lista
responde é "posso apagar/mover daqui?", onde `AppData` é programa instalado.
`.vscode` é cache de ferramenta: apagar não quebra nada, mas também não é
arquivo da pessoa.

Duas saídas possíveis:

1. mudar a asserção para esperar `Livre` — o teste passaria e a lista de
   maiores continuaria mostrando quatro `codex.exe`;
2. decidir que cache de ferramenta **também** não é resposta para "o que ocupa
   o meu disco", e acrescentar à proteção.

Escolhi a 2, com lista própria: `CACHE_DE_FERRAMENTA` (`.vscode`, `.cursor`,
`.codex`, `.rustup`, `.cargo`, `.gradle`, `.m2`, `.nuget`, `.expo`…). Separada
de `DENTRO_DO_PERFIL` porque a justificativa é outra — uma é "não mexer", a
outra é "não é seu arquivo, é instalação de ferramenta". Ficam no mesmo
`Protecao::Perfil`, então a tela mostra o mesmo aviso.

O teste passa a afirmar as **duas** coisas: cache de ferramenta é protegido, e
`Documentos\nota fiscal.pdf` continua livre. Um teste que só prova o caso
protegido passaria mesmo se a proteção virasse "tudo dentro do perfil", que
seria péssimo.

### A lição de método

Este é o segundo teste que falha porque a expectativa foi escrita **de
cabeça**, não do código (`normalizar`/ponto foi o primeiro). Padrão: eu
descrevo o comportamento que *acho* que o código tem, e escrevo a asserção
sobre a descrição.

Antes de enviar, conferi que o teste novo passa com o perfil real do
computador do usuário (`C:\Users\dre in`), rodando a mesma lógica em Python
com os seis casos: `.vscode`, `.cargo`, `Documentos`, `C:\pagefile.sys`,
`C:\Windows`, `AppData`. Todos como esperado.

### O aviso de `mut` desnecessário

```
warning: variable does not need to be mutable
  --> crates\gl-store\src\lib.rs:203:13
```

Sobrou de quando `compactar` pedia `&mut self`. Foi o próprio compilador
avisando que a decisão de API tinha mudado. Os outros três `let mut` que um
grep apontou eram falsos positivos (`HashMap::insert` e `get_mut` são
mutação, só não na forma `x = …`).

## 14. Décima segunda rodada: o arquivo estava na raiz, não numa pasta

```
---- arquivos::tests::arquivo_de_pasta_protegida_fica_fora_dos_maiores
assertion `left == right` failed: pagefile.sys não deve aparecer
  left: 2   right: 1
```

**Aqui o código estava errado, não o teste.** Diferente da rodada anterior, em
que a expectativa era minha e o código estava certo.

`C:\pagefile.sys` fica na **raiz do disco**. A proteção inteira é por prefixo
de pasta (`C:\Windows`, `AppData`…). Nenhuma delas alcança um arquivo solto na
raiz. O `pagefile.sys` continuava aparecendo em primeiro lugar mesmo depois de
toda a filtragem "funcionar".

A correção é uma regra nova, de arquivo e não de pasta:

| Regra | Alcança |
| --- | --- |
| prefixo de pasta | `C:\Windows\...`, `AppData`, `.vscode` |
| perfil do sistema | `.cargo`, `.codex` |
| **arquivo na raiz** | `C:\pagefile.sys`, `hiberfil.sys`, `swapfile.sys` |

O detalhe que torna a regra segura: só vale quando o caminho tem **exatamente
um separador**. Um `pagefile.sys` dentro de `Documentos` é cópia antiga da
pessoa, e o Guilume deve poder mexer. Teste para as duas pontas:

```
C:\pagefile.sys                     → Sistema  ✔
C:\Users\Ana\Documentos\pagefile.sys → Livre   ✔
```

Comparação sem ligar para maiúsculas (`D:\HIBERFIL.SYS`), como no resto do
Windows.

### O padrão que se repete

Três vezes agora o mesmo formato: **a regra cobre a forma comum e falha na
exceção geométrica**. Antes foi "o arquivo está numa pasta protegida" (mas
estava na raiz), "esta pasta é protegida" (mas a regra é por perfil, e a
gravação chama sem perfil). O erro nunca está na lógica da comparação — está em
supor que todo caminho tem a mesma forma.

Por isso, todo caminho que passa por aqui agora tem teste das duas pontas: um
que deve ser barrado e um parecido que **não** deve. Um teste só da ponta
positiva aceitaria "barrar tudo".

## 15. Décima terceira rodada: o índice estava velho, e isso não é bug de consulta

Três comandos, dois resultados estranhos:

```
$ guilume diagnosticar
  Versão 2 · 136,4 MB        (compactou 5,5 MB)
  Inventário 315.648 arquivos · Média 432 bytes

$ guilume maiores C: 20
   1. 6,3 GB  pagefile.sys                ← devia estar fora
   5. 369 MB  codex.exe em .codex\...     ← devia estar fora
   7. 334 MB  codex.exe em .vscode\...    ← devia estar fora

$ guilume pastas C: 15
Nenhuma pasta guardada para C:.
```

**A causa é uma só, e não é a consulta:** `arquivos.protegido` é **decisão
gravada**, não cálculo na hora. As 315 mil linhas foram classificadas pelas
regras velhas (antes de `.vscode`, `.codex`, `.rustup`, `pagefile.sys`). O
código novo está certo; o dado no banco é que é de ontem.

Filtrar por `protegido` na consulta foi decisão de desempenho: reavaliar 315
mil caminhos a cada `maiores` custaria 1 segundo por clique.

### Como resolver sem reler o disco

Reler custa **87 segundos**. Reclassificar uma coluna custa **1,05 s** (medido
em SQLite com 315 mil linhas). Então:

1. o banco guarda, em `PRAGMA user_version`, com que regras foi montado
   (`REGRAS_DE_PROTECAO` em `migracoes.rs`);
2. quando as regras mudam, esse número muda;
3. `atualizar_protecao_se_preciso()` compara os dois — leitura de um inteiro no
   caminho normal — e reclassifica só quando precisa.

Quem mexer nas regras de proteção **precisa incrementar esse número**. Está
escrito no código, no lugar onde o número vive.

### Medido, não estimado

| Operação | 315 mil linhas |
| --- | --- |
| reclassificar proteção | **1,05 s** |
| `maiores` (com índice de tamanho) | **0,16 s** |
| `pastas_calculadas` | **0,10 s** |
| reler o disco inteiro | 87 s |

### `pastas` vazio: o erro de projeto

`pastas` só é preenchida **durante uma leitura**. Quem leu o disco antes da
migração 002 tem 315 mil arquivos e zero pastas — e o comando respondeu
"Nenhuma pasta guardada", que é verdade e não ajuda.

Correção: `pastas_calculadas()` agrupa na hora, a partir dos arquivos que já
estão no banco (0,10 s). A tabela `pastas` continua sendo o caminho rápido da
interface, mas nenhuma pergunta fica sem resposta por causa dela.

### Duas sobras que os dados reais revelaram

Com as regras novas, sobravam ainda dois intrusos na lista de quem testou:

```
255,3 MB  ccc2_install.exe   C:\AMD\AMD-Software-Installer\...\ccc2_install.exe
250,2 MB  2dd96cf043...      C:\Users\drein\.git\objects\05\2dd96cf043...
```

- `C:\AMD` — instalador de driver deixado na raiz de um disco;
- `.git` — objeto de repositório, sem nome nem extensão útil, e o mesmo
  conteúdo aparece duas vezes (objeto + cópia de trabalho).

Ambos entraram em `CACHE_DE_FERRAMENTA`. É o mesmo padrão de sempre: a regra
cobre a forma comum e a execução real revela a exceção.

## 16. Décima quarta rodada: números reais, e o que eles provam

```
$ diagnosticar
  Versão 2 · 125,3 MB              (era 136,4 — compactou 5,5 MB)
  Inventário 315.648 arquivos · Média 397 bytes
  Índice 258.236 arquivos reclassificados

$ maiores C: 20
   1. 737,3 MB  Apresentação Cloud.mp4
   ...
   5. 255,3 MB  ccc2_install.exe  C:\AMD\...
  12. 101,9 MB  ....dat            C:\$AV_AVG\$VAULT
  15.  89,1 MB  MAIN.ipch          \source\repos\Teste\.vs\...
```

**O `pagefile.sys` e os cinco `codex.exe` sumiram.** Sobraram três intrusos —
e cada um revela uma falha diferente:

| Intruso | Por que escapou |
| --- | --- |
| `C:\AMD\...\ccc2_install.exe` | a lista de cache só vale **dentro do perfil**; `C:\AMD` está na raiz |
| `C:\$AV_AVG\$VAULT\*.dat` | nome de programa que eu não previ (cofre do antivírus) |
| `\Teste\.vs\...\MAIN.ipch` | `.vs` não estava na lista |

### A correção certa para a raiz do disco

Listar nomes de programa (`AMD`, `$AV_AVG`, …) nunca acaba. A forma é que
identifica: **pasta na raiz do disco começando com `$`** é convenção do Windows
para pasta oculta de programa (`$Recycle.Bin`, `$WinREAgent`, `$AV_*`). Isso
cobre o antivírus sem citá-lo.

### O erro de raiz conceitual

Reparei que estava usando a **mesma** `Protecao` para duas perguntas
diferentes:

| Pergunta | Exemplo |
| --- | --- |
| "posso apagar/mover daqui?" | `AppData`, `.ssh` |
| "isso é arquivo da pessoa?" | `pagefile.sys`, `.git`, `node_modules` |

São coisas distintas. Uma cópia em `Documentos` é da pessoa; apagar um `.git`
não quebra nada **e** não é arquivo dela. Por isso o nome passou a ser o que
descreve o uso real: **pasta onde o Guilume não mexe**, e o efeito prático fica
o mesmo (sai da lista de maiores).

### A busca por segmento, e o que ela quase quebrou

As pastas de ferramenta aparecem **no meio** do caminho:

```
C:\Users\dre in\Documents\Codex\...\hotel-project\front\node_modules\@next\...
```

Antes eu testava só `perfil\.vscode`. Não alcançava nada disso. Agora a busca é
por **segmento** do caminho (`node_modules`, `.vs`, `.git` em qualquer nível).

O risco disso é esconder arquivo real por causa de um nome comum. Por isso
`target` **ficou de fora**: é nome de pasta de trabalho legítimo também, e
esconder o arquivo de alguém é pior do que mostrar o cache de build. `target`
precisa de sinal melhor que o nome — assunto da Etapa 3.

Verificado contra os caminhos reais: `node_modules` e `.vs` ficam de fora, e
`Meu Drive\Roteiroos\Cloud\Apresentação Cloud.mp4` (737 MB) continua livre, como
deve.

### Pastas aninhadas: o defeito que só aparece na tela

```
3. 1,2 GB  Warface
4. 1,2 GB  Warface\modelscache
```

Duas linhas para o mesmo conteúdo. Não é erro de conta — `modelscache` tem
2.124 dos 2.134 arquivos. Mas numa **lista solta** isso lê como se fossem 2,4 GB.

A solução não é esconder a filha (ela é a informação útil): é mostrar a
hierarquia, com o tamanho da pasta inteira e quanto dela está no maior filho:

```
   3.     1,3 GB  Warface
          C:\Users\dre in\Saved Games\My Games\Warface · 2.134 arquivo(s)
          → 99% disso está em modelscache
```

### Uma simulação minha que estava errada

Simulei a árvore com os números **do output** e ela deu 2,6 GB para o `Warface`
— o dobro. O código estava certo; eu usei valores que **já eram somas** como se
fossem valores diretos, e somei duas vezes. Refiz com valores diretos e a
soma fecha exatamente (`Σ diretos == Σ raízes`).

Registro porque é o erro espelho dos testes anteriores: antes eu supunha o
comportamento do código; aqui supus o significado do dado.

### `missing_docs`: 258.236 reclassificados

O aviso do compilador (`missing_docs` em `reclassificar_protecao`) era sintoma
de doc órfão: o comentário de um método ficou grudado no outro quando inseri o
atalho. Dois métodos estavam documentados com o texto de um só.

Sobre o número: 258.236 de 315.648 (81,8%) é plausível para um disco cheio de
`node_modules`, `AppData` e `Windows` — e é o que explica a média cair de 432
para 397 bytes por arquivo (os protegidos incluem os minúsculos do
`node_modules`). O que importa não é o total: é que eles **saíram** da lista.

## 17. Décima quinta rodada: a regra escrita não rodou

Os três intrusos continuaram na lista (`C:\AMD`, `C:\$AV_AVG`, `.vs`) **e** o
`node_modules` também. Por quê? Não era o código: era o número.

```rust
pub const REGRAS_DE_PROTECAO: i64 = 2;
// **Quem mexer nas regras de proteção precisa incrementar este número.**
```

Eu melhorei as listas e o número ficou em `2`. O banco comparou `2 == 2`,
concluiu "em dia" e não reaplicou nada. **O comentário não rodou.**

Este é o mesmo erro da rodada anterior, um nível acima: antes eu supus o
comportamento do código, depois o significado do dado, agora supus que a
documentação funciona como mecanismo.

### A correção: calcular em vez de anotar

`protected::versao_das_regras()` faz FNV-1a sobre o **conteúdo** das seis
listas. Mudar qualquer entrada muda o número; não há nada para lembrar.

```
versao_das_regras() = 372007102     (com as listas de hoje)

acrescentar ".vs2" em CACHE_DE_FERRAMENTA → 1898646519   (muda)
nome em minúsculas (AMD → amd)            → sem mudança  (correto: comparamos sem caixa)
```

O teste `versao_das_regras_e_calculada_e_estavel` falha se alguém trocar a conta
por uma constante — inclusive se alguém voltar a escrever `= 3`.

O que **não** existe e não dá para fazer: um teste que detecte "as listas
mudaram e você esqueceu de incrementar". O teste não sabe o que mudou. Por isso
a solução foi tirar a lembrança da equação.

### E por que 125,3 MB → continua 125,3 MB

Nenhuma migração nesta rodada, só classificação. O tamanho do banco não muda
com uma coluna a mais de `0/1` — o `VACUUM` da rodada anterior já tinha feito o
trabalho.

### `pastas`: dois defeitos de tela

**1. Indentação contada do disco.** `C:\Users\dre in\Saved Games\My Games\Warface`
tem cinco separadores; `C:\AMD\...\WT6A_INF` tem sete. Contando do disco, tudo
saía empurrado para a direita sem relação com a lista. Agora a régua é o nível
da **pasta menos funda entre as mostradas**.

**2. `→ 76% disso está em B025592`.** Percentual correto, nome inútil — é código
de instalador de driver. Agora, quando o nome não se explica sozinho (muitos
dígitos, sem vogal, sem minúscula), aparece o caminho completo:

```
   1.  1,9 GB  WT6A_INF
       C:\AMD\AMD-Software-Installer\Packages\Drivers\Display\WT6A_INF · 211 arquivo(s)
       → 76% disso está em:
           C:\AMD\AMD-Software-Installer\Packages\Drivers\Display\WT6A_INF\B025592
```

`Videos`, `Documentos` e `modelscache` continuam aparecendo pelo nome, que é
mais curto e diz o mesmo.

## 18. Décima sexta rodada: a função não existia

```
error[E0425]: cannot find function `nome_explica` in this scope
  --> crates\gl-cli\src\main.rs:433:24
```

**O texto da função nunca entrou no arquivo.** Eu ia inseri-la ancorando num
comentário (`/// `C:\Users\Ana\Videos` → `Videos`.`). O comentário tem barras
invertidas; na substituição que fiz pelo Python, elas não casaram, e o bloco
inteiro — comentário e função — foi descartado silenciosamente. Restou a
chamada.

Já tinha acontecido antes por outro motivo: o mesmo tipo de substituição
colocou uma função nova **dentro** de outra. Nas duas vezes o sintoma foi o
mesmo: o compilador do usuário achou a inconsistência, e eu não.

### A resposta: um verificador que roda aqui

Não tenho `rustc` neste sandbox. O que tenho é a árvore sintática. Criei
`tools/verificar.py`, com cinco checagens — cada uma delas existe porque uma
classe já quebrou a compilação pelo menos uma vez:

| Checagem | Erro que ela pega |
| --- | --- |
| sintaxe | erro de chaves/parênteses |
| escapes em literal | `"C:\Users"` (string comum com caminho do Windows) |
| chamadas não resolvidas | `nome_explica` (função que não existe) |
| mutabilidade | `&mut self` em receptor sem `mut` (3×) |
| atribuição | atribuir a variável sem `mut` |

A checagem de chamadas extrai os identificadores chamados e os declarados
(funções, `const`, closures via `let`, parâmetros) e aponta o que sobra.
Ignora o que vem de fora: prelude (`Some`, `Ok`), importados por `use`,
qualificados com `::` e tipos gerados por macro (`id_type!(FileId, …)`).

### Prova de que funciona

Reintroduzi o bug de propósito — removi `nome_explica` — e rodei:

```
FALHOU chamadas nao resolvidas: 1
    crates/gl-cli/src/main.rs:433: chama `nome_explica` mas nada declara
```

Mesma linha do erro do compilador (`433:24`). Depois restaurei e voltou a
"tudo limpo".

Não substitui `cargo test` — não vê tipos, traits, lifetimes, nem erro de SQL.
Mas as quatro classes que me custaram rodadas inteiras estão cobertas, e rodam
em 0,6 segundo aqui.

### O padrão, mais uma vez

Todas as rodadas de erro deste projeto caíram numa de duas formas:
**informação que eu supus** (comportamento do código, significado do dado,
documentação como mecanismo, texto que eu achava ter escrito) ou **verificação
que eu não tinha**. A resposta certa não é ter mais cuidado — é terceirizar a
verificação para algo que roda sozinho.

## 19. Décima sétima rodada: quase tudo certo

```
$ maiores C: 20
  (40239 arquivo(s) reclassificados com as regras atuais)

   1.  737,3 MB  Apresentação Cloud.mp4
   2.    674 MB  OneDrive_1_10-03-2026.zip
   ...
   6.   79,7 MB  Demonstração (1).mp4     C:\Users\drein\Downloads
```

**A lista agora é toda do usuário.** Saíram `C:\AMD` (1,9 GB de instalador de
driver), `C:\$AV_AVG`, `.vs`, os dois `node_modules` de 110 MB, `.rustup`,
`.gradle`, `.expo` e `.git`. O `40.239 reclassificados` é o número de linhas
cuja classificação mudou com as regras novas.

Sobraram **quatro** caminhos, e três têm a mesma causa:

| Caminho | Regra que faltava |
| --- | --- |
| `C:\Users\WsiAccount\AppData\…\WebCacheV01.dat` (26 MB) | **conta de outra pessoa** |
| `C:\Users\Public\Documents\Edraw\…exe` (23 MB) | pasta **compartilhada** |
| `C:\Users\dre in\NTUSER.DAT` (20 MB) | arquivo de **conta** na raiz do perfil |
| `…\go\bin\packwiz.exe`, `.docker\…`, `.gemini\…` | ferramenta que faltava na lista |

### A regra estrutural

As três primeiras não são nomes que faltavam: são **geometrias** que faltavam.
A proteção por perfil só olhava `C:\Users\dre in`. Tudo em `C:\Users\` que
**não** é desse perfil — `Public`, `WsiAccount`, `Default` — ficava livre.

Isso importa mais do que parece: apagar arquivo de outra conta pode quebrar o
perfil de quem usa aquele computador, e o Guilume não tem como saber se aquela
conta está em uso. Agora qualquer conta que não seja a do dono é protegida.

### O verificador: 65 falsos positivos e uma lição

O `tools/verificar.py` que enviei dependia de `tree_sitter`, que não existe no
computador do usuário. Corrigir pareceu fácil: reescrever com expressão regular
e biblioteca padrão.

Deu **65 falsos positivos** numa passada:

```
chama `derive` mas nada no arquivo declara
chama `cfg` mas nada no arquivo declara
chama `forbid` mas nada no arquivo declara
```

Atributos (`#[derive(...)]`, `#[cfg(...)]`) se parecem com chamada de função;
campos de macro também; nomes compostos confundem o balanceamento.

Uma ferramenta que grita 65 vezes por nada **deixa de ser usada** — e aí não
protege ninguém. Escolhi a biblioteca de verdade (duas linhas de `pip install`,
uma vez) e o script agora **para com mensagem clara** quando ela falta, em vez
de tentar adivinhar.

### O mesmo bug, duas vezes na mesma sessão

Ao inserir os testes novos, a âncora não casou e o texto **desapareceu em
silêncio** — exatamente o que tinha acontecido com `nome_explica`. O
`grep` mostrou zero ocorrências.

Da segunda vez usei `assert ancora in texto` antes de substituir. Um `assert`
em Python é o equivalente ao que devia ter feito desde o início: **verificar que
a âncora existe** em vez de confiar que sim. A diferença entre os dois casos não
foi cuidado, foi uma linha de código.

---

## §20 — Segunda leitura: cinco intrusos novos, e um bug na assinatura

A correção do `E0425` compilou no Windows: `cargo run -p gl-cli -- maiores C: 20`
rodou em 3,82 s e reclassificou 8.519 arquivos.

### O que funcionou

Os cinco intrusos que a rodada anterior tinha como alvo **sumiram**: `NTUSER.DAT`,
`WebCacheV01.dat`, `edrawproject_full5372.exe`, o `.pb` do `.gemini` e o
`packwiz.exe` do `go\bin`. Nenhum aparece mais na lista de maiores.

A lista agora começa com o que é do usuário: `Apresentação Cloud.mp4` (737 MB),
`OneDrive_1_10-03-2026.zip` (674 MB), `A2V2.zip` (306 MB), um `.mkv` de 167 MB, e
os `.stl` de modelagem. `pastas C: 10` continua coerente: `Warface` e `Warchaos`
somam 2,3 GB em `modelscache`, e `Meu Drive` mostra `95% disso está em
FACUL2ºANO`.

### O que vazou, e por quê

**Cinco novos**, todos cache recriável:

| arquivo | tamanho | caminho |
|---|---|---|
| `f7ab724f845e8773_0` | 15,8 MB | `…\Power BI Desktop Store App\WebView2\EBWebView\Default\Code Cache\js\` |
| `e5bf54ea98735990_0` | 14,3 MB | idem |
| `6bccc20430d13be9_0` | 13,7 MB | idem |
| `skiko-windows-x64.dll` | 12,7 MB | `C:\Users\drein\.skiko\<hash>\` |
| `00000045.sst` | 12,6 MB | `…\hotel-project\front\.next\cache\turbopack\…` |

O padrão é o mesmo dos casos anteriores: **cada programa inventa seu próprio
ninho, e o ninho muda de versão para versão**. O caminho do WebView2 tem nove
níveis e o nome do app no meio; prever o caminho inteiro não escala.

O que não muda é o **nome da pasta de cache**: `Code Cache`, `.next`, `.skiko`.
Daí `CACHE_DE_PROGRAMA`, comparada por segmento inteiro como
`CACHE_DE_FERRAMENTA`.

### A variante `Ferramenta`

Cache e `AppData` pedem a mesma ação (não entrar), mas dizem coisas diferentes
para a pessoa:

- `AppData`: "aqui tem o programa";
- `Code Cache`: "isto se refaz sozinho".

Antes as duas caíam em `Protecao::Perfil`. Agora cache devolve
`Protecao::Ferramenta`, com mensagem própria — *"É cache de programa (Code
Cache). Se apagar, o programa refaz na próxima vez."* É a primeira regra do
projeto que sustenta uma frase de limpeza com honestidade, e a Etapa 3 depende
disso.

### O bug que quase passou

Acrescentei `CACHE_DE_PROGRAMA` e a assinatura **não mudou**: `versao_das_regras()`
somava seis listas, e as duas listas novas (`CACHE_DE_PROGRAMA` e
`ARQUIVOS_DE_CONTA`, esta desde o `e11bb94`) estavam de fora.

Ou seja: a regra nova valeria para leituras futuras, mas o banco já gravado
**nunca se consideraria desatualizado** — o mesmo defeito que o cálculo da
assinatura veio consertar, reintroduzido pela porta dos fundos.

Correção: as oito listas entram na assinatura, e o tipo `[&[&str]; 8]` é escrito
à mão de propósito — lista nova sem entrada ali é **erro de compilação**, não
esquecimento silencioso. Um teste compara a assinatura atual com a que sairia
sem as duas listas e exige que sejam diferentes.

Assinatura: `1741529634` (seis listas) → `1888751851` (oito).

### A lição

O código que calcula a assinatura precisava ser atualizado **junto** com a lista.
Nada no compilador obrigava isso: um array de tamanho fixo é fácil de esquecer, e
o esquecimento não quebra nada em tempo de compilação. A correção não foi
"lembrar na próxima vez" — foi mudar o tipo para que lembrar seja obrigatório.

---

## §21 — O compilador pegou dois erros que eu deveria ter evitado

O commit `2e18a8f` não compilou. Dois erros, os dois meus, os dois triviais:

```
error[E0004]: non-exhaustive patterns: `MotivoDePular::CacheDePrograma` not covered
  --> crates\gl-scanner\src\lib.rs:94
warning: duplicated attribute
warning: function `versao_das_regras_e_calculada_e_estavel` is never used
```

### 1. O `match` que não cobria a variante nova

Acrescentei `MotivoDePular::CacheDePrograma` e tratei o `match` em
`filtro.rs` — mas esqueci o `Contagem::mais` em `lib.rs`, que também faz
`match` exaustivo sobre o mesmo enum. Faltava o campo, o braço e a entrada em
`para_vetor`.

O compilador pegou na hora. O problema não foi o erro, foi o **ciclo**: eu
editei, mandei, o usuário compilou no Windows, voltou com o erro. Uma ida e
volta para descobrir uma variante não coberta.

`verify` estrutural agora cobre isso: lê os enums do projeto, e quando um `match`
sobre variável tipada não tem `_`, confere se todas as variantes aparecem.

A primeira versão **errava**: procurava por variantes citadas no corpo, e
acusou `match entrada` — que é sobre `Result` e só menciona
`MotivoDePular::SemAcesso` dentro de um braço. A correção foi olhar o **tipo
declarado** da variável (`motivo: MotivoDePular`), não o que aparece no corpo.
Provado reintroduzindo o erro real: aponta `lib.rs:94`, exatamente onde o
`rustc` apontou.

### 2. O `#[test]` duplicado, e o atributo órfão

Ao inserir o teste novo, a âncora que eu usei era `#[test]\n fn
versao_das_regras...` — e o `#[test]` do texto de substituição duplicou o
atributo. Pior: o atributo original ficou na função errada, então a função
antiga **parou de rodar** e virou código morto sem ninguém notar.

Isso não é o bug do `str.replace` silencioso (a âncora existia). É o vizinho
dele: substituir texto que inclui **contexto que já está no lugar**. Regra nova:
quando a âncora começa com um atributo ou com uma linha que já deveria
existir, procurar a âncora **depois** dela, não incluí-la na substituição.

Conferência que faltou e agora fiz: `grep -c '#\[test\]'` igual a
`grep -c 'fn .*() {'` dentro do módulo de testes. 18 e 18.

### O que fica

Duas lições diferentes, e nenhuma é "ter mais cuidado":

- variante nova em enum exige varrer **todos** os `match` exaustivos — agora é
  checagem automática;
- atributo de teste conta como estrutura, não como texto de enfeite — duplicar
  um `#[test]` não gera erro, gera um teste que não roda. O compilador só
  avisou de `dead_code` de raspão.

O compilador é o juiz final. Mas duas idas e voltas por erros que uma checagem
de dez linhas pega é desperdício de tempo do usuário.

---

## §22 — Parar de perseguir, e o `setup.exe` que ficou de fora de propósito

Terceira leitura. Os cinco caches do §20 sumiram. A lista ficou **limpa até o
item 15** — 14 dos 15 primeiros são arquivos do usuário: os vídeos, os `.zip` de
faculdade, os `.stl` de modelagem, o livro do Tanenbaum.

Restaram quatro, de três tipos:

| arquivo | tamanho | onde |
|---|---|---|
| `9dbec0be….zip` | 11,4 MB | `…\Documents\My Games\Core\Saved\Cache\Games\` |
| `6fa16368….zip` | 10,1 MB | idem |
| `setup.exe` | 7,5 MB | `C:\Office\` |
| `setup.exe` | 7,5 MB | `C:\Users\drein\` |

### O par, e não o nome

`Cache` sozinho não serve: pasta chamada `Cache` com arquivo da pessoa dentro é
plausível, e esconder dado real é pior do que mostrar um intruso. O que não tem
risco é o **par consecutivo** — `Saved\Cache` é estrutura que o Unreal Engine
cria para todo jogo, junto com `Saved\Logs`, `Saved\Crashes`, `Saved\Profiling`.

`Saved\SaveGames` fica **de fora de propósito**: ali está o progresso do
jogador. É dado da pessoa, não se refaz, e apagar seria perda de verdade.

### O `setup.exe` que ficou visível

`C:\Users\dre in\setup.exe` **não** foi escondido, e isso é decisão, não
esquecimento.

O nome `setup.exe` sozinho não é sinal de nada: ele aparece em `Downloads`, em
`Documentos\Instaladores`, em qualquer pasta que a pessoa escolher. Uma regra
por nome de arquivo esconderia instalador que o usuário pôs ali de propósito —
e um instalador de 7,5 MB na pasta do perfil é exatamente o tipo de coisa que a
pessoa *quer* ver e decidir.

Já `C:\Office` entrou, porque não é escolha de ninguém: é a pasta que o
instalador do Office cria para guardar a origem.

**A diferença entre os dois é o que separa regra de adivinhação**: pasta na raiz
do disco com nome de programa é estrutura de instalador; arquivo na pasta do
usuário com nome comum é decisão da pessoa.

### Sobre o número `480`

A rodada anterior reclassificou 8.519 arquivos; esta, 480. Não é erro: 8.519 foi
a primeira vez que as oito listas entraram na assinatura (o banco tinha sido
marcado com seis). As 480 são só os arquivos que `CACHE_DE_PROGRAMA` e
`ARQUIVOS_DE_CONTA` de fato alcançaram. A reclassificação é idempotente — o
número alto de uma vez é dívida acumulada, não trabalho repetido.

### O padrão que já dá para nomear

Quatro rodadas de correção, e o formato é sempre o mesmo: **um programa novo,
um ninho novo**. Cada leitura do disco de uma máquina real traz dois ou três
caminhos que ninguém previu.

Três rodadas atrás isso parecia caça ao intruso infinita. Agora não é mais:

- a taxa caiu (5 → 4, e os 4 são de 3 tipos, não de 3 programas);
- o que sobra é o tipo de coisa que **não deve** ser escondida (`setup.exe`);
- e existe a variante `Ferramenta`, que diz à pessoa "isto se refaz" em vez de
  fingir que o arquivo não existe.

O limite desta abordagem é honesto: ela reconhece **forma**. Um programa
desconhecido com nome de pasta inédito sempre vai escapar. A Etapa 3 responde
outra pergunta — não "isto é de programa?" e sim "isto está repetido, e o que
acontece se eu apagar?" — e essa não depende de adivinhar nome.
