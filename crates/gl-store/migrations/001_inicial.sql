-- ============================================================================
-- Guilume — esquema inicial (Etapa 1)
--
-- O banco é um índice do que existe nos discos. Ele é descartável por
-- natureza: apagar o arquivo não perde nenhum arquivo do usuário, só o
-- histórico de leituras (que pode ser refeito).
--
-- Convenções:
--   * caminhos guardados como TEXT, com \ como separador;
--   * datas como INTEGER (epoch em segundos, UTC);
--   * tamanhos como INTEGER (bytes);
--   * nada de ON DELETE CASCADE em arquivos: apagar um assunto não apaga
--     arquivos do disco, só a etiqueta.
-- ============================================================================

PRAGMA foreign_keys = ON;

-- Versão do esquema, para migrações futuras -------------------------------
CREATE TABLE IF NOT EXISTS schema_version (
    versao     INTEGER NOT NULL PRIMARY KEY,
    aplicada_em INTEGER NOT NULL
);

-- Discos e pendrives ------------------------------------------------------
CREATE TABLE IF NOT EXISTS volumes (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    letra       TEXT    NOT NULL UNIQUE,
    rotulo      TEXT    NOT NULL DEFAULT '',
    tipo        TEXT    NOT NULL,           -- interno | externo | removivel | rede | desconhecido
    filesystem  TEXT    NOT NULL,
    total       INTEGER NOT NULL DEFAULT 0,
    livre       INTEGER NOT NULL DEFAULT 0,
    -- Identidade estável entre reinícios. Não vai para a tela.
    guid        TEXT,
    -- 1 = apareceu na última leitura; 0 = foi desconectado (segue no histórico).
    online      INTEGER NOT NULL DEFAULT 1,
    visto_em    INTEGER NOT NULL
);

-- Pastas, em árvore -------------------------------------------------------
CREATE TABLE IF NOT EXISTS pastas (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    volume_id   INTEGER NOT NULL REFERENCES volumes(id) ON DELETE CASCADE,
    pai_id      INTEGER REFERENCES pastas(id) ON DELETE CASCADE,
    nome        TEXT    NOT NULL,
    caminho     TEXT    NOT NULL,
    profundidade INTEGER NOT NULL DEFAULT 0,
    tamanho     INTEGER NOT NULL DEFAULT 0,
    arquivos    INTEGER NOT NULL DEFAULT 0,
    protegida   INTEGER NOT NULL DEFAULT 0,  -- 0/1: entra ou não na organização
    lido_em     INTEGER
);

CREATE INDEX IF NOT EXISTS idx_pastas_volume  ON pastas(volume_id);
CREATE INDEX IF NOT EXISTS idx_pastas_pai     ON pastas(pai_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_pastas_caminho ON pastas(volume_id, caminho);

-- Arquivos ----------------------------------------------------------------
CREATE TABLE IF NOT EXISTS arquivos (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    volume_id     INTEGER NOT NULL REFERENCES volumes(id) ON DELETE CASCADE,
    pasta_id      INTEGER REFERENCES pastas(id) ON DELETE SET NULL,
    nome          TEXT    NOT NULL,
    -- Nome em minúsculas e sem acento, preenchido pelo Guilume: é o que a
    -- busca consulta. O `lower()` do SQLite só mexe em ASCII, então "Orçamento"
    -- não seria encontrado digitando "orcamento" sem esta coluna.
    nome_busca    TEXT    NOT NULL DEFAULT '',
    caminho       TEXT    NOT NULL,
    tipo          TEXT    NOT NULL,          -- documento | imagem | video | audio | programa | compactado | outro
    tamanho       INTEGER NOT NULL,
    modificado_em INTEGER NOT NULL,
    aberto_em     INTEGER,
    -- Impressão digital do conteúdo, calculada sob demanda (não na leitura
    -- inicial, que seria lenta demais). Serve para achar cópias exatas.
    conteudo      TEXT,
    protegido     INTEGER NOT NULL DEFAULT 0,
    em_uso        INTEGER NOT NULL DEFAULT 0,
    lido_em       INTEGER
);

CREATE INDEX IF NOT EXISTS idx_arquivos_pasta   ON arquivos(pasta_id);
CREATE INDEX IF NOT EXISTS idx_arquivos_tamanho ON arquivos(tamanho DESC);
CREATE INDEX IF NOT EXISTS idx_arquivos_busca   ON arquivos(nome_busca);
CREATE INDEX IF NOT EXISTS idx_arquivos_conteudo ON arquivos(conteudo) WHERE conteudo IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS idx_arquivos_caminho ON arquivos(volume_id, caminho);

-- Assuntos (o nome de uso para categorias) --------------------------------
CREATE TABLE IF NOT EXISTS assuntos (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    nome     TEXT    NOT NULL,
    cor      TEXT    NOT NULL,               -- #rrggbb
    icone    TEXT    NOT NULL DEFAULT 'folder',
    ordem    INTEGER NOT NULL DEFAULT 0,
    padrao   INTEGER NOT NULL DEFAULT 0,
    criado_em INTEGER NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_assuntos_nome ON assuntos(nome COLLATE NOCASE);

-- Regras que ligam arquivos a assuntos ------------------------------------
-- Uma regra é: "arquivos que combinam com X pertencem ao assunto Y".
-- Tipo 'pasta' = tudo dentro de uma pasta; 'extensao' = todos os .pdf;
-- 'nome' = o nome contém um texto.
CREATE TABLE IF NOT EXISTS regras_assunto (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    assunto_id  INTEGER NOT NULL REFERENCES assuntos(id) ON DELETE CASCADE,
    tipo        TEXT    NOT NULL,
    valor       TEXT    NOT NULL,
    criada_em   INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_regras_assunto ON regras_assunto(assunto_id);

-- Ligações já calculadas (materializadas, para a lista abrir rápido) ------
CREATE TABLE IF NOT EXISTS arquivo_assunto (
    arquivo_id INTEGER NOT NULL REFERENCES arquivos(id) ON DELETE CASCADE,
    assunto_id INTEGER NOT NULL REFERENCES assuntos(id) ON DELETE CASCADE,
    origem     TEXT    NOT NULL DEFAULT 'regra',  -- regra | manual
    PRIMARY KEY (arquivo_id, assunto_id)
);

CREATE INDEX IF NOT EXISTS idx_arquivo_assunto_assunto ON arquivo_assunto(assunto_id);

-- Plano de organização: o que a pessoa está prestes a confirmar -----------
CREATE TABLE IF NOT EXISTS planos (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    titulo      TEXT    NOT NULL,
    acao        TEXT    NOT NULL,            -- lixeira | mover | renomear
    tamanho     INTEGER NOT NULL DEFAULT 0,
    criado_em   INTEGER NOT NULL,
    executado_em INTEGER,
    desfeito_em  INTEGER,
    confirmacao TEXT                        -- texto digitado, para o histórico
);

CREATE TABLE IF NOT EXISTS plano_itens (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    plano_id    INTEGER NOT NULL REFERENCES planos(id) ON DELETE CASCADE,
    arquivo_id  INTEGER NOT NULL REFERENCES arquivos(id) ON DELETE CASCADE,
    caminho_de  TEXT    NOT NULL,
    caminho_para TEXT,
    feito       INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_plano_itens ON plano_itens(plano_id);
