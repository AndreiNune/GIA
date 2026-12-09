# Etapa 3 — a janela vê o disco de verdade

Até aqui a interface do protótipo mostrava números inventados: `C:\Users\andre`,
393 GB, pastas que não existem. O Guilume lia o disco de verdade, mas a janela não
sabia disso.

Esta etapa liga as duas pontas. A ordem escolhida por quem usa: **primeiro ver**,
depois organizar.

## A peça que faltava

O banco é SQLite local. A janela roda no navegador. Abrir o banco dali exigiria um
servidor no meio — mais uma peça para quebrar e mais uma porta aberta.

A saída foi um **retrato**: `guilume retrato C:` lê o banco e grava
`retrato-C.json` em `apps/prototype/public/`. O `npm run dev` serve esse arquivo, o
navegador busca, a tela desenha.

```
guilume retrato C:        # grava em apps/prototype/public/retrato-C.json
guilume retrato C: /tmp/x.json   # ou onde você quiser
```

### Por que arquivo, e não servidor

O retrato é **somente leitura**. O Guilume escreve, a janela lê. Nenhuma ação da
tela altera o disco ou o banco — isso mantém a regra de ouro do projeto (nada
apaga sem plano visível e confirmação) mesmo enquanto a interface é protótipo.
Uma tela que não tem como apagar não pode apagar por acidente.

## A árvore, e o bug que a soma escondia

Cada pasta tem dois números: `aqui` (os arquivos direto nela) e `total` (`aqui`
mais o total de cada filha). A soma é de baixo para cima, uma passada só.

A primeira versão da busca do pai usava `alvo.len() > filho.len()`. Quando a pasta
procurada **é** a filha (`C:\Users\Ana` dentro de `C:\Users`), os dois têm o mesmo
comprimento, a condição era falsa, e nenhuma subpasta era encontrada.

Resultado: **toda pasta caía na raiz**. A "árvore" virava uma lista achatada.

E o pior: **a soma continuava batendo**. Somar todos os `aqui` dá o mesmo total,
com hierarquia ou sem. O número fechava com o disco e escondia o defeito por
completo. Só apareceu porque rodei a montagem em Python com dados reais e vi
`Downloads` listada na raiz em vez de dentro de `Users\drein`.

O teste `arvore_pendura_subpasta_no_lugar_certo_e_nao_na_raiz` trava isso: confere
a posição das pastas, não só o total.

### A lição

**Um número certo não prova que a estrutura está certa.** Se o único teste fosse
"soma == total do disco", este bug teria passado. O teste agora confere onde cada
pasta aparece.

## O que a tela diz sobre si mesma

Número sem procedência é pior que número nenhum. A tela de Meus espaços mostra:

- há quanto tempo o retrato foi feito ("há 1 hora");
- que nada ali é apagado, só mostrado;
- e, se o arquivo não existir, um aviso claro: *"O Guilume ainda não leu este
  disco. Rode `guilume retrato C:` e recarregue."*

Sem o aviso, a pessoa acharia que aqueles 393 GB de exemplo são dela.

## Instaladores: fora da lista de sugestões

Escolha de quem usa: instalador não aparece na tela de limpeza.

O motivo é o mesmo que deixou `C:\Users\dre in\setup.exe` visível na lista de
maiores: **um `setup.exe` guardado numa pasta é decisão da pessoa**, não sobra do
sistema. Sugestão errada ensina a desconfiar de todas as outras.

O que sai da lista não sai do computador: continua no inventário, e um clique
("Mostrar mesmo assim") traz de volta. A tela avisa que ficaram de fora e por quê
— esconder em silêncio seria pior que mostrar.

## Como o teste sabe que funcionou

O `npm run smoke` agora exercita a árvore com o **retrato de verdade**:

1. abre Meus espaços e confere que "O que ocupa o seu disco" aparece;
2. confere que a tela **não** mostrou "Números de exemplo" (se mostrou, o
   carregamento falhou);
3. clica em `Users`, confere que entrou, clica em `Acima`, confere que voltou;
4. confere que instaladores ficaram fora e que voltam ao pedir.

Cada checagem foi provada por defeito: estraguei o retrato (tirei a árvore) e o
teste apontou os cinco problemas; desliguei a regra de instaladores e o teste
apontou os dois. **Checagem que nunca falha não é checagem.**

## O que ainda não existe

- Ler o disco de dentro da janela (hoje: `guilume retrato` primeiro).
- Ver os arquivos de uma pasta, e não só as subpastas.
- Duplicatas — a próxima peça, e a que rende espaço de verdade
  (`node_modules` de 110 MB repetido em dois projetos).

---

## §2 — "0 pastas catalogadas": a mensagem que mentia

A primeira execução real do `retrato C:` respondeu:

```
(sem pastas guardadas — calculando a partir dos arquivos)

  0 pastas catalogadas
  34,9 GB em arquivos · maior pasta: C:
  3,2 GB livre de 239,1 GB no disco
```

Três problemas, e o do meio é o mais grave.

### 1. O cálculo anunciado não existia

A mensagem dizia *"calculando a partir dos arquivos"*. O código imprimia isso e
**passava direto** — nenhum cálculo. A tela só avisava que ia fazer algo que não
fazia, e o resultado saía vazio.

Este é o pior tipo de defeito do projeto até agora: não quebra, não estoura, e
**afirma com convicção algo falso**. Quem lê acredita que o Guilume tentou.

Agora existe `Db::arvore_dos_arquivos`: deriva a linhagem de cada arquivo
(`C:\Users\Ana\Meu Drive\Form\a.3mf` gera quatro pastas), soma os bytes diretos e
devolve ordenado por caminho. Uma varredura resolve o que a tabela `pastas` não
tem — e a mensagem final diz que as pastas foram derivadas e que `guilume ler`
as guarda.

### 2. `3,2 GB livre de 239 GB`

O espaço livre vem da última vez que os volumes foram listados. O banco do
usuário tem o disco com 3,2 GB livres — possivelmente de semanas atrás, antes de
esvaziar espaço. O número não é errado, é **velho**, e mostrava sem data.

`visto_em` já estava gravado desde a primeira migração. Agora o retrato leva a
data, e a tela mostra *"medido há 14 dias"* — não para alarmar, para informar.

### 3. Dois números diferentes, e a distância entre eles importa

| número | o que é |
|---|---|
| 34,9 GB catalogados | o que o Guilume **leu** e sabe explicar |
| 236 GB usados | o que o Windows **mede** |

A diferença não é erro: `guilume ler C:` sem `tudo` pula `Windows`, `Program
Files`, `AppData`. A tela antes mostrava a barra de 236 GB e a lista de 34,9 GB
como se falassem da mesma coisa.

Agora, quando a leitura cobre menos de 90% do disco em uso, a tela diz:

> O Guilume leu 34,9 GB (15% do disco em uso). Os outros 201 GB estão em pastas
> que a leitura não alcançou — rode `guilume ler C: tudo` para incluir as do
> sistema.

Escolher um dos números e chamar de total seria mais bonito e mais falso.

### O aviso de `unused_mut`

`let mut db` no `retrato` não precisava de `mut`: `atualizar_protecao_se_preciso`
recebe `&self`. Tirei — e o comentário no lugar explica por que os outros dois
`mut db` da CLI (em `volumes` e `ler`) **precisam** ficar: eles chamam
`salvar_volumes` e `gravar_itens`, que mudam o banco.

### Como o teste sabe

O smoke test agora lê o retrato e compara: se a árvore cobre menos de 90% do
disco em uso e a tela **não** avisa, falha. Provado desligando o aviso:

```
✗ leitura cobre só 32% do disco e a tela não avisa
```

E confere que a tela não mostra texto de máquina como `dia(s)`.

Testes novos em `gl-store`:
`arvore_dos_arquivos_deriva_pastas_quando_a_tabela_esta_vazia` (apaga `pastas`
de propósito, para exercitar o caso real) e
`arvore_dos_arquivos_vem_ordenada_por_caminho` (a filha antes da mãe é o que
impede o bug do §23 pelo outro lado).

---

## §3 — 63,3 GB num disco de 239 GB: a soma dupla

Com a derivação funcionando, o comando respondeu:

```
44.430 pastas catalogadas
63,3 GB em arquivos · maior pasta: C:\Users
```

44.430 pastas está certo. `63,3 GB` não.

### A aritmética

A rodada anterior, sem pastas, dizia `34,9 GB`. Esta diz `63,3 GB`, com o mesmo
banco e nenhum arquivo novo.

**63,3 = 34,9 + 28,4.** O mesmo conteúdo, contado duas vezes.

### A causa

Duas fontes de verdade para a mesma pergunta:

| quem | como decidia "onde este arquivo está" |
|---|---|
| `arvore_dos_arquivos` | pelo **caminho** (`C:\Users\Ana\a.txt` → `C:\Users\Ana`) |
| `bytes_soltos_na_raiz` | por **`pasta_id IS NULL`** |

