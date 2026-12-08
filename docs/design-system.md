# Sistema de design do DiskMind

Duas versões, um vocabulário — e o usuário pode trocar a cor principal, o tom
do fundo, os cantos, o tamanho do texto e a cor de cada assunto (ver
`docs/aparencia.md`). Todo componente lê **tokens semânticos**; nenhum
componente conhece cor literal. As paletas abaixo são o **ponto de partida**;
o restante é derivado em tempo de execução.

* Protótipo web: `apps/prototype/src/theme/tokens.css`
* Tema egui: `crates/dm-theme/src/palette.rs` + `tokens.rs`
* Mostruário interativo: rota **Sistema de design** no protótipo

---

## 1. As duas versões

| | Clara | Escura |
| --- | --- | --- |
| Base | branco | preto (`#08080A`) |
| Acento | azul-céu, do pálido ao profundo | dourado, do âmbar ao palha |
| Uso do acento | fundos tonais, ação, foco | **só** marca, ação, foco, destaque |
| Texto principal | `#0C2238` | `#F4F1E9` |
| Contraste | ≥ 7:1 | ≥ 7:1 |

**Por que o dourado não vira fundo grande:** amarelo saturado em área grande
cansa a vista e derruba a sensação de profundidade. Na versão escura ele marca
onde a ação está — botão primário, item ativo, anel de foco, número de
destaque. As superfícies escalam de `#08080A` a `#1C1C21`, quase sem cor.

**Por que o azul pode ser fundo na versão clara:** o azul-céu tem baixa
saturação nos tons pálidos (`--brand-50`…`--brand-200`), então serve como
superfície. A escala vai do azul pálido (fundos) ao azul profundo (texto de
marca e ação), que é o que produz as “transições de tonalidade”.

## 2. Escalas

Clara — azul-céu:

| token | hex | uso típico |
| --- | --- | --- |
| brand-50 | `#F0F8FF` | fundo tonal de card |
| brand-100 | `#DCEFFF` | hover suave |
| brand-200 | `#B9E0FE` | borda tonal |
| brand-300 | `#86CBFB` | gráfico, esmaecido |
| brand-400 | `#4AAEF4` | dado em destaque |
| brand-500 | `#1E90E3` | marca |
| brand-600 | `#0D72BE` | texto de marca |
| brand-700 | `#0A5795` | texto sobre tonal |
| brand-800 | `#0B4173` | títulos densos |
| brand-900 | `#0D2F52` | sombra, texto profundo |

Escura — dourado:

| token | hex | uso típico |
| --- | --- | --- |
| brand-50 | `#1E1A10` | fundo tonal dourado |
| brand-100 | `#2A2313` | hover tonal |
| brand-200 | `#3B3118` | área interna tonal |
| brand-300 | `#5D4A1C` | borda tonal |
| brand-400 | `#8F7021` | esmaecido |
| brand-500 | `#C2992C` | dourado médio |
| brand-600 | `#DFB43C` | dado em destaque |
| brand-700 | `#EFC554` | texto de marca |
| brand-800 | `#F7D97E` | destaque alto |
| brand-900 | `#FDEFC2` | palha |

## 3. Tokens semânticos

| token | papel |
| --- | --- |
| `--bg` | fundo da área de conteúdo |
| `--bg-deep` | fundo da janela (atrás do shell) |
| `--surface` | cards, barras |
| `--surface-2` | campos, cabeçalhos de tabela |
| `--surface-3` | áreas internas, ícones de arquivo |
| `--text` | texto principal |
| `--text-soft` | texto de apoio |
| `--text-muted` | metadados |
| `--text-faint` | rótulos discretos, placeholders |
| `--border` / `--border-strong` | contornos |
| `--divider` | separadores internos |
| `--primary` | ação primária, item ativo, foco |
| `--primary-soft` | fundo tonal de ação |
| `--ok` / `--warn` / `--danger` | estados semânticos |
| `--gauge-track` | trilho de barras e anéis |
| `--focus` | anel de foco |

