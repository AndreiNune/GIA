-- ============================================================================
-- Guilume — migração 002 (o que a primeira leitura real ensinou)
-- ============================================================================
--
-- O Guilume leu 315.648 arquivos de um disco de verdade e o banco ficou com
-- 136 MB. Três coisas apareceram, e nenhum teste de unidade teria mostrado:
--
-- 1. Índice que não se paga. A busca é por pedaço do nome (`LIKE '%nota%'`),
--    e `LIKE` com `%` no começo não usa índice de coluna: o SQLite varre a
--    tabela de qualquer jeito. O índice em `nome_busca` custava espaço em
--    cada uma das 315 mil linhas e não economizava uma leitura sequer.
--
-- 2. `guilume maiores C:` devolveu `pagefile.sys` em primeiro lugar, quatro
--    cópias do `codex.exe` em seguida e dois objetos internos do `.git`. Os
--    arquivos são grandes mesmo — não é erro de conta. Mas não é o que a
--    pessoa quer ver quando pergunta "o que ocupa meu disco?". (Corrigido no
--    código: arquivos em pasta protegida saem da lista, salvo pedido.)
--
-- 3. "Quais pastas ocupam mais espaço" varria todos os arquivos e agrupava em
--    Rust a cada pergunta. A soma de uma pasta não muda entre duas consultas.
--    (Corrigido no código: a soma passa a ser mantida na tabela `pastas`,
--    dentro da mesma transação que grava os arquivos.)
--
-- Regra que continua valendo: **nunca edite uma migração publicada.** A 001
-- fica exatamente como está, para quem já tem o banco.

-- 1. Índices que não se pagam ---------------------------------------------

-- Busca por pedaço do nome não usa índice (ver comentário acima).
DROP INDEX IF EXISTS idx_arquivos_busca;

-- `conteudo` só terá valor quando a Etapa 3 calcular impressões digitais. Um
-- índice numa coluna 100% vazia não ajuda ninguém e ocupa espaço desde já.
-- Ele nasce de novo quando houver dado para indexar — e nascer assim é mais
-- barato do que construir sobre tabela cheia.
DROP INDEX IF EXISTS idx_arquivos_conteudo;

-- 2. Consultas por tipo ---------------------------------------------------
--
-- "Todas as fotos", "todos os vídeos" vão ser consultas comuns na interface.
-- Sem índice, cada uma varre 315 mil linhas.
CREATE INDEX IF NOT EXISTS idx_arquivos_tipo ON arquivos(volume_id, tipo, tamanho DESC);

-- 3. Tamanho por pasta, mantido por gatilho ------------------------------
--
-- `pastas.tamanho` e `pastas.arquivos` contam **só o que está diretamente na
-- pasta** (subpasta soma depois, na árvore da Etapa 3).
--
-- ## Por que gatilho, e não contador no código
--
-- A primeira tentativa somava em Rust, por lote: `tamanho = tamanho + ...`.
-- A simulação em SQLite mostrou o defeito na hora: reler o disco somava tudo
-- de novo (uma pasta de 3 KB virava 6 KB, 9 KB…). Reler o disco é o caso
-- normal — acontece toda vez que o Guilume abre.
--
-- Com gatilho, a regra fica num lugar só e vale para qualquer caminho de
-- gravação: inserção nova soma, regravação ajusta pela diferença. O gatilho é
-- curto porque usa `pasta_id` — o caminho da pasta já foi resolvido em Rust,
-- que é onde essa conta se faz bem.

CREATE INDEX IF NOT EXISTS idx_pastas_volume_tamanho ON pastas(volume_id, tamanho DESC);

CREATE TRIGGER IF NOT EXISTS arquivos_somam_na_pasta
AFTER INSERT ON arquivos
WHEN NEW.pasta_id IS NOT NULL
BEGIN
    UPDATE pastas
       SET tamanho  = tamanho + NEW.tamanho,
           arquivos = arquivos + 1
     WHERE id = NEW.pasta_id;
END;

CREATE TRIGGER IF NOT EXISTS arquivos_ajustam_na_pasta
AFTER UPDATE OF tamanho, pasta_id ON arquivos
WHEN OLD.pasta_id IS NOT NULL OR NEW.pasta_id IS NOT NULL
BEGIN
    UPDATE pastas
       SET tamanho  = tamanho - OLD.tamanho,
           arquivos = arquivos - 1
     WHERE id = OLD.pasta_id;

    UPDATE pastas
       SET tamanho  = tamanho + NEW.tamanho,
           arquivos = arquivos + 1
     WHERE id = NEW.pasta_id;
END;

-- Remoção (compactação, Etapa 3) devolve o espaço à pasta.
CREATE TRIGGER IF NOT EXISTS arquivos_saem_da_pasta
AFTER DELETE ON arquivos
WHEN OLD.pasta_id IS NOT NULL
BEGIN
    UPDATE pastas
       SET tamanho  = tamanho - OLD.tamanho,
           arquivos = arquivos - 1
     WHERE id = OLD.pasta_id;
END;

-- 4. Sem campos que nunca são usados --------------------------------------
--
-- `pastas.bytes_extras` foi cogitada e não existe: o gatilho acima resolve o
-- mesmo problema sem coluna nova. Registro aqui só para quem for ler a
-- migração e se perguntar por que `pastas` só tem `tamanho` e `arquivos`.