A tabela `pastas` estava vazia quando o banco foi gravado, então `pasta_id` é
`NULL` em quase todos os arquivos. Para `bytes_soltos_na_raiz`, aquilo era "tudo
solto na raiz": 34,9 GB. Para a árvore, os mesmos arquivos estavam dentro de
pastas: 28,4 GB. A raiz somava os dois.

Reproduzido em SQLite com quatro arquivos: método antigo dava **1,67 GB** para um
conjunto de **0,85 GB**; método novo fecha em 0,85 GB.

### A correção

`bytes_soltos_na_raiz` passou a usar a **mesma** regra da árvore —
`pasta_de(caminho).is_none()`. Duas fontes para a mesma pergunta sempre acabam
discordando; a saída é ter uma.

### O defeito permanente que estava por baixo

O `ON CONFLICT(volume_id, caminho) DO UPDATE` de `gravar_itens` atualizava nome,
tamanho, data — e **não** `pasta_id` nem `protegido`.

Consequência: quem leu o disco com a tabela `pastas` vazia ficava com `NULL` em
tudo, e **reler o disco nunca consertava**. O defeito era permanente, e nem
`guilume ler C:` nem `guilume ler C: tudo` resolveriam.

Provado em SQLite, dois estados:

```
SEM a correção: pasta_id=None  pastas.tamanho=0     ← não consertou
COM a correção: pasta_id=1     pastas.tamanho=1000  ← consertou
```

O gatilho `arquivos_ajustam_na_pasta` já tratava `UPDATE OF pasta_id`: ele move a
soma de uma pasta para a outra. Faltava só a coluna ser reescrita.

### Testes novos

- `arquivo_nao_e_contado_duas_vezes_entre_pasta_e_raiz` — monta o banco antigo
  (`DELETE FROM pastas` + `pasta_id = NULL`) e exige que a soma das pastas mais
  os soltos dê exatamente o total dos arquivos;
- `arquivo_solto_na_raiz_entra_na_conta` — o outro lado: `C:\setup.exe` precisa
  aparecer, senão a árvore fica menor que o disco;
- `reler_o_disco_conserta_pasta_id_nulo` — relê e exige `pasta_id` preenchido.

### A lição

`63,3 GB` era um número plausível. Não passava do tamanho do disco, não era
negativo, não quebrava nada. Só estava errado por um fator de dois.

O que o pegou não foi um teste, foi a **comparação entre duas execuções**. Um
número sozinho não denuncia erro; dois números da mesma coisa, sim.

## §4 — 64 segundos para montar a árvore

A terceira execução do mesmo comando terminou assim:

```
(sem pastas guardadas — derivando dos arquivos já lidos)
```

e nada mais. Sem erro, sem mensagem, sem prompt de volta. Parecia travado.

Não estava. Estava **lento**, e o número só apareceu quando o problema foi
medido fora do programa que trava.

### Onde estava o tempo

Três suspeitos, dois inocentes:

| Etapa | 315 mil arquivos / 44 mil pastas | Veredito |
|---|---|---|
| `arvore_dos_arquivos` (SQLite) | 0,81 s | inocente |
| `bytes_soltos_na_raiz` (2ª varredura) | 0,10 s | inocente |
| `montar_arvore` (em memória) | **64,3 s** | culpada |

O banco não era o problema; a montagem em memória era 80 vezes mais lenta que
tudo o mais junto. E a montagem não faz nada de caro — só pendura uma pasta na
outra.

### A causa

Para cada pasta, a função procurava o pai **descendo a árvore desde a raiz**:

```rust
fn achar_mut(...) -> Option<&mut NoDaArvore> {
    if no.caminho == caminho { return Some(no); }
    for filho in &mut no.filhos {
        if let Some(achado) = achar_mut(filho, caminho) { return Some(achado); }
    }
    None
}
```

Cada pasta nova refazia o caminho inteiro desde a raiz. Com 44 mil pastas
aninhadas, isso é da ordem de **dois bilhões de comparações de `String`** —
quadrático, e invisível no código de 6 linhas.

O detalhe que resolve: **a lista de pastas já vem ordenada por caminho**. Em
ordem de caminho, a mãe aparece sempre antes das filhas. Então basta uma pilha
de ancestrais: a mãe de uma pasta de profundidade `p` está na posição `p - 1`
da pilha. Nada de busca.

### O resultado

| | antes | depois |
|---|---|---|
| 44 mil pastas | 64,3 s | **0,07 s** |

Medido, não estimado: a simulação roda as duas versões sobre a mesma lista de
caminhos e compara a estrutura resultante e a soma total. O total confere
(`44.007.500` bytes nos `44.001` nós).

A montagem usa **índices** em vez de nós aninhados durante a passagem, e
aninha de trás para frente no fim. Duas tentativas anteriores foram
descartadas: um contador em `thread_local` (sem sentido para o problema) e uma
montagem recursiva que clonava subárvores inteiras (quadrática em memória, o
mesmo defeito com outra roupa).

### Por que o teste não mede tempo

Um teste que falha porque a máquina de CI estava ocupada é pior que teste
nenhum. O teste novo mede o **defeito de estrutura**: 2.022 pastas em 10 ramos
de 200 níveis, e ele exige que a raiz do disco tenha um único filho (`Users`)
e que a árvore desça mais de 190 níveis. Se a busca do pai voltar a errar, as
pastas caem na raiz e o teste vê isso pelo formato da árvore, não por um
cronômetro.

### O que ficou de fora

A linha `unused_mut` na primeira execução apontava para `let db` — corrigido
junto. O comando ainda não imprime progresso durante a montagem; com 0,07 s
não faz falta, mas se a árvore voltar a ficar lenta o usuário vai ver a mesma
tela silenciosa de antes. Uma linha de progresso seria mais honesta que o
silêncio.

## §5 — O comando que a tela mandava rodar não existia

Quem abria a árvore com a leitura cobrindo 15% do disco lia isto:

> rode `guilume ler C: tudo` para incluir as do sistema.

O comando não existe. `ler` recebe o disco e **ignora o resto dos argumentos**
em silêncio — nada de erro, nada de aviso. Pior: não haveria como implementá-lo
como prometido, porque `Filtro::avaliar` devolve `MotivoDePular::Sistema` para
`C:\Windows` sem consultar nenhuma opção. Pastas do sistema são puladas
**sempre**, e por um bom motivo: somar 42 GB de `Windows` em "espaço que dá
para liberar" seria mentira.

Ou seja, a instrução mandava a pessoa fazer algo impossível, e o programa não
dizia que era impossível — só não fazia. A pessoa tentava, não acontecia nada,
e concluía que o programa estava quebrado.

A tela agora explica a **razão**, em vez de prometer um caminho que não há. E o
smoke ganhou uma checagem que falha se o texto `ler C: tudo` voltar a aparecer:
instrução falsa é pior que instrução nenhuma.

### O mesmo problema no terminal

O `retrato` imprimia:

```
  44.430 pastas catalogadas
  34,9 GB em arquivos · maior pasta: C:\Users
  3,2 GB livre de 239,1 GB no disco
```

Três números certos e uma conclusão errada. `34,9 GB` num disco de 239 GB
sugere um disco quase vazio. O que faltava era a linha que fecha a conta:

```
  Fora da leitura: 201,0 GB (85%) — Windows, Program Files e dados de programas,
   que o Guilume não abre de propósito: não são seus para apagar.
```

`34,9 + 201,0 = 235,9 GB`, que é exatamente o usado do disco (`239,1 − 3,2`).
O número passa a ter onde se encaixar.

De passagem, a mesma linha tinha `(medido há 3 dia(s))` — o `dia(s)` que a
janela já não mostrava. Agora o terminal escreve `dia` e `dias`.

### O padrão

É o terceiro problema desta etapa que não era de conta, e sim de **texto**: a
mensagem "0 pastas" (§2), a soma dupla que gerava um número plausível (§3) e a
instrução impossível (§5). Nenhum quebrava o programa. Todos faziam a pessoa
entender a situação errada — e o custo disso é a confiança no resto.

## §6 — 239 GB num disco de 222 GB

O usuário abriu o Explorer e comparou com o que o Guilume dizia:

| | Windows | Guilume |
|---|---|---|
| total de `C:` | **222 GB** | 239,1 GB |
| livre em `C:` | **2,36 GB** | 3,2 GB |

Nenhum dos dois números batia. E o erro não era pequeno: 17 GB a mais no
total, e o livre — o número que mais importa num disco com 1% de folga —
inflado em 35%. Na direção que faz a pessoa relaxar.

### De onde vinha

`DiscoDoRetrato.total` e `livre` eram lidos da tabela `volumes`, e essa
tabela só é reescrita quando `ler` roda. O retrato mostrava **a última
leitura**, não o disco.

A própria estrutura já sabia que isso ia acontecer: existe um campo
`visto_em` gravado junto, e a janela mostrava `medido há 14 dias` em letra
pequena, embaixo, como rodapé. O programa tinha a informação de que o número
era velho e a colocava no lugar de menor destaque possível.