## 4. Escala fixa (igual nas duas versões)

* Espaçamento: 4, 8, 12, 16, 20, 24, 32, 40, 56 px.
* Raios: 5 (controle), 7 (botão), 10 (card interno), 14 (card), 20 (modal),
  999 (pílula).
* Tipografia: 10,5 · 11,5 · 12,5 · 13,5 · 15 · 19 · 26 · 34 px.
  Inter / Segoe UI Variable; números tabulares em tudo que é dado.
* Movimento: 110 ms (hover), 180 ms (padrão), 320 ms (drawer). Curva
  `cubic-bezier(.32,.72,.3,1)`.

## 5. Componentes e mapa web → egui

| Componente | protótipo (`apps/prototype/src`) | egui (`crates/dm-theme/src/widgets.rs`) |
| --- | --- | --- |
| shell de 3 colunas | `components/Shell.tsx` | `shell_columns` |
| item de navegação | `.nav-item` | `nav_item` |
| pílula de confiança | `ui.tsx` → `TrustPill` | `trust_pill` + `Trust` |
| badge / chip | `.badge` / `.chip` | `badge` |
| barra de ocupação | `ui.tsx` → `Bar` | `bar` |
| alerta | `ui.tsx` → `Alert` | `alert` + `Tone` |
| card com cabeçalho | `ui.tsx` → `Card` | `card` |
| stepper de plano | `ui.tsx` → `Stepper` | a implementar (Etapa 5) |
| anel de ocupação | `ui.tsx` → `Ring` | a implementar |
| tabela de arquivos | `components/FileTable.tsx` | a implementar |
| prévia lateral | `components/FilePreview.tsx` | a implementar |
| confirmação com token | `components/ConfirmDialog.tsx` | a implementar |
| toasts | `components/Toasts.tsx` | a implementar |

Enquanto um componente não existe em egui, o protótipo é a **especificação**:
mesmos nomes, mesmas medidas, mesmos tokens.

## 6. Ícones

Traço de 1,75 px, grade 24 × 24, `currentColor`. Nomes estáveis
(`folder-tree`, `trash`, `plan`, `shield-alert`…) usados tanto no protótipo
(`components/Icons.tsx`) quanto no `nav_item` do egui. Na versão escura o
ícone nunca herda o dourado sem necessidade: só o item ativo fica dourado.

## 7. Paleta derivada (cor do usuário)

Quando o usuário escolhe uma cor em Aparência, os tokens `--bg`, `--surface*`,
`--text*`, `--border*`, `--primary*` e `--focus` são recalculados a partir
dela (mesmo matiz; luminosidade ajustada até o contraste passar). As escalas
`brand-50…900` acima continuam existindo apenas como referência visual da
paleta da casa. Implementação: `buildPalette` (protótipo) e
`tokens_from_accent` (`crates/dm-theme/src/custom.rs`), com testes de
contraste para seis cores diferentes nos dois modos.

## 8. Selos de confiança

| selo | cor | quando |
| --- | --- | --- |
| Verificado | verde | veio da MFT, de hash BLAKE3 ou de leitura confiável |
| Estimado | âmbar | depende de heurística (último uso, quem usa) |
| Admin | dourado (escuro) / azul (claro) | capacidade privilegiada concedida nesta sessão |

O selo acompanha o dado, não a tela: se o admin expira, os números voltam a
mostrar “Estimado” na hora.

## 9. Como manter as duas versões sincronizadas

1. Toda cor nova entra primeiro como token semântico, nunca como literal no
   componente.
2. Adicionar um token exige atualizar **os três** lugares: `tokens.css`,
   `palette.rs` e a tabela de `Tokens` em `tokens.rs`.
3. Há teste automático de contraste nas duas versões
   (`cargo test -p dm-theme`). Se um token novo quebrar leitura, o teste falha.
4. A rota **Sistema de design** mostra as duas paletas lado a lado — é o
   lugar de conferir antes de abrir PR.
