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