### A correção

`retrato` mede o disco na hora (`gl_platform::listar()` →
`GetDiskFreeSpaceExW`, a mesma chamada que o Explorer faz). Custa uma
chamada ao sistema numa tela que já levou 0,07 s só para montar a árvore.

A escolha virou função pura, `espaco_do_disco`, com dois testes:

* número ao vivo existe → usa ele, e a data é agora;
* disco sumiu no meio (pendrive, HD externo) → cai no banco, **e a data é a
  da leitura antiga**, para a tela poder dizer que envelheceu.

O terminal passou a dizer a origem em vez de deixar o número solto:

```
  3,2 GB livre de 239,1 GB no disco (medido há 14 dias — pode ter mudado)
```

`medido agora` quando é agora; `pode ter mudado` quando não é. Não é
detalhe: `3,2 GB livres` e `2,36 GB livres` mudam a decisão de instalar
alguma coisa.

### Por que passou tanto tempo

Porque o número **era plausível**. 239,1 GB cabe num disco de 256 GB, 3,2 GB
é pouco mas não absurdo, e a árvore — a parte que a etapa estava construindo
— estava certa. O que pegou foi a comparação com o Explorer, o que o próprio
usuário fez.

É o mesmo padrão do §3: um número sozinho não denuncia erro. Dois números da
mesma coisa, sim.

## §7 — Apagar 5 GB e o número não descer

`ler` grava o que encontrou, mas **nunca apagava o que não encontrou mais**.
O código dizia, com todas as letras:

> Quem sumiu do disco **não** é apagado — fica com `lido_em` antigo, e a
> Etapa 3 decide o que fazer com isso.

Estamos na Etapa 3. E a decisão estava em aberto havia tempo demais para um
efeito tão concreto: **todas as somas leem a tabela**, então arquivo apagado
continua ocupando espaço na conta. Apagar 5 GB e rodar `ler C:` de novo não
devolvia os 5 GB ao número.

Reproduzido com SQLite real, com a consulta exata do programa:

```
leitura 1 somou: 5200
leitura 2 somou: 5200   <- 5000 do arquivo apagado continua aqui
somando só o que foi visto na leitura 2: 200
```

Um disco com 200 bytes de verdade somando 5,2 GB. É o §3 outra vez — número
plausível, erro invisível — com causa diferente.

### O conserto

`pastas.lido_em` existia e nunca era escrito. Agora cada leitura carimba as
pastas que vê, e no fim da varredura o `ler` apaga o que ficou para trás:

```sql
DELETE FROM arquivos WHERE volume_id = ? AND (lido_em IS NULL OR lido_em < ?);
DELETE FROM pastas   WHERE volume_id = ? AND (lido_em IS NULL OR lido_em < ?);
```

Três detalhes que fazem a diferença:

1. **A ordem importa.** Arquivos antes de pastas: o gatilho
   `arquivos_saem_da_pasta` desconta o tamanho da pasta ao apagar o arquivo,
   então a soma em `pastas` já está certa quando a pasta sair. Provado com
   SQLite: `8000 → 3000`, batendo com a soma real dos arquivos.
2. **O instante é o do começo da varredura**, não o do fim. Uma leitura de
   disco real leva minutos; usar o relógio do fim apagaria o que foi lido no
   começo.
3. **Ctrl+C não apaga nada.** A limpeza só roda se a varredura chegou ao fim.
   Uma leitura interrompida não pode tratar o que faltou ver como apagado.

O `ler` agora diz o que saiu:

```
  1.204 arquivo(s) e 118 pasta(s) saíram do disco desde a última leitura
```

### O que isso significa para o número

Depois desta mudança, `34,9 GB` passa a significar **o que existe agora**, não
"o que já existiu desde a primeira leitura". As duas fontes de verdade do §3
continuam valendo: o banco guarda o que o Guilume viu, e `livre`/`total` vêm
do disco medido na hora. A diferença entre eles é o que está fora do alcance
da leitura — e agora também deixa de ser inflada por arquivos mortos.

## §8 — 85% do disco "fora da leitura", e sem endereço

Com a medição ao vivo funcionando, o `retrato` passou a dizer:

```
  2,5 GB livre de 239,1 GB no disco (medido agora)
  Fora da leitura: 201,7 GB (85%)
```

Correto e inútil. **85% do disco num número, sem dizer onde.** A frase que
acompanhava — "Windows, Program Files e dados de programas" — era um chute:
somando `Windows` (~42 GB), `Program Files` (~26 GB) e `ProgramData` (~10 GB)
chega-se a ~78 GB, muito longe dos 188 GiB reais. Dezenas de GB sem endereço.

### A conta que não fechava

| | GiB |
|---|---|
| usado no disco | 220,4 |
| catalogado | 32,5 |
| **fora** | **187,9** |
| Windows + Program Files + ProgramData | ~78 |
| **sem explicação** | **~110** |

Um número de 85% que não se decompõe é pior que nenhum: dá a impressão de
que o programa sabe mais do que sabe.

### A correção

A leitura agora **mede** cada pasta que barra, e guarda por motivo:

```
  Fora da leitura:
     41,2 GB  pastas do sistema
     26,3 GB  pastas de dados de programas
      1,7 GB  pastas de cache de programas
     69,2 GB  no total
```

Três decisões de custo, porque medir não é de graça:

1. **Depois da varredura principal, não durante.** Medir dentro do
   `filter_entry` congelaria a barra de progresso enquanto `C:\Windows` é
   percorrido — e barra parada é o §4 outra vez.
2. **Limite de 40 GB por pasta.** Acima disso a medição custaria mais que a
   leitura inteira, e a resposta honesta é "não sei". A pasta continua na
   contagem, só não entra na soma.
3. **Aviso próprio durante a medição**, com o caminho na tela — não o texto do
   andamento normal.

### O que isso revela

A soma medida (~69 GB nas amostras acima) fica **abaixo** dos 188 GiB de
diferença. Ou seja: existem dezenas de GB que não estão nem no índice nem em
pasta barrada. As explicações prováveis são `pagefile.sys`/`hiberfil.sys`
(invisíveis, ocupam o espaço, não aparecem em pasta), snapshots do Windows e
arquivos que a leitura não alcançou por permissão.

Isso não é um bug a consertar agora — é o programa passando a **mostrar o
tamanho da própria ignorância**, que é diferente de preencher o número com um
palpite.

## §9 — "pastas do sistema: 208 MB" num disco com 40 GB de Windows

A medição das pastas barradas estreou no disco real e produziu isto:

```
  Fora da leitura:
       20,5 GB  pastas de dados de programas
        6,1 GB  pastas na nuvem
      208,2 MB  pastas do sistema
      199,5 MB  pastas de cache de programas
         27 GB  no total
```

`C:\Windows` tem **~42 GB**. A linha diz 208 MB. A pasta **não foi medida** —
passa do limite de 40 GB — e o valor simplesmente não entrou na soma. A maior
pasta do disco desapareceu em silêncio, e a lista ficou com cara de completa.

Foi eu que pus o limite, na versão anterior deste mesmo dia, justificando:
"acima disso a resposta honesta é não sei". Só que "não sei" virou "não
aparece", e as duas coisas são muito diferentes.

### O conserto

`medir_pasta` passou a devolver três coisas em vez de `Option<u64>`:

| | |
|---|---|
| `Tamanho(u64)` | medida |
| `GrandeDemais` | passa do limite — **conta e aparece**, sem número |
| `Nada` | vazia ou ilegível |

E a saída ganhou a linha que faltava:

```
  Fora da leitura:
       20,5 GB  pastas de dados de programas
        6,1 GB  pastas na nuvem
      208,2 MB  pastas do sistema
      199,5 MB  pastas de cache de programas
         27 GB  no total
               1 pasta(s) grande(s) demais para medir (pastas do sistema)
               — e é aí que está a maior parte do espaço
```

### A conta que ainda não fecha, e o que passou a ser dito

`27 GB` medidos contra `224 GB` fora da leitura. A diferença **não é erro de
conta**: `pagefile.sys`, `hiberfil.sys`, pontos de restauração e a área de
sistema ocupam espaço que não aparece como arquivo nem em pasta. O `retrato`
agora diz isso em vez de deixar o número solto:

```
  Fora da leitura: 224,2 GB (95%) — pastas que o Guilume não abre:
   Windows, Program Files, dados de programas e nuvem.
  Rode `guilume ler C:` para ver quanto desses 224,2 GB está em cada tipo
   de pasta. O resto é pagefile, hibernação e área de sistema,
   que nem o Explorer mostra como arquivo.
```

Além disso, a medição passou a desistir **sem alarme falso**: antes um erro de
permissão no meio de `C:\Windows` devolvia um número parcial como se fosse o
total. Agora devolve `Nada`.

### Dois relógios que podiam apagar tudo

