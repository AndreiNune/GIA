# Guia (na interface) — conteúdo e regra de escrita

O **Guia** é uma tela dentro do DiskMind (`ajuda`) e é o caminho de entrada para
quem abre o programa pela primeira vez. Não é documentação técnica: é
instrução de uso.

Fonte: `apps/prototype/src/data/guide.ts`.

---

## 1. O que o Guia cobre hoje

| Tópico | Para quê | Tela de destino |
| --- | --- | --- |
| Comece por aqui | três passos para o DiskMind conhecer os arquivos | Meus espaços |
| Descobrir o que ocupa espaço | achar as pastas e os arquivos mais pesados | Visão geral |
| Navegar pelos arquivos | andar pelas pastas e abrir a prévia | Arquivos |
| Criar um assunto e escolher a cor | agrupar por assunto e personalizar | Assuntos |
| Ver o que pode sair | entender as sugestões de limpeza | Limpeza |
| Mover ou apagar com segurança | o fluxo ver → confirmar → fazer → desfazer | Organizar |
| Quando o DiskMind pede mais acesso | ler o pedido e responder | Permissão |
| Mudar as cores da aplicação | cor principal, fundo, cantos, texto, assuntos | Aparência |
| Deixar a navegação do seu jeito | mostrar só as partes que usa | Configurações |
| Buscar rápido | Ctrl K e filtros | Arquivos |

Cada tópico tem: resumo de uma linha, passos numerados, atalho **Ir para** no
título, **Abrir** em cada passo que leva a uma tela, uma **Dica** e, quando
necessário, um aviso **Importante**.

## 2. Regra de escrita

1. **Fale do que a pessoa faz**, não de como o programa faz por dentro.
2. Um passo = uma ação. Se precisar de duas frases, são dois passos.
3. Sempre diga o que acontece depois do clique, especialmente em ações que
   mexem em arquivos.
4. Nada de sinônimos técnicos: buscar em vez de varrer; assunto em vez de
   categoria; organização em vez de plano.
5. Se um passo tem risco, ele vem com o aviso, não com letra miúda.

## 3. Termos internos que nunca aparecem na tela

| Interno | Na interface |
| --- | --- |
| varredura / scan | busca, procurar arquivos |
| MFT, USN, ETW, Prefetch | lista de arquivos, o que mudou, uso agora |
| hash, BLAKE3 | conteúdo, cópia exata |
| plano, token de confirmação | organização, sua confirmação |
| helper, daemon, pipe, SQLite | (não aparece) |
| categoria | assunto |
| volume / GUID | disco, pendrive, espaço |
| admin / UAC | permissão de administrador, janela do Windows |

O `docs/` e o Documento de Projeto continuam usando os termos internos — eles
são para quem constrói o programa.

## 4. Como manter

* Tópico novo = item novo em `GUIDE_TOPICS` com `module` válido; o botão
  **Ir para** é gerado a partir dele.
* Se uma funcionalidade mudar de nome, mude primeiro em
  `src/data/modules.ts`: o Guia, o menu, os títulos e a busca usam a mesma
  fonte.
* Teste de fumaça: a varredura de texto das dez telas falha se um termo da
  tabela do item 3 aparecer renderizado.
