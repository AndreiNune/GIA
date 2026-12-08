# Aparência: cores definidas pelo usuário

Não existe mais "preset fixo" de cores. A aplicação entrega uma **paleta da
casa** como ponto de partida, e o usuário troca tudo o que é dele:

* cor principal da aplicação (marca, ações, foco, gráficos);
* tom do fundo, cantos, contornos e tamanho do texto;
* cor **e ícone de cada assunto** (categorias);
* modo claro / escuro, com uma cor guardada para cada modo.

Protótipo: `apps/prototype/src/lib/appearance.tsx` + `src/theme/color.ts`.
Rust: `crates/dm-theme/src/custom.rs`.

---

## 1. Por que "qualquer cor funciona"

O usuário escolhe **uma** cor. O resto é derivado:

| Derivado | Como |
| --- | --- |
| fundo | mesmo matiz da cor, saturação baixa, luminosidade do modo |
| superfícies | luminosidade sobe em degraus |
| texto e metadados | mesmo matiz, luminosidade oposta ao fundo |
| ação primária | a cor escolhida, ajustada só na luminosidade até passar em contraste |
| texto sobre a ação | branco ou quase preto — o que der mais contraste |
| contornos, trilhos, hovers | mistura da cor com a superfície |

Consequência prática: um amarelo claríssimo no modo claro não deixa o texto
ilegível — o DiskMind escurece o tom de ação e mantém o resto do texto com
luminosidade própria. Um rosa no modo escuro não vira fundo: o fundo continua
quase preto, e o rosa aparece onde precisa aparecer.

Isso está testado nas duas pontas:

* `apps/prototype` — a paleta é aplicada como variáveis CSS na hora, então a
  prévia é o próprio resultado;
* `cargo test -p dm-theme` — `qualquer_cor_resulta_em_acao_legivel_nos_dois_modos`,
  `texto_em_cima_da_acao_fica_legivel`, `texto_principal_sempre_contrasta_com_o_fundo`.

## 2. O que o usuário controla

| Controle | Faixa | Onde |
| --- | --- | --- |
| modo | claro · escuro · seguir o computador | Aparência |
| cor principal | 8 sugestões + cor livre | Aparência |
| tom do fundo | mais suave ↔ mais denso | Aparência |
| cantos | retos ↔ arredondados (4–16 px) | Aparência |
| contornos | discretos ↔ marcados | Aparência |
| tamanho do texto | 90–115% | Aparência |
| animações | liga/desliga | Aparência |
| cor de cada assunto | cor livre + 14 cores prontas | Aparência · Assuntos |
| ícone de cada assunto | 20 ícones | Aparência · Assuntos |
| o que aparece no menu | módulos liga/desliga | Configurações → Navegação |

Cada modo guarda **sua própria** cor: dá para ter azul no claro e dourado no
escuro.

## 3. Cores e ícones dos assuntos

A cor do assunto não é decoração: ela acompanha o assunto em toda a aplicação
— cartões, barras de ocupação, etiquetas na lista de arquivos, prévia e
organização. Ela nunca é usada como fundo grande; entra como acento (fundo
tonal + texto legível), para funcionar com qualquer escolha.

```ts
// escolha do usuário
{ jogos: { color: "#e8b93f", icon: "gamepad" } }
```

Regras:
* a cor é aplicada como acento: fundo com 12–18% de opacidade e texto com
  contraste garantido;
* mudar a cor **não move, não renomeia e não apaga** nenhum arquivo;
* "voltar ao original" existe por assunto e para tudo de uma vez.

## 4. Onde a preferência é guardada

| Linguagem | Onde | Chave |
| --- | --- | --- |
| protótipo web | `localStorage` | `diskmind.appearance.v1` |
| egui | `eframe` storage (a implementar) | a mesma chave |
| modo (compatibilidade) | `localStorage` | `diskmind.theme` |

O formato é o mesmo nos dois lados:

```json
{
  "mode": "escuro",
  "followSystem": false,
  "look": { "surface": 50, "radius": 50, "borders": 50, "textScale": 100, "motion": true },
  "categoryColors": { "jogos": { "color": "#e8b93f", "icon": "gamepad" } },
  "accentByMode": { "claro": "#1479c9", "escuro": "#e8b93f" }
}
```

## 5. Módulos ligáveis

O menu é montado a partir de `src/data/modules.ts`. Cada módulo tem rótulo,
ícone, resumo e `available`. Guia e Configurações são fixos — são a saída de
emergência quando o usuário esconde o resto. O estado fica em
`diskmind.modules.v1`.

## 6. Linguagem: o que não aparece na tela

A interface fala de **uso**, não de tecnologia. Termos internos do Documento de
Projeto ficam no documento e no código, nunca na tela:

| Interno (documento/código) | Na tela |
| --- | --- |
| varredura, MFT, USN, hash | busca, procurar arquivos, conteúdo |
| plano, token de consentimento | organização, você confirma |
| helper, daemon, pipe, SQLite | (não aparece) |
| categoria | assunto |
| lixeira permanente | apagar de vez |
| admin/UAC | permissão de administrador, janela do Windows |
| BLAKE3, hash parcial | cópia exata, mesmo conteúdo |
| volume, GUID | disco, pendrive, espaço |

Verificação automática: um teste de fumaça varre o texto renderizado das dez
telas e falha se encontrar qualquer termo da lista interna.

## 7. Telas menores

A janela do DiskMind é redimensionável. Abaixo de 1120 px a sidebar encolhe,
as grades viram uma coluna e a prévia ocupa a janela inteira. Quem prefere
menos movimento no sistema (`prefers-reduced-motion`) tem as animações
desligadas sem precisar configurar nada. Regras em
`apps/prototype/src/theme/responsive.css`.