A limpeza do §7 compara `lido_em < comecou_em`. O `comecou_em` vinha do
`SystemTime` do processo; os carimbos vêm do `strftime('%s','now')` **do
SQLite**. Duas fontes de tempo para uma comparação de ordem.

Se divergirem — fuso, NTP acertando o relógio no meio de uma leitura de
minutos, hora do Windows errada — a comparação inverte e a limpeza apaga o que
acabou de ser gravado. O sintoma seria "li 8.004 arquivos e o banco ficou com
0". Passou a usar `Db::agora_do_banco()`, que pergunta a hora à mesma fonte que
escreve os carimbos. Uma fonte só torna a divergência impossível.

### O susto que era o sistema funcionando

A leitura reportou:

```
  307.644 arquivo(s) e 0 pasta(s) saíram do disco desde a última leitura
```

Parece catástrofe. É o §7 funcionando: `307.644 + 8.004 = 315.648`, exatamente
o total da leitura anterior. Os 307 mil arquivos **não saíram do disco** —
saíram do alcance da leitura, porque os commits desta etapa passaram a barrar
`AppData` inteiro e caches de programa. As 44.430 pastas viraram 1.648 pela
mesma razão.

A mensagem estava errada para o caso. "Saíram do disco" descreve uma coisa; o
que aconteceu foi "deixaram de ser lidos". Corrigido: o texto agora diz
**"saíram do índice"** e, quando houve pastas puladas, avisa que parte disso
continua no disco.

## §10 — Os dois testes que falharam

Rodar `cargo test` pela primeira vez na etapa devolveu 9 verdes e 2 vermelhos.
Os dois vermelhos valem mais que os 9 verdes.

### `arvore_ordena_do_maior_para_o_menor_em_todo_nivel`

```
left:  "Grande"
right: "Windows"
```

O teste montava uma árvore com `C:\Users`, `C:\Users\Ana\Pequena`,
`C:\Users\Ana\Grande` e `C:\Windows` — e **esqueceu `C:\Users\Ana`**.

Sem a mãe, as duas netas ficam órfãs, e o código as pendura na raiz de
propósito (órfã descartada sumiria da soma, o defeito do §3 outra vez). A raiz
ficou com quatro filhos em vez de dois, ordenados por tamanho:
`Grande, Windows, Pequena, Users`.

**O código estava certo; o teste estava errado.** Ele não media o que dizia
medir. Corrigido: inclui `Ana`, e as contas agora conferem byte a byte
(`Users` = 1 + 100 + 10 + 9.000 = 9.111, `Windows` = 5.000, `Users` primeiro).

Vale registrar o primeiro `assert` que escrevi ao corrigir: `users.total ==
9_110`. Errado por **1 byte** — esqueci o próprio byte de `Users`. Peguei
calculando em Python antes de commitar, não lendo o diff.

### `ajuda_alinha_as_descricoes_na_mesma_coluna`

```
left: {23, 24}
```

Este pegou um defeito **de verdade**, na saída:

```
  retrato C: [arquivo]  salva o que há no disco para a janela abrir
  diagnosticar         onde ficam os dados e o estado do banco
```

`retrato C: [arquivo]` tem 20 caracteres; os outros comandos caberiam em 19. A
coluna era 23 e só ele ficava um espaço à direita. Ninguém vê isso olhando a
tela — o teste viu.

A coluna passou a ser **24** (2 de recuo + 20 do comando mais longo + 2 de
separador), e o teste confere o valor exato em vez de "todas iguais a 23".

### O que isso ensina sobre os testes

Um teste que falha pode estar certo sobre o código, certo sobre o teste, ou
errado sobre os dois. A diferença só aparece lendo o valor real que o `rustc`
imprime — `left: "Grande"` diz em uma linha o que eu levaria meia hora
tentando deduzir.

E os 9 verdes não provam nada sobre os testes que nunca rodaram nas rodadas
anteriores: até este momento, 28 testes escritos na etapa nunca haviam
executado uma linha.

## §11 — A armadilha do `\` no fim da linha

O `cargo test` voltou com um vermelho só:

```
esperava ao menos 8 comandos
```

Zero comandos encontrados. O texto do `ajuda` estava todo lá — só que **sem o
recuo**.

Dentro de um literal de Rust, `\` no fim da linha apaga o newline **e todos os
espaços do começo da linha seguinte**:

```rust
"abc\
   def"   //  ==  "abcdef"
```

Era por isso que o `AJUDA` original usava `\x20` em cada espaço inicial:

```rust
"\x20 volumes              lista os discos…\
 \x20 ler C:               lê o disco…"
```

Ao alinhar as colunas (§10), eu reescrevi o bloco com espaços literais e
apaguei todos de uma vez. O diff ficou bonito — `  volumes`, `  ler C:` — e o
programa passou a imprimir a lista de comandos colada na margem esquerda.

### Por que o teste não pegou na hora

Ele pegou. O problema é que ele dizia `>= 8`, e a sabotagem que eu tinha feito
transformou 9 comandos em 8 — passou. **Um número mínimo não detecta perda de
um item.**

Agora o teste exige **9 exatos**, e o `tools/conferir_ajuda.py` interpreta o
literal do Rust (tratando `\n`, `\x20`, `\"` e a continuação de linha) e roda a
mesma verificação **sem compilador**. Ele entrou no `verificar.py` como a
checagem "texto do ajuda":

```
FALHOU texto do ajuda: 1
    ajuda: esperava 9 comandos, achei 8 (literal perdeu o recuo?)
```

### A lição

Foi o segundo erro causado pela mesma classe: **string multilinha em Rust tem
regras próprias**, e nenhuma ferramenta que eu tinha as conhecia. O
`verificar.py` checava sintaxe (a string era sintaticamente válida), checava
escape de barras (§8, outro tropeço), e mesmo assim o conteúdo saiu errado.

Uma string que parece certa no fonte e outra coisa no binário precisa de
execução, não de leitura. Sem `cargo test`, eu teria commitado a ajuda
quebrada e só descobriria quando alguém digitasse `guilume ajuda`.

## §12 — O teste que tentou ocupar 40 GB

`cargo test` voltou com dois vermelhos, os dois no mesmo lugar:

```
called `Result::unwrap()` on an `Err` value:
Os { code: 112, kind: StorageFull, message: "Espaço insuficiente no disco." }
```

O teste queria verificar a decisão "pasta acima do limite não é medida". Para
isso criava um arquivo de 40 GB assim:

```rust
let f = fs::File::create(&arquivo).unwrap();
f.set_len(LIMITE_DE_MEDICAO + 1).unwrap();
```

O comentário que escrevi dizia: *"`set_len` não escreve os bytes, só declara o
tamanho"*. É verdade no Linux (arquivo esparso). **No Windows, `set_len`
aloca.** O teste tentou ocupar 40 GB num disco com 2,3 GB livres.

Três coisas erradas de uma vez:

1. o teste dependia do espaço livre da máquina — num disco vazio passaria,
   neste falha, e o resultado não diz nada sobre o código;
2. o comentário afirmava um comportamento que não se sustenta na plataforma
   em que o teste roda;
3. o número mágico (40 GB) veio da constante de produção, quando o teste só
   precisava de *algum* limite pequeno.

### A correção

O limite passou a ser **parâmetro**:

```rust
fn medir_pasta(raiz: &Path, f: impl FnMut(usize)) -> Medida {
    medir_pasta_ate(raiz, LIMITE_DE_MEDICAO, &mut f)   // produção
}

fn medir_pasta_ate(raiz: &Path, limite: u64, f: &mut dyn FnMut(usize)) -> Medida
```

O teste usa 1 KB. E verifica os dois lados — com limite 1 KB a pasta é
`GrandeDemais`, com limite 10 KB é `Tamanho(2048)` — o que prova que a decisão
depende do limite e não do caminho.

O segundo teste deixou de simular o disco e passou a verificar o que o
`Resultado` carrega: a pasta aparece em `grandes_sem_medida` e **não** entra na
soma de `bytes_pulados`.

### Um `.pyc` no repositório

O `git pull` mostrou isto no diff:

```
create mode 100644 tools/__pycache__/conferir_ajuda.cpython-311.pyc
```

Arquivo binário gerado por Python, commitado por um `git add -A` meu. Removido,
e a causa fechada em dois lugares: `__pycache__/` e `*.pyc` entraram no
`.gitignore`, e o `verificar.py` liga `sys.dont_write_bytecode` antes de
importar o `conferir_ajuda` — nem gera.

### O que os dois casos têm em comum

Os dois são sobre **teste que não mede o que diz medir**. O do §10 esqueceu a
pasta-mãe e passou a medir órfãs. Este tentou criar 40 GB e mediu o disco. Um
teste verde que não testa nada é pior que teste nenhum: ele compra confiança
sem entregar garantia.

E o `.pyc` é o mesmo tema por outro ângulo: o `git add -A` não distingue o que
eu quis commitar do que apareceu na árvore. "Tudo" inclui lixo.

## §13 — Quatro testes verdes em Linux, vermelhos no Windows

O `cargo test` finalmente chegou ao `gl-store` e devolveu quatro vermelhos, todos
de `maiores`:

```
index out of bounds: the len is 0 but the index is 0
pagefile.sys não deve aparecer   left: 0  right: 1
```

As listas voltavam **vazias**. Em nenhum dos quatro o defeito estava onde o
erro apontava.

### A causa

`gravar_itens` classificava a proteção assim:

```rust
let protegido = !verificar(Path::new(&item.caminho), None).e_livre();
```

`None` no perfil não significa "sem perfil". Significa **"descubra o perfil
sozinho"** — `verificar` cai em `pasta_do_usuario()`, que devolve a conta de
**quem está rodando o programa**.

Na máquina do usuário isso é `C:\Users\drein`. Os testes gravam
`C:\Users\Ana\A\grande.mkv`. A regra de "outra conta do computador" dispara:
`Ana` não é `drein`, logo o arquivo é de outra pessoa, logo é protegido. Todos
eles. `maiores(..., incluir_protegidos: false)` filtra `protegido = 0` e não
acha nada.

### Por que passava antes

Duas razões que se somam:

1. **os testes nunca rodavam** — o `cargo test` parava no `gl-cli`, que
   falhava primeiro (§10, §11);
2. **em Linux eles passavam por acidente** — `pasta_do_usuario()` devolve
   `None` quando `USERPROFILE` não existe, e sem perfil a regra de conta não
   se aplica. `C:\Users\Ana` ficava livre.

Teste verde na máquina de quem escreveu e vermelho na de quem usa é o pior
tipo de teste: ele compra confiança sem entregar garantia, e a fatura chega do
outro lado.

### A correção

`gravar_itens_para(volume_id, itens, perfil)` recebe o perfil; `gravar_itens`
delega com `None` e mantém a assinatura antiga.

O scanner passou a mandar o perfil **que ele já tinha** no `Filtro` — e isso
não é só arrumar teste. Antes, o `Filtro` decidia o que percorrer usando o
perfil certo, mas a gravação reclassificava com `pasta_do_usuario()`. Ler um
disco externo (`E:\Users\Ana\…`) marcaria tudo como conta alheia, mesmo que o
`Filtro` tivesse entrado nos arquivos. **Duas fontes para a mesma decisão**
— o defeito do §3 outra vez, agora sobre "de quem é este arquivo".

Os testes usam um perfil declarado (`C:\Users\Ana`) em vez de herdar o da
máquina, e um teste novo fixa os dois lados:

* dono é `Ana` → o arquivo aparece;
* dono é `OutraPessoa` → o arquivo fica fora.

### O que isso ensina

Os quatro erros apontavam para `maiores`. A causa estava três camadas abaixo,
na classificação feita na gravação — e só era visível numa plataforma em que
`pasta_do_usuario()` devolve algo.

Foi a primeira vez que os testes antigos do `gl-store` rodaram no Windows. O
`cargo test` que eu vinha pedindo desde o começo não era formalidade: era a
única coisa capaz de ver isto.

## §14 — Primeira vez que a suíte inteira roda no Windows

```
gl-cli       11
gl-core      29
gl-gui        0
gl-platform   27
gl-scanner    33
gl-store     52
gl-theme     13
             ---
unidades    165
doc-tests     6
             ---
TOTAL       171 passed; 0 failed
```

Zero vermelhos. Zero avisos.

Duas coisas que só apareceram porque o `cargo test` finalmente atravessou o
workspace inteiro:

**O `gl-theme` tem 13 testes e nunca foi mencionado.** Ele sempre esteve no
workspace; simplesmente nunca chegava a rodar, porque a compilação parava
antes. Uma suíte inteira — contraste, paleta, cores de assunto — verde há
meses sem que ninguém visse o resultado.

**Os 52 testes do `gl-store` passam no Windows.** O `gl-store` tem 52, um a
mais que os 51 que eu vinha contando: o teste novo do perfil explícito (§13).
Até hoje, todos os testes do banco só tinham rodado em Linux — e é justamente
ali que `pasta_do_usuario()` devolve `None` e esconde a classe de defeito do
§13.

### O caminho até aqui

| passo | verdes | vermelhos |
|---|---|---|
| `cargo test` parava no `gl-cli` | — | compilação |
| liberado o `gl-cli` | 147 | 4 |
| perfil explícito na gravação | 138 (+1 novo) | 13 de compilação |
| `gravar()` devolve `Result` | **171** | **0** |

O salto de 147 para 171 não é só a correção dos quatro: são os 13 do
`gl-theme` e os doc-tests, que nunca tinham sido executados nem contados.

### A lição que fica

Eu vinha tratando `cargo test` como formalidade — "roda aí e me manda o
erro". Não é. **É a única coisa no projeto que olha o código pronto com olhos
de fora.** Enquanto ele parava no primeiro crate, cinco dos sete estavam sem
verificação nenhuma, e um deles (`gl-store`) tinha um defeito de plataforma
esperando a primeira execução no Windows.

O `verificar.py` cobre o que dá sem compilador. Mas o que dá sem compilador é
justamente o que não precisa de compilador.

## §15 — O primeiro comando que age: `abrir`

Até aqui o Guilume só olhava. `maiores` lista, `buscar` procura, `pastas` soma
— e nada acontece no disco. Este é o primeiro comando que **faz**: ele abre a
pasta no Explorer com o arquivo selecionado.

```text
guilume maiores C: 20
guilume abrir C: 3         # abre o 3º daquela lista
```

> `guilume` é o nome do binário, mas ele só existe no PATH depois de
> `cargo install --path crates/gl-cli`. Numa cópia do repositório sem
> instalação, o mesmo comando é
> `cargo run -p gl-cli -- abrir C: 3`.

### Por que abrir e não apagar

O disco onde o Guilume mais vai rodar tem **2,3 GB livres de 222 GB**. Um bug de
exclusão ali não apaga um arquivo: apaga a margem de erro do Windows.

Antes de qualquer ação destrutiva existir, a passagem *índice → caminho real*
precisa estar provada. Abrir o Explorer exercita exatamente essa passagem —
ler um caminho do banco, conferir que ainda existe no disco, entregar ao
sistema — e erra sem consequência. É o menor passo que ainda é um passo.

### O que ele mudou na arquitetura

`gl-platform/abrir.rs`, seguindo a divisão que o crate já tinha:

| parte | onde | testável em qualquer máquina |
|---|---|---|
| decidir o que abrir | `alvo_para_abrir` | **sim** (5 testes) |
| falar com o Windows | `abrir_alvo` | não |

`alvo_para_abrir` confere o caminho no disco antes de qualquer coisa. Entre a
leitura do disco e o clique podem ter passado dias: o índice diz que o arquivo
existe, o disco diz que não. Quem manda é o disco — e o erro é `NotFound`, com
o caminho na mensagem, que é o mesmo erro que o resto do projeto já usa para
"estava no índice e não está no disco".

### Dois defeitos pegos antes do `rustc`

**1. `guilume abrir C: 0` abria o primeiro arquivo.** O código usava
`numero.saturating_sub(1)`, que transforma `0 - 1` em `0`. A pessoa pedia nada
e o programa entregava um arquivo, em silêncio. Agora é `checked_sub`, e zero
cai na mensagem de uso.

Foi a simulação em Python que pegou, não a revisão: eu tinha escrito o teste
afirmando `lista.get(0usize.saturating_sub(1)) == None`, o que é **falso** —
`lista[0]` existe. O teste estava errado do mesmo jeito que o código.

**2. Três cópias do "9 comandos".** O número vivia em `crates/gl-cli/src/main.rs`,
em `tools/conferir_ajuda.py` e em `tools/verificar.py`. Ao acrescentar o
décimo comando, duas cópias acusaram e uma terceira quase passou. Agora
`ESPERADOS` e `COLUNA` vivem só em `conferir_ajuda.py`, e o `verificar.py` lê
de lá — provado por sabotagem (mudar `ESPERADOS` para 11 faz o `verificar.py`
acusar).

### A checagem que precisou aprender `#[cfg]`

`verificar.py` acusou `abrir_alvo` duplicado em `abrir.rs`. Ele estava errado:
as duas funções são `#[cfg(windows)]` e `#[cfg(not(windows))]`, mutuamente
exclusivas, e o `rustc` aceita.

A primeira correção foi **pior que o problema**: passei a usar o texto do `cfg`
como escopo, e com isso uma função **sem** `cfg` deixou de conflitar com uma
com `cfg` — sabotagem que passou verde. Item sem `cfg` existe sempre, logo
conflita com todas as variantes. Corrigido, e provado com três sabotagens:

| sabotagem | antes | agora |
|---|---|---|
| dois `#[cfg(windows)]` | acusava | acusa |
| duplicata sem `cfg` | **passava** | acusa |
| `cfg(not)` removido, sobra sem `cfg` | **passava** | acusa |

Sabotagem que passa verde não é sabotagem: é teste que não testa.

### §15.1 — Verificação no Windows

```
gl-cli       13   (+2)   abrir_numera_a_partir_de_um
gl-core      29          abrir_nao_troca_a_lista_que_maiores_mostra
gl-gui        0
gl-platform   32   (+5)   os 5 de `alvo_para_abrir`
gl-scanner   33
gl-store     52
gl-theme     13
             ---
unidades    172
doc-tests     6
             ---
TOTAL       178 passed; 0 failed
```

+7 testes, e nenhum vermelho na primeira compilação — diferente das duas
últimas vezes, em que o `rustc` pegou `E0596` e `E0599`. A diferença não foi
sorte: foi a simulação em Python do `checked_sub`/`saturating_sub` e a
conferência dos tipos (`FileRecord.caminho` é `PathBuf`, `normalizar_letra`
devolve `Result<String>`) antes de mandar.

Fica a conta, para não virar lenda: das três rodadas de hoje, as duas que
falharam eu mandei sem simular; a que passou eu simulei.

**Ainda não exercitado:** o `abrir` nunca abriu um Explorer de verdade. Os
testes cobrem a decisão (`alvo_para_abrir`), não a casca (`abrir_alvo`).
A casca é `Command::new("explorer.exe")` com `.spawn()` — sem `wait()`,
porque o Explorer devolve código 1 mesmo quando abre normalmente. É o tipo de
código que só se confirma com um dedo no teclado:

```text
cargo run -p gl-cli -- maiores C: 10
cargo run -p gl-cli -- abrir C: 3
```

Se o Explorer abrir com o arquivo selecionado, o caminho está provado. Se não
abrir nada, o suspeito é o argumento `/select,` colado no caminho — e é o
único lugar da Etapa 3 em que o comportamento do Windows não é conhecido pelo
código, só pela documentação.

### §15.2 — O Explorer abriu Documentos

O primeiro teste real do `abrir`, no disco de verdade:

```powershell
cargo run -p gl-cli -- abrir C: 3
412,7 MB  spawn-gargoyle-...zip
  C:\Users\drein\Meu Drive (andreimain1224@gmail.com)\FACUL2ºANO\...

e abriu a pasta Documentos no Explorador de Arquivos.
```

O caminho estava certo — o programa o imprimiu inteiro e correto. O que falhou
foi o que ele **entregou ao Explorer**.

#### A causa: o Rust, não o Windows

```rust
Command::new("explorer.exe")
    .arg(format!("/select,{}", arquivo.display()))
```

`std::process::Command` aplica as regras de `CommandLineToArgvW`: quando um
argumento tem espaço, ele põe **o token inteiro** entre aspas.

```text
queríamos:  /select,"C:\Users\drein\Meu Drive (...)\x.zip"
ele passou:  "/select,C:\Users\drein\Meu Drive (...)\x.zip"
```

O Explorer **não** usa `CommandLineToArgvW`: ele lê a linha crua e procura
`/select,` no início. Com a aspa na posição 0, não reconhece a chave — e o que
ele faz com argumento que não entende é abrir a pasta padrão. Documentos.

Duas convenções de aspas diferentes, no mesmo fio. O erro não estava em nenhuma
das duas: estava em assumir que eram a mesma.

#### A correção

`CommandExt::raw_arg`, que anexa o texto **sem cotação nem escape**:

```rust
use std::os::windows::process::CommandExt;

cmd.raw_arg(parametros_do_explorer(alvo));
```

É o par correto para um programa que lê a linha crua, e é estável desde o Rust
1.62 — o projeto já pede 1.76.

A montagem da linha é uma função pura (`parametros_do_explorer`) com quatro
testes, porque é a parte que errou. E um quinto teste guarda a decisão: se
alguém trocar `raw_arg` por `arg`, o formato continua certo e a **entrega** é que
volta a embrulhar tudo entre aspas — o defeito voltaria sem o teste de formato
notar.

#### Duas tentativas erradas antes desta

1. **`ShellExecuteW` por FFI.** Parecia a resposta, e o `rustc` respondeu
   `E0432: no ShellExecuteW in Win32::UI::Shell` — a função não está onde eu
   supus no `windows-sys` 0.52. Mais uma feature, mais `unsafe`, mais um nome
   de constante que muda entre versões.
2. **`SHOpenFolderAndSelectItems`.** A API "certa" para o problema. Exigia
   `ILFindLastID` + `ILRemoveLastID` + um ponteiro que vive dentro de outro —
   três oportunidades de bug de memória em `unsafe` que não compila fora do
   Windows.

As duas foram para o lado de fora da biblioteca padrão quando a resposta estava
**dentro** dela, desde 2021. O sintoma que me devia ter alertado: eu estava
escrevendo `unsafe` para resolver um problema de aspas.

#### O caminho errado que eu tomei

`SHOpenFolderAndSelectItems` é a API "certa" para isso e eu comecei por ela. No
meio, percebi que precisava de `ILFindLastID` mais `ILRemoveLastID` mais um
ponteiro que vive dentro de outro — três oportunidades de bug de memória, em
código `unsafe` que não compila fora do Windows, para resolver um problema de
**aspas**.

Voltei atrás. A regra que passou a valer: **trocar uma string por três
ponteiros crus só se paga quando a string é o problema, e não a citação dela.**
Aqui era a citação.

#### Confirmado no disco de verdade

```powershell
cargo run -p gl-cli -- abrir C: 3
C:\Users\dreim\Meu Drive (...)\FACUL2ºANO\Modelos\Meus Modelos\Spawn
```

A pasta do `spawn-gargoyle`, exatamente a que o `maiores` mostrou na linha 3.
Com a correção do `raw_arg` o Explorer passou a receber a linha que o programa
quis mandar.

Uma observação sobre o que este teste **não** prova: ele confirma que a pasta
certa abre. Não confirma que o arquivo aparece **selecionado** dentro dela —
isso depende do Explorer e só se vê olhando a janela. Fica registrado como
"abre na pasta certa", que é o que foi verificado, e não mais que isso.

#### O que ficou sem prova

A casca (`raw_arg` + `spawn`) só roda no Windows e não tem teste. O que está
provado é a montagem da linha, que é onde o erro estava.

## §16 — O motivo que ninguém produzia

Antes de ler o `B:` (931 GB), uma varredura do código encontrou isto:

```rust
MotivoDePular::OutroVolume => "atalhos para outro disco",
```

`OutroVolume` **existia, era somado no resumo, era impresso na linha de
"fora da leitura"** — e nenhuma linha do programa o produzia. Rodei o grep: as
únicas referências eram as três que copiavam o contador para o resumo.

### Primeiro eu errei o diagnóstico

Afirmei que isso fazia o resumo dizer "0 atalhos para outro disco" e mentir.
**Não faz.** Todas as listas do resumo terminam em `.filter(|(_, n)| *n > 0)`,
então um motivo sem ocorrência nunca aparece. A linha não mente: ela
simplesmente não existe.

O defeito real é mais estreito:

> Pastas que o `walkdir` pula por serem link (símbolo ou junção) **desaparecem
> sem aparecer em nenhuma linha**: não contam como sistema, nem como cache, nem
> como sem acesso, nem como nada.

### Segundo eu errei o mecanismo

Afirmei que `follow_links(false)` não impede atravessar uma junção do Windows.
**Está errado.** Em Rust, `FileType::is_symlink` é verdadeiro tanto para symlink
quanto para junção, e o `walkdir` usa exatamente isso:

```rust
let is_normal_dir = !dent.file_type().is_symlink() && dent.is_dir();
```

A junção é pulada corretamente. Quem tem o problema de atravessar é Python
(`os.path.islink` é falso para junção) — foi por isso que a pesquisa encheu de
issues de Python e nenhuma de Rust.

### O que faltava

Uma linha no `filter_entry`, que é chamado para a entrada **antes** de ela ser
descartada:

```rust
if e.path_is_symlink() {
    puladas.mais(MotivoDePular::OutroVolume);
    barradas.borrow_mut().push((e.path().to_path_buf(), MotivoDePular::OutroVolume));
    return false;
}
```

`path_is_symlink` não depende de `follow_links` — é propriedade da entrada, não
do alvo. E o `barradas` já alimenta a segunda passada que mede o tamanho, então
o resumo passa a dizer **quanto** o atalho esconde, não só que existe.

### Por que isso importa no B:

No C: foram 1.390 pastas e 11,7 GB: nenhuma junção relevante. O B: tem 656 GB
de projeto — é onde ficam `bazel-out`, `node_modules` linkado e pasta apontando
para outro disco. Se houver vinte, o resumo passa a dizer vinte.

### O teste, e os dois defeitos dele

O teste cria duas pastas temporárias separadas: `lido/` (a raiz) e `fora/alvo`
(o alvo do link). Então verifica quatro coisas: o link foi contado em
`OutroVolume`, não foi contado em nenhum outro motivo, o conteúdo do alvo ficou
fora de `bytes`, e o tamanho do que ficou fora foi medido.

Duas versões erradas antes desta:

1. **Uma função com dois blocos `#[cfg]` dentro.** Não compila: os dois blocos
   viram expressões em sequência e a função deixa de devolver `bool`. Virou
   duas funções completas, uma por sistema — mesmo padrão do `abrir_alvo`.
2. **O alvo do link dentro da raiz.** Aí o `dentro.txt` era lido de qualquer
   jeito, pelo caminho real, e `assert_eq!(r.bytes, 100)` falharia com 5100. O
   alvo tinha de ficar fora para o assert significar algo.

O segundo foi pego simulando o teste em Python antes de mandar — a mesma
simulação que pegou o `saturating_sub` do `abrir`.

### Se o link não puder ser criado

No Windows sem Modo de Desenvolvedor, `symlink_dir` falha. O teste imprime um
aviso e **retorna sem falhar**. Pular é honesto; passar em silêncio fingindo
que testou, não. Fica registrado que no seu Windows este teste pode não exercer
nada na primeira execução — e nesse caso o defeito continua sem prova até você
ligar o Modo de Desenvolvedor.

## §17 — "Não abriu. Tente de novo" — e o erro real que ficou no caminho

Antes de ler o `B:`, o comando falhou:

```text
Lendo B:… (Ctrl+C interrompe sem estragar nada)
O arquivo de dados do Guilume não abriu. Tente de novo em alguns segundos.
```

O `diagnosticar`, rodado logo depois, abriu o mesmo banco sem dificuldade:

```text
Banco    C:\Users\drein\AppData\Local\Guilume\guilume.db (existente)
Versão   2 · 3,5 MB em disco
```

Então o banco abria. O erro acontecia **depois**, na primeira gravação — e a
mensagem o apagava.

### A causa: o texto existia e era descartado

```rust
fn erro_banco(e: rusqlite::Error) -> Error { Error::Storage(e.to_string()) }
```

O `to_string()` do rusqlite carrega a causa exata: `disk I/O error`,
`database is locked`, o código estendido. E então:

```rust
Self::Storage(_) => "O arquivo de dados do Guilume não abriu. Tente de novo…"
```

O `_` é onde a causa morre. A única coisa que a pessoa recebe é uma frase que
não diz o que houve — e um conselho que não resolve nenhum dos casos possíveis:
"tente de novo" não conserta disco cheio, arquivo somente-leitura, nem WAL
órfão.

É o mesmo defeito do `index out of bounds` do §13, em outra roupa: **o programa
sabe, e escolhe não contar.** O custo é sempre o mesmo — rodadas inteiras
gastas em adivinhação.

### O que foi corrigido

**1. A causa chega à tela.**

```text
Não foi possível usar o arquivo de dados do Guilume.
  Detalhe: disk I/O error (code 522)
```

Frase humana na frente, detalhe técnico embaixo. Dois testes: um garante que a
causa aparece, outro que uma causa vazia não deixa `Detalhe:` pendurado — este
segundo foi escrito depois de simular e ver que falharia.

**2. `diagnosticar` testa a gravação, não só a abertura.**

```text
Gravação      ok
```

`Db::testar_gravacao` faz `CREATE TABLE` + `INSERT` numa transação e desfaz com
`rollback`. Tabela `TEMP` não serviria: vive em memória e passaria mesmo com o
banco em disco cheio. E tem de ser desfeita — diagnóstico não deixa resíduo.

Com isso, o próximo `diagnosticar` responde sozinho a pergunta que gastou esta
rodada.

### O que ficou sem resposta

**A causa da falha original.** Não sei se foi disco cheio, arquivo travado ou
WAL órfão — porque o programa não contou. É honesto dizer isso: a correção
torna a próxima ocorrência diagnosticável, não explica a primeira.

O que se sabe: `diagnosticar` na sequência funcionou, e `volumes` também. Então
o estado do banco agora aceita uso — a condição que quebrou era passageira ou
dependia de algo que a leitura faz e os outros comandos não fazem.

### §17.1 — Verificação no Windows

```
gl-cli       13
gl-core      31   (+2)  erro_de_banco_mostra_a_causa_e_nao_so_uma_frase
gl-gui        0         erro_de_banco_vazio_nao_imprime_detalhe_vazio
gl-platform   36
gl-scanner    34   (+1)  link_e_contado_como_outro_volume_e_nao_como_pasta_do_sistema
gl-store     54   (+2)  testar_gravacao_escreve_e_desfaz
gl-theme     13         testar_gravacao_em_banco_somente_leitura_falha
             ---
unidades    181
doc-tests     6
             ---
TOTAL       187 passed; 0 failed
```

E o `diagnosticar` no disco real:

```text
  Banco         C:\Users\drein\AppData\Local\Guilume\guilume.db (existente)
  Versão        2 · 3,5 MB em disco
  Inventário    8.004 arquivos indexados
  Gravação      ok
  Proteção      pastas do sistema protegidas
```

`Gravação ok` é a linha nova. Ela responde sozinha a pergunta que gastou
uma rodada inteira: o banco abre **e** aceita escrita.

**O teste do link rodou de verdade.** Não caiu no aviso de "não pôde criar
link": o Windows do usuário permitiu `symlink_dir`, e o teste passou por todas
as quatro asserções — contado em `OutroVolume`, não contado em nenhum outro
motivo, conteúdo do alvo fora dos bytes, tamanho medido. A correção do §16
está provada no sistema onde ela vai rodar.

### O que ficou sem resposta, de novo

A causa da falha original do `ler B:` continua desconhecida. O banco estava
bem antes (`diagnosticar` funcionou) e está bem agora. Se a leitura falhar de
novo, a mensagem passa a dizer por quê — mas esta primeira ocorrência fica
sem explicação, e é melhor registrar isso do que inventar uma.

## §18 — `strftime` devolve texto

A primeira leitura do `B:` parou na primeira linha:

```text
Não foi possível usar o arquivo de dados do Guilume.
  Detalhe: Invalid column type Text at index: 0, name: strftime('%s','now')
```

**A mensagem de erro do §17 funcionou.** Sem ela seria outra rodada de
adivinhação; com ela, a causa estava na tela.

### O defeito

```rust
self.conn()
    .query_row("SELECT strftime('%s','now')", [], |r| r.get::<_, i64>(0))
```

`strftime('%s', …)` devolve **TEXTO**. Todos os modificadores de `strftime`
produzem string — `%s` não é exceção. E `r.get::<_, i64>` não converte sozinho:
falha com `Invalid column type Text`.

Correção:

```sql
SELECT CAST(strftime('%s','now') AS INTEGER)
```

### Por que ninguém viu antes

A função `agora_do_banco` **não tinha teste**. Foi escrita, virou a primeira
linha de `ler_disco` — antes de qualquer gravação — e a falha esperou a
primeira leitura real para aparecer.

Isso significa que o `ler C:` de semanas atrás rodou com uma versão anterior
dessa linha. A regressão entrou quando o "agora" passou a vir do banco em vez
do `SystemTime`, e nada a pegou porque:

* os testes do `gl-store` não chamavam `agora_do_banco`;
* os testes do `gl-scanner` usam `Db::em_memoria()`… que também passaria pela
  mesma linha. Mas nenhum teste de scanner chama `ler_disco` de verdade — eles
  exercitam `Leitura`, que não pede o "agora".

Duas lacunas que se encaixavam: o banco não testava a função, a leitura não era
testada de ponta a ponta.

### Os dois testes novos

1. **`agora_do_banco_devolve_inteiro_de_verdade`** — confere que o valor é
   plausível (depois de 2020, antes de 2100) e que não anda para trás entre
   duas chamadas. Um segundo de 1970 seria conversão errada, não sucesso.
2. **`agora_do_banco_bate_com_o_carimbo_que_a_propria_leitura_grava`** — a
   razão de existir da função: o número dela é comparado com o `lido_em` que o
   SQLite grava. Se as duas expressões discordarem em tipo ou escala, a limpeza
   apaga o que acabou de ser gravado.

### E uma checagem do `verificar.py` estava errada

Ao mexer no arquivo, o verificador acusou **20 falsos positivos** de
mutabilidade. A causa:

```python
re.search(r"let\s+(mut\s+)?(\w+)\s*(?::[^=]+)?=", linha)
```

O regex não entende **destructuring**. E o padrão deste arquivo é
`let (mut db, v) = banco_com_disco();` — que ele nunca registrava. Como o
dicionário de nomes atravessa o arquivo inteiro, um `db` registrado sem `mut`
num teste contaminava todos os seguintes.

O `rustc` sempre aceitou essas linhas: o código estava certo, a checagem é que
estava errada. Corrigida para entender `let (mut a, b)` e `let mut x`, e provada
com duas sabotagens — agora acusa quando o `mut` realmente falta, nos dois
formatos.

## §19 — "173% disso está em Videos"

A saída do `pastas B:` mostrou:

```text
 9.   29,7 GB    Videos          B:\Arquivos\Videos
11.   17,1 GB  Arquivos          B:\Arquivos
      → 173% disso está em Videos
```

Uma filha **maior que a mãe**, e um percentual acima de 100. Impossível — e foi
o único sinal visível: o resto da lista continuava plausível.

### O defeito

`pastas_calculadas` devolve **apenas** pastas que têm arquivo diretamente
dentro. A soma da árvore fazia:

```rust
if let Some(entrada) = somas.get_mut(&pai) {
    entrada.0 += bytes;
}
```

Quando a mãe não estava em `somas` — porque só tem subpastas — a filha era
engolida **em silêncio**. `if let Some` sem `else` é onde o dado desaparece.

Consequência maior que o percentual: o total das pastas da raiz ficava menor
que o disco. Era parte dos ~265 GB que eu não conseguia fechar entre o índice
(667,2 GB) e o espaço usado do volume.

### Duas correções, e uma delas o teste pegou

**1. Criar as pastas ancestrais.**

Antes de somar, toda pasta ancestral entra em `somas` com zero. Pasta que só
tem subpastas passa a existir na árvore.

**2. Iterar sobre `somas`, não sobre `arvore`.**

Esta foi descoberta pelo **próprio teste**, depois de escrita:

```text
B:\Projetos                     = 0            ← errado
B:\Projetos\Ragnarok            = 4000000000
```

O laço percorria `arvore`, mas `B:\Projetos` foi criado no bloco novo e não
está em `arvore`. A avó existia e nunca era visitada. Corrigido iterando sobre
as chaves de `somas`.

### Um diagnóstico que estava errado

Primeiro eu afirmei que a causa era a **ordem**: `arvore.iter().rev()` sobre uma
lista ordenada por tamanho não garante "filha antes da mãe".

Simulei 20.000 combinações: **a ordem nunca muda o resultado.** A lista vem
ordenada por tamanho, `rev()` põe as menores primeiro, e isso por acaso é a
ordem certa — uma filha menor que a mãe é processada antes dela.

A ordenação por profundidade ficou, porque é a ordem **provada** certa e não
depende de acidente. Mas não era o defeito. Registro porque eu quase documentei
uma explicação falsa em comentário de código, com confiança.

### Os dois testes

* `soma_atravessa_pasta_que_so_tem_subpasta` — mãe com 1 GB direto e filha de
  10 GB com neta de 5 GB: `Videos = 15`, `Arquivos = 16`, e a asserção explícita
  de que **filha ≤ mãe**.
* `soma_cria_a_pasta_que_nao_tem_arquivo_direto` — a avó aparece com o valor
  certo. Este é o que pegou o defeito da iteração.

## §20 — `.git` contado como "dados de programas"

O resumo do `ler B:` mostrou:

```text
  3 pasta(s) sistema · 195 dados de programas · 67 cache · 1 sem acesso
```

195 contra 67 é uma proporção estranha. Um disco cheio de projetos tem
`node_modules`, `target`, `__pycache__` e `.git` — coisas que **se refazem**,
não "os dados dos programas instalados".

### O defeito

`CACHE_DE_FERRAMENTA` (`.vscode`, `.cargo`, `.git`, `.vs`, `node_modules`,
`__pycache__`, `.docker`, …) devolvia:

```rust
return Protecao::Perfil(segmento.to_string());   // errado
```

`Perfil` vira `MotivoDePular::DadosDePrograma`. `Ferramenta` vira
`CacheDePrograma`. A lista sempre foi de cache, mas rotulava como perfil.

Consequência: `.git` entrava em "dados de programas", e o balde
`CacheDePrograma` existia na contagem **mas esta lista nunca o produzia** —
mesma classe de defeito do `OutroVolume`, um balde que está lá e nunca enche.

### A correção mudou a mensagem, e isso importa

Trocar a categoria sozinho fazia `.git` dizer:

> É cache de programa (.git). Se apagar, o programa refaz na próxima vez.

**Isso é falso.** `.git` não se refaz; apagar perde o histórico. `node_modules`
se refaz com `npm install`; `.git` não. Então a mensagem agora é por caso:

```text
.git                → "o histórico se perde — não se refaz"
node_modules, .cargo → "o programa refaz na próxima vez"
```

O teste `git_do_projeto_e_cache_de_ferramenta_e_nao_dado_de_programa` assere
os três: categoria, ausência de "refaz na próxima" para `.git`, e presença de
"refaz" para `node_modules`.

## §21 — os "265 GB sem explicação" não existiam

Por uma tarde eu tratei o B: como tendo 265 GB desaparecidos. A conta que eu
fazia era:

```text
960 GB usados − 667,2 indexados − 28 barrados ≈ 265 GB
```

**Estava errada em dois pontos, e os dois eram meus:**

1. **1 TB não são 1024 GB.** O Windows reporta tamanho **decimal** (1000 GB);
   a interface mostra GiB (931), que eu li como 960 e usei como se fosse GB.
2. **"Usado" já é `total − livre`.** Eu peguei o usado de um lugar e o total de
   outro e tratei os dois como a mesma coisa.

A conta certa:

```text
total   1000,0 GB
livre    295,3 GB
usado    704,9 GB      ← 1000,0 − 295,3

indexado 667,2 GB
barrado   28,0 GB
explicado 695,2 GB     ← 667,2 + 28,0

resto      9,7 GB      ← 1,4% do usado
```

1,4% num NTFS de 1 TB com 2,26 milhões de arquivos é **normal**: MFT, tamanho de
cluster arredondado e metadados. Não havia espaço perdido.

### A lição que virou código

O número absurdo sobreviveu porque **eu** fazia a conta de cabeça. Agora o `ler`
fecha a conta na tela:

```text
  A conta do disco:
     704,9 GB  usado de 1000,0 GB
     667,2 GB  está no índice
      28,0 GB  ficou fora da leitura, medido
       9,7 GB  sem explicação (1,4% do usado)
```

E o aviso "mais que 2%: alguma pasta ficou grande demais para medir" só aparece
quando o buraco passa de 2% — abaixo disso são clusters e arredondamento, e
acusar isso mandaria a pessoa caçar um problema que não existe.

Também trata o caso **inverso**: compressão do NTFS e arquivos esparsos fazem a
soma dos tamanhos lógicos passar do espaço ocupado. Sem essa linha, o resto
negativo viraria zero em silêncio.

`conta_do_disco` é função pura, testada com os números reais do B: e com os dois
casos de borda (soma maior que o usado; `livre > total`).

## §22 — a indentação inventava hierarquia

Depois da correção do §19, o `pastas B: 15` passou a mostrar números coerentes
(`Arquivos` 38,6 GB > `Videos`, `Downloads` 166,2 GB = Ubuntu 97,3 +
Portabilidade 57,0 + ~11,9 soltos). Mas a **leitura** da lista enganava:

```text
   2.  144 GB  SteamLibrary
   4.  111,8 GB    Warhammer 40,000- Darktide
```

`Warhammer` aparece recuada dentro de `SteamLibrary`. **Não é filha dela** — está
em `B:\GAMEPASS\Warhammer 40,000- Darktide`. O pai `GAMEPASS` não está entre as
15 maiores, então não aparece na lista; e a indentação, calculada pela
profundidade até a raiz do disco, recuou a pasta mesmo assim.

O recuo sugeria uma árvore que a lista não mostra. Mesma classe do "173%": um
número/texto plausível que afirma algo falso.

### A correção

`recuo_no_mostrado(caminho, mostrados)` conta **quantos ancestrais aparecem na
lista**, e para de subir no primeiro que não aparece. Sem o pai visível, a pasta
é raiz do que se está mostrando e não recua.

```text
   2.  144 GB  SteamLibrary
   4.  111,8 GB  Warhammer 40,000- Darktide     ← sem recuo
```

O caminho completo continua impresso abaixo de cada linha, então a informação
não se perde — só deixa de ser insinuada errado.

### O teste que passou a falhar

`cache_de_ferramenta_no_perfil_e_protegido_mesmo_sem_perfil` afirmava
`Protecao::Perfil` para `.vscode\extensions\…\codex.exe`. Depois do §20 virou
`Ferramenta`, e o teste quebrou.

O teste estava certo em espírito e preso ao detalhe errado: o defeito original
era o `codex.exe` **aparecer na lista**, e isso depende de `!p.e_livre()`, não da
categoria. Agora ele assere `!e_livre()` e aceita `Perfil | Ferramenta`.

Vale registrar por que isso passou no meu ambiente e falhou no Windows:
`verificar(caminho, None)` resolve o perfil do sistema no topo da função. No
sandbox `pasta_do_usuario()` devolve `None`, o teste dava `return` cedo e **nunca
exercitava** o código. Só o Windows o executou.
