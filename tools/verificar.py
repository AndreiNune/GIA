
#!/usr/bin/env python3
"""Verificacoes estaticas que substituem parte do compilador.

O projeto e escrito num sandbox sem rustc: cada erro de compilacao custa um
ciclo de ida e volta com o usuario. Este script cobre as classes de erro que ja
apareceram mais de uma vez:

1. sintaxe (tree_sitter_rust em todos os .rs);
2. escape invalido em literal de texto (barra invertida do Windows em string
   comum, que ja quebrou a compilacao);
3. chamada a funcao que nao existe no arquivo (o caso `nome_explica`);
4. metodo &mut self chamado em receptor sem `mut` (apareceu tres vezes);
5. atribuicao a variavel declarada sem `mut`.

Uso: python3 tools/verificar.py
"""

import glob
import re
import os
import sys

# A checagem precisa da arvore sintatica do Rust. Sem ela, o script para e diz
# o que instalar — em vez de tentar "adivinhar" com expressao regular, que foi
# o que produziu 65 falsos positivos quando tentei.
try:
    import tree_sitter_rust
    from tree_sitter import Language, Parser
except ImportError:
    print(
        "Falta a biblioteca que le Rust:\n"
        "\n"
        "    python -m pip install tree_sitter tree_sitter_rust\n"
        "\n"
        "Sem ela este script nao roda. As checagens usam a arvore sintatica de\n"
        "verdade: tentar fazer o mesmo com expressao regular gera dezenas de\n"
        "falsos positivos (atributos como #[derive(...)] e #[cfg(...)] parecem\n"
        "chamadas de funcao).\n"
    )
    sys.exit(2)

PARSER = Parser(Language(tree_sitter_rust.language()))

# Nomes que nao sao declarados no arquivo: prelude, macros, funcoes de outros
# crates (usadas com `::`).
IGNORAR = {
    "Some", "Ok", "Err", "None", "Self", "drop", "format", "panic", "vec",
    "println", "eprintln", "print", "write", "writeln", "matches", "assert",
    "assert_eq", "assert_ne", "todo", "unreachable", "include_str",
    "String", "Vec", "Box", "Clone", "Default", "From", "Into",
}

ESCAPES_VALIDOS = set('nrt\\"\'0xuU\n')


def arquivos():
    yield from sorted(glob.glob("crates/**/*.rs", recursive=True))


def percorrer(no):
    yield no
    for filho in no.children:
        yield from percorrer(filho)


def verificar_sintaxe():
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        if PARSER.parse(src).root_node.has_error:
            problemas.append(f"{caminho}: erro de sintaxe")
    return problemas


def verificar_escapes():
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        for no in percorrer(PARSER.parse(src).root_node):
            if no.type != "string_literal":
                continue
            corpo = src[no.start_byte:no.end_byte].decode("utf-8", "replace")[1:-1]
            i = 0
            while i < len(corpo):
                if corpo[i] == "\\":
                    seguinte = corpo[i + 1] if i + 1 < len(corpo) else ""
                    if seguinte not in ESCAPES_VALIDOS:
                        linha = src[:no.start_byte].count(b"\n") + 1
                        problemas.append(
                            f"{caminho}:{linha}: escape invalido \\{seguinte} -> use literal cru"
                        )
                        break
                    i += 2
                    continue
                i += 1
    return problemas


def verificar_chamadas():
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        texto = src.decode("utf-8", "replace")
        arvore = PARSER.parse(src).root_node

        chamadas = set()
        for no in percorrer(arvore):
            if no.type == "call_expression":
                alvo = no.child_by_field_name("function")
                if alvo is not None and alvo.type == "identifier":
                    chamadas.add(alvo.text.decode())

        declarados = set()
        for no in percorrer(arvore):
            if no.type in (
                "function_item", "struct_item", "const_item", "static_item",
                "enum_item", "trait_item", "union_item", "type_item",
            ):
                nome = no.child_by_field_name("name")
                if nome is not None:
                    declarados.add(nome.text.decode())
            if no.type == "let_declaration":
                nome = no.child_by_field_name("pattern")
                if nome is not None and nome.type == "identifier":
                    declarados.add(nome.text.decode())
            if no.type in ("parameter", "closure_parameter"):
                for filho in percorrer(no):
                    if filho.type == "identifier":
                        declarados.add(filho.text.decode())

        for nome in sorted(chamadas - declarados - IGNORAR):
            if re.search(rf"\buse\b[^;]*\b{re.escape(nome)}\b", texto):
                continue
            if f"::{nome}" in texto:
                continue
            # Tupula de um elemento: `FileId(7)` constroi, nao chama funcao.
            if re.search(rf"\bstruct\s+{re.escape(nome)}\b", texto):
                continue
            # Tipo gerado por macro: `id_type!(FileId, ...)`.
            if re.search(rf"\b{nome}\s*[,)]", texto) and "macro_rules!" in texto:
                continue
            if nome in ("NOVO",):
                continue
            if re.search(rf"\bfn\s+{re.escape(nome)}\b", texto):
                continue
            if f"{nome}(" not in texto:
                continue
            linha = texto[: texto.find(f"{nome}(")].count("\n") + 1
            problemas.append(f"{caminho}:{linha}: chama `{nome}` mas nada declara")
    return problemas


def metodos_mut_self():
    nomes = set()
    for caminho in glob.glob("crates/gl-store/src/*.rs"):
        src = open(caminho, "rb").read()
        for no in percorrer(PARSER.parse(src).root_node):
            if no.type != "function_item":
                continue
            trecho = src[no.start_byte:no.end_byte].decode("utf-8", "replace")
            achado = re.match(
                r"\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+(\w+)\s*\(\s*&mut\s+self", trecho
            )
            if achado:
                nomes.add(achado.group(1))
    return nomes


def verificar_mut():
    problemas = []
    exigem = metodos_mut_self()
    if not exigem:
        return problemas
    padrao = "|".join(sorted(exigem))

    for caminho in arquivos():
        declarados = {}
        for numero, linha in enumerate(
            open(caminho, encoding="utf-8").read().split("\n"), 1
        ):
            # Dois formatos, e o segundo custou uma rodada de falsos positivos:
            #
            #   let mut db = Db::em_memoria().unwrap();
            #   let (mut db, v) = banco_com_disco();      <- destructuring
            #
            # O regex antigo casava só o primeiro. Como o dicionário de nomes
            # atravessa o arquivo inteiro, um `db` registrado sem `mut` num
            # teste contaminava todos os seguintes — 20 acusações de uma vez,
            # todas falsas. O `rustc` sempre as aceitou.
            #
            # Ensinar o destructuring é obrigatório aqui porque o helper
            # `banco_com_disco()` devolve `(Db, i64)`, e o padrão do arquivo é
            # `let (mut db, v) = ...`.
            for achado in re.finditer(
                r"let\s+(?:\(([^)]*)\)|(mut\s+)?(\w+))", linha
            ):
                if achado.group(1) is not None:
                    # `let (mut a, b, c)` — cada nome do padrão, com o `mut`
                    # que estiver na frente dele.
                    for pedaco in achado.group(1).split(","):
                        pedaco = pedaco.strip()
                        if not pedaco:
                            continue
                        mutavel = pedaco.startswith("mut ")
                        nome = pedaco[4:] if mutavel else pedaco
                        nome = nome.split(":")[0].strip()
                        if nome.isidentifier():
                            declarados[nome] = mutavel
                elif achado.group(3):
                    declarados[achado.group(3)] = bool(achado.group(2))
            for nome, mutavel in declarados.items():
                if mutavel:
                    continue
                if re.search(rf"\b{re.escape(nome)}\.(?:{padrao})\s*\(", linha):
                    problemas.append(
                        f"{caminho}:{numero}: `{nome}` chama &mut self sem `mut`"
                    )
                if re.search(rf"&\s*mut\s+{re.escape(nome)}\b", linha):
                    problemas.append(
                        f"{caminho}:{numero}: `&mut {nome}` com `{nome}` sem `mut`"
                    )
    return problemas



def remover_comentarios(texto):
    """Troca comentarios por espacos, mantendo as quebras de linha."""
    saida = []
    i, n = 0, len(texto)
    while i < n:
        if texto.startswith("//", i):
            j = texto.find("\n", i)
            j = n if j == -1 else j
            saida.append(" " * (j - i))
            i = j
            continue
        if texto.startswith("/*", i):
            profundidade, j = 1, i + 2
            while j < n and profundidade:
                if texto.startswith("/*", j):
                    profundidade += 1
                    j += 2
                elif texto.startswith("*/", j):
                    profundidade -= 1
                    j += 2
                else:
                    j += 1
            saida.append("".join("\n" if c == "\n" else " " for c in texto[i:j]))
            i = j
            continue
        if texto[i] == '"':
            j = i + 1
            while j < n:
                if texto[j] == "\\":
                    j += 2
                    continue
                if texto[j] == '"':
                    j += 1
                    break
                j += 1
            saida.append(texto[i:j])
            i = j
            continue
        saida.append(texto[i])
        i += 1
    return "".join(saida)


def esconder_strings(texto):
    """Troca o conteudo de literais de texto por espacos.

    Nomes de coluna dentro de SQL (`protegido`, `pasta_id`) e palavras dentro de
    mensagens nao sao uso de variavel.
    """
    saida = []
    i, n = 0, len(texto)
    while i < n:
        if texto[i] == '"':
            j = i + 1
            while j < n:
                if texto[j] == "\\":
                    j += 2
                    continue
                if texto[j] == '"':
                    j += 1
                    break
                j += 1
            saida.append('"')
            saida.append("".join("\n" if c == "\n" else " " for c in texto[i + 1:j - 1]))
            saida.append('"' if j <= n else "")
            i = j
            continue
        saida.append(texto[i])
        i += 1
    return "".join(saida)


def faixas_de_funcao(texto):
    """(inicio, fim) do corpo de cada `fn`, em posicao de caractere.

    A checagem de ordem precisa ser **dentro da mesma funcao**: uma variavel
    `lista` em `maiores()` nao tem nada a ver com `lista` em `pastas()`.
    Comparar por arquivo deu 138 falsos positivos.
    """
    faixas = []
    for achado in re.finditer(r"\bfn\s+\w+", texto):
        chave = texto.find("{", achado.end())
        if chave == -1:
            continue
        profundidade = 0
        j = chave
        while j < len(texto):
            if texto[j] == "{":
                profundidade += 1
            elif texto[j] == "}":
                profundidade -= 1
                if profundidade == 0:
                    break
            j += 1
        faixas.append((chave, j))
    return faixas


def verificar_ordem_declaracao():
    """Variavel usada antes da linha que a declara, na MESMA funcao.

    Foi o erro de `dono_do_sistema` em `verificar()`: a regra nova referenciava
    uma variavel declarada mais abaixo no corpo.
    """
    problemas = []
    for caminho in arquivos():
        bruto = open(caminho, encoding="utf-8").read()
        # Comentarios fora: o nome aparece em prosa e nao e uso de variavel.
        # (Strings ficam: `let nome = "texto"` continua sendo declaracao.)
        # Comentarios E literais de texto viram espaco: o nome em prosa
        # ("nao do dono do disco") nao e uso de variavel.
        texto = esconder_strings(remover_comentarios(bruto))
        for inicio, fim in faixas_de_funcao(texto):
            corpo = esconder_strings(texto[inicio:fim])
            linha_base = texto[:inicio].count("\n") + 1

            # Onde cada variavel passa a existir dentro do corpo.
            linhas_declaracao = {}
            for achado in re.finditer(
                r"\blet\s+(?:mut\s+)?([a-z_]\w*)\s*(?::[^=]+)?=", corpo
            ):
                # A linha que conta é a do `let` (o valor pode continuar nas
                # linhas seguintes, como em `let dono = verificar(`).
                linha = corpo[:achado.start()].count("\n") + 1
                linhas_declaracao.setdefault(achado.group(1), []).append(linha)

            # `if let Some(x) = ...` declara x — mas SÓ se x for o padrão à
            # esquerda do `=`. Nomes usados dentro da expressão à direita
            # (o erro de `dono_do_sistema`) não são declaração.
            for achado in re.finditer(
                r"\b(?:if|while)\s+let\s+(?:Some\(|Ok\(|Err\()?\s*([a-z_]\w*)", corpo
            ):
                linha = corpo[:achado.start()].count("\n") + 1
                linhas_declaracao.setdefault(achado.group(1), []).append(linha)

            # Variavel de `for` existe a partir do `for`.
            for achado in re.finditer(r"\bfor\s+([a-z_]\w*)\s+in\b", corpo):
                linha = corpo[:achado.start()].count("\n") + 1
                linhas_declaracao.setdefault(achado.group(1), []).append(linha)

            # Parametros existem desde o inicio.
            assinatura = texto[max(0, inicio - 400):inicio]
            for achado in re.finditer(r"\(([^)]*)\)\s*(?:->[^\{]+)?$", assinatura):
                for parte in achado.group(1).split(","):
                    nome = parte.strip().split(":")[0].strip()
                    if re.fullmatch(r"[a-z_]\w*", nome):
                        linhas_declaracao.setdefault(nome, []).append(0)

            for nome, linhas in linhas_declaracao.items():
                if 0 in linhas:
                    continue  # parametro: existe desde o inicio
                if len(nome) < 2:
                    # Uma letra aparece em todo lugar (closure, indice, teste).
                    # O erro que esta checagem existe para pegar usa nome
                    # descritivo, e ruido faz a ferramenta ser ignorada.
                    continue
                primeira = min(linhas)

                for uso in re.finditer(rf"\b{re.escape(nome)}\b", corpo):
                    linha = corpo[:uso.start()].count("\n") + 1
                    if linha >= primeira:
                        break
                    antes = corpo[max(0, uso.start() - 60):uso.start()]
                    if re.search(r"\blet\s+(mut\s+)?$", antes):
                        continue
                    # `if let ... = f(dono)`: o `=` vem antes do uso.
                    if antes.count("=") > antes.count(";"):
                        continue
                    # `let dono = verificar(` ocupando varias linhas: o uso
                    # esta dentro do valor da propria declaracao.
                    if re.search(r"\blet\s+(mut\s+)?[a-z_]\w*\s*(?::[^=]+)?=", antes):
                        continue
                    if re.search(r"[.(\[]$", antes):
                        continue
                    depois = corpo[uso.end():uso.end() + 4].lstrip()
                    if depois.startswith(":"):
                        continue  # campo de struct
                    problemas.append(
                        f"{caminho}:{linha_base + linha}: `{nome}` usado antes de ser"
                        f" declarado (linha {linha_base + primeira})"
                    )
                    break
    return problemas




def variantes_de_enum(texto):
    """Nome do enum -> lista de variantes, para enums simples (sem campos)."""
    enums = {}
    for achado in re.finditer(r"\bpub enum (\w+)\s*\{", texto):
        nome = achado.group(1)
        chave = texto.index("{", achado.end() - 1)
        profundidade, j = 0, chave
        while j < len(texto):
            if texto[j] == "{":
                profundidade += 1
            elif texto[j] == "}":
                profundidade -= 1
                if profundidade == 0:
                    break
            j += 1
        corpo = texto[chave + 1:j]
        corpo = re.sub(r"//[^\n]*", "", corpo)
        variantes = []
        for linha in corpo.split(","):
            linha = linha.strip()
            if not linha or linha.startswith("#"):
                continue
            m = re.match(r"([A-Z]\w*)", linha)
            if m:
                variantes.append(m.group(1))
        enums[nome] = variantes
    return enums


def verificar_match_exaustivo():
    """`match` que nao cobre todas as variantes do enum.

    Foi o erro de `MotivoDePular::CacheDePrograma`: acrescentei a variante e o
    `match` em gl-scanner/src/lib.rs parou de compilar. O compilador pega — mas
    so no Windows, depois de ida e volta. A checagem aqui e a mesma regra, sem
    compilador: se o `match` nao tem `_` e nao lista todas as variantes, avisa.
    """
    arquivos_texto = {}
    todos_os_enums = {}
    for caminho in arquivos():
        bruto = open(caminho, encoding="utf-8").read()
        texto = esconder_strings(remover_comentarios(bruto))
        arquivos_texto[caminho] = texto
        for nome, variantes in variantes_de_enum(texto).items():
            if variantes:
                todos_os_enums.setdefault(nome, []).extend(variantes)

    problemas = []
    for caminho, texto in arquivos_texto.items():
        for achado in re.finditer(r"\bmatch\s+([^{]+?)\s*\{", texto):
            alvo = achado.group(1).strip()
            # só interessa match sobre variável simples (`match motivo {`)
            if not re.fullmatch(r"[a-z_]\w*", alvo):
                continue
            chave = texto.index("{", achado.end() - 1)
            profundidade, j = 0, chave
            while j < len(texto):
                if texto[j] == "{":
                    profundidade += 1
                elif texto[j] == "}":
                    profundidade -= 1
                    if profundidade == 0:
                        break
                j += 1
            corpo = texto[chave + 1:j]
            if re.search(r"^\s*_\s*=>", corpo, re.M):
                continue  # tem coringa, pode faltar variante
            citadas = set(re.findall(r"::([A-Z]\w*)", corpo))
            if not citadas:
                continue
            # De que enum e a variavel casada? Tira do tipo na assinatura ou do
            # `let` que a criou: `let campo = match motivo {` + `motivo:
            # MotivoDePular`. Sem isso, `match entrada` sobre `Result` seria
            # acusado por citar `MotivoDePular::SemAcesso` num braco.
            nome_enum = None
            for achado_tipo in re.finditer(
                rf"\b{re.escape(alvo)}\s*:\s*&?\s*([A-Z]\w*)", texto
            ):
                if achado_tipo.group(1) in todos_os_enums:
                    nome_enum = achado_tipo.group(1)
                    break
            if nome_enum is None:
                continue  # tipo desconhecido: nao arrisca
            faltando = [
                v for v in todos_os_enums[nome_enum] if v not in citadas
            ]
            if faltando:
                linha = texto[:achado.start()].count("\n") + 1
                problemas.append(
                    f"{caminho}:{linha}: match sobre `{alvo}` nao cobre"
                    f" {nome_enum}::{' / '.join(faltando)}"
                )
    return problemas




def verificar_duplicados():
    """Dois `fn` (ou `struct`, `const`...) com o mesmo nome no mesmo modulo.

    Foi o erro real do `nome_da_pasta`: eu escrevi uma funcao nova com nome que
    ja existia em `gl-cli/src/main.rs`, e o `rustc` respondeu E0428. A checagem
    de chamadas nao pega — ela junta os nomes num conjunto, entao a duplicata
    se perde dentro do proprio conjunto.

    O escopo importa: `impl A { fn new() }` e `impl B { fn new() }` sao
    legitimos. Por isso cada `impl` e um escopo separado, e o modulo e outro.

    `#[cfg(...)]` tambem separa mundos: `#[cfg(windows)] fn f()` e
    `#[cfg(not(windows))] fn f()` sao a mesma funcao escrita duas vezes, uma
    para cada sistema — o `rustc` aceita, e a checagem precisa aceitar. A
    chave do escopo e' o texto do `cfg`, entao `windows` e `not(windows)`
    caem em escopos diferentes e um `cfg(windows)` repetido continua sendo
    erro.
    """
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        arvore = PARSER.parse(src).root_node

        # escopo -> {nome: primeira linha}
        escopos = {}

        def cfgs_de(no):
            """Texto dos `#[cfg(...)]` que estao imediatamente antes de `no`."""
            achados = []
            irmao = no.prev_sibling
            while irmao is not None and irmao.type in ("attribute_item", "line_comment", "block_comment"):
                if irmao.type == "attribute_item":
                    texto = irmao.text.decode()
                    if "cfg" in texto:
                        achados.append(" ".join(texto.split()))
                elif irmao.type in ("line_comment", "block_comment"):
                    # comentario entre o atributo e o item ainda pertence a ele
                    pass
                irmao = irmao.prev_sibling
            return sorted(set(achados))

        def varrer(no, escopo):
            for filho in no.children:
                if filho.type == "impl_item":
                    tipo = filho.child_by_field_name("type")
                    nome_tipo = tipo.text.decode() if tipo is not None else "?"
                    # `impl Trait for Tipo` tem dois nomes: usa o do tipo.
                    chave = f"{escopo}::impl {nome_tipo}"
                    varrer(filho, chave)
                    continue
                if filho.type == "mod_item":
                    nome = filho.child_by_field_name("name")
                    chave = f"{escopo}::mod {nome.text.decode() if nome is not None else '?'}"
                    varrer(filho, chave)
                    continue
                if filho.type == "trait_item":
                    nome = filho.child_by_field_name("name")
                    chave = f"{escopo}::trait {nome.text.decode() if nome is not None else '?'}"
                    varrer(filho, chave)
                    continue

                if filho.type in (
                    "function_item", "struct_item", "const_item", "static_item",
                    "enum_item", "type_item", "union_item",
                ):
                    nome_no = filho.child_by_field_name("name")
                    if nome_no is None:
                        continue
                    nome = nome_no.text.decode()
                    linha = src[: nome_no.start_byte].decode("utf-8", "replace").count("\n") + 1

                    # `#[cfg(...)]` separa mundos: `#[cfg(windows)] fn f` e
                    # `#[cfg(not(windows))] fn f` sao a mesma funcao escrita
                    # duas vezes, uma por sistema, e o rustc aceita.
                    #
                    # Mas item SEM cfg existe sempre, entao conflita com
                    # qualquer variante — e foi exatamente o furo da primeira
                    # versao desta excecao: `fn f` sem cfg e `#[cfg(windows)]
                    # fn f` caiam em escopos diferentes e a duplicata passava.
                    # Sabotagem que passou verde nao e' sabotagem, e' teste
                    # que nao testa.
                    cfgs = frozenset(cfgs_de(filho))
                    por_nome = escopos.setdefault(escopo, {})
                    anteriores = por_nome.setdefault(nome, [])
                    for cfg_visto, linha_vista in anteriores:
                        if not cfgs or not cfg_visto or cfgs == cfg_visto:
                            problemas.append(
                                f"{caminho}:{linha}: `{nome}` ja definido na linha"
                                f" {linha_vista} (mesmo escopo"
                                f"{'' if not cfg_visto and not cfgs else ', cfg ' + (', '.join(sorted(cfgs)) or 'sem cfg') + ' x ' + (', '.join(sorted(cfg_visto)) or 'sem cfg')})"
                            )
                            break
                    por_nome[nome].append((cfgs, linha))
                varrer(filho, escopo)

        varrer(arvore, "modulo")
    return problemas


def verificar_struct_incompleto():
    """`Struct { .. }` que esquece um campo e nao usa `..Default::default()`.

    Foi um erro real: `Progresso` ganhou o campo `medindo` e um teste antigo
    continuou listando os campos de antes. O `rustc` responde E0063, e nem
    `tsc` nem as outras checagens daqui veem isso — e o custo e' uma rodada
    inteira de compilacao no Windows do usuario.

    A regra: dentro de um `struct_expression`, se o nome do struct e' conhecido
    e nao ha `..` (update syntax), os campos citados tem de cobrir todos os
    campos do struct. Struct com `#[derive(Default)]` pode ser citado com
    `..Default::default()`, que e' aceito.

    Fica de fora de proposito: struct de outro crate (aqui so olhamos os do
    proprio arquivo) e struct com campo privado/opaco.
    """
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        arvore = PARSER.parse(src).root_node

        # nome -> (campos, tem_default)
        structs = {}
        def coletar(no):
            for filho in no.children:
                if filho.type == "struct_item":
                    nome_no = filho.child_by_field_name("name")
                    corpo = filho.child_by_field_name("body")
                    if nome_no is None or corpo is None:
                        continue
                    if corpo.type != "field_declaration_list":
                        continue
                    campos = []
                    for campo in corpo.children:
                        if campo.type == "field_declaration":
                            nome_campo = campo.child_by_field_name("name")
                            if nome_campo is not None:
                                campos.append(nome_campo.text.decode())
                    texto = filho.text.decode()
                    tem_default = "Default" in texto
                    # `#[derive(..., Default)]` ou `impl Default`
                    if not tem_default:
                        trecho = src[: filho.start_byte].decode("utf-8", "replace")
                        ultimas = trecho.rsplit("\n", 3)[-3:]
                        tem_default = any("Default" in l for l in ultimas)
                    structs[nome_no.text.decode()] = (set(campos), tem_default)
                coletar(filho)
        coletar(arvore)

        # `impl Default for X` tambem conta
        for filho in arvore.children:
            if filho.type == "impl_item":
                texto = filho.text.decode()
                if "Default" in texto.split("{")[0]:
                    tipo = filho.child_by_field_name("type")
                    if tipo is not None and tipo.text.decode() in structs:
                        campos, _ = structs[tipo.text.decode()]
                        structs[tipo.text.decode()] = (campos, True)

        if not structs:
            continue

        def conferir(no):
            if no.type == "struct_expression":
                nome_no = no.child_by_field_name("name")
                corpo = no.child_by_field_name("body")
                if corpo is not None and corpo.type == "field_initializer_list":
                    pass
                if nome_no is not None and corpo is not None:
                    nome = nome_no.text.decode()
                    if nome in structs:
                        campos_do_struct, tem_default = structs[nome]
                        citados = set()
                        tem_update = False
                        for item in corpo.children:
                            if item.type == "field_initializer":
                                # O nome vem como primeiro `field_identifier`
                                # filho, nao por `field_by_field_name`.
                                for parte in item.children:
                                    if parte.type == "field_identifier":
                                        citados.add(parte.text.decode())
                                        break
                            elif item.type == "shorthand_field_initializer":
                                # `PastaNaArvore { caminho, bytes, .. }`:
                                # o campo aparece sozinho, sem `nome: valor`.
                                for parte in item.children:
                                    if parte.type == "identifier":
                                        citados.add(parte.text.decode())
                                        break
                            elif item.type == "base_field_initializer":
                                tem_update = True
                        faltando = campos_do_struct - citados
                        if faltando and not (tem_update and tem_default):
                            linha = (
                                src[: no.start_byte].decode("utf-8", "replace").count("\n") + 1
                            )
                            problemas.append(
                                f"{caminho}:{linha}: `{nome}` sem os campos "
                                f"{sorted(faltando)} (use `..Default::default()`)"
                            )
            for filho in no.children:
                conferir(filho)

        conferir(arvore)
    return problemas


def verificar_self_fora_de_impl():
    """`fn f(&self)` declarada fora de um bloco `impl`.

    Erro real: colei `testar_gravacao(&self)` depois do `}` que fechava o
    `impl Db`. O `rustc` responde duas vezes:

        error: `self` parameter is only allowed in associated functions
        error[E0107]: type alias takes 1 generic argument but 2 supplied

    O E0107 engana: parece erro de tipo (`Result<(), String>` contra
    `Result<T>` do gl-core), e a causa e' so o `self` sem `impl` em volta.
    Custa uma rodada inteira se a pessoa tentar consertar o tipo.

    A regra: `self_parameter` so pode aparecer em `function_item` que esteja
    dentro de `impl_item` ou `trait_item`.
    """
    problemas = []
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        arvore = PARSER.parse(src).root_node

        def varrer(no, dentro_de_impl):
            for filho in no.children:
                if filho.type in ("impl_item", "trait_item"):
                    varrer(filho, True)
                    continue
                if filho.type in ("mod_item",):
                    varrer(filho, False)
                    continue
                if filho.type == "function_item":
                    params = filho.child_by_field_name("parameters")
                    nome_no = filho.child_by_field_name("name")
                    if params is not None and not dentro_de_impl:
                        for param in params.children:
                            if param.type == "self_parameter":
                                linha = src[: param.start_byte].decode(
                                    "utf-8", "replace"
                                ).count("\n") + 1
                                nome = (
                                    nome_no.text.decode() if nome_no is not None else "?"
                                )
                                problemas.append(
                                    f"{caminho}:{linha}: `{nome}` declarada fora de "
                                    f"`impl` — `{param.text.decode()}` exige impl"
                                )
                                break
                    varrer(filho, dentro_de_impl)
                    continue
                varrer(filho, dentro_de_impl)

        varrer(arvore, False)
    return problemas


def verificar_self_mutavel():
    """Metodo `&mut self` chamado de dentro de funcao `&self`.

    Foi erro real: `agora_do_banco(&self)` chamava `self.conn_raw()`, que e'
    `pub(crate) fn conn_raw(&mut self)`. O `rustc` responde E0596 — "cannot
    borrow `*self` as mutable, as it is behind a `&` reference".

    O indice de recebedores e' **do workspace inteiro**, nao por arquivo:
    `conn_raw` e' declarado em `lib.rs` e chamado em `arquivos.rs`, e a
    primeira versao desta checagem nao pegava justamente por olhar um arquivo
    so. (Provada no sentido ruim antes de aceita: com o defeito posto de
    volta, ela dizia "ok".)

    Limitacao consciente: metodo de crate de fora (`rusqlite`, `walkdir`) nao
    tem declaracao aqui para conferir.
    """
    fontes = {}
    for caminho in arquivos():
        src = open(caminho, "rb").read()
        fontes[caminho] = (src, PARSER.parse(src).root_node)

    # nome -> tipos de recebedor vistos em todo o workspace
    recebedores = {}

    def coletar(no):
        for filho in no.children:
            if filho.type == "impl_item":
                corpo = filho.child_by_field_name("body")
                if corpo is not None:
                    for item in corpo.children:
                        if item.type != "function_item":
                            continue
                        nome_no = item.child_by_field_name("name")
                        params = item.child_by_field_name("parameters")
                        if nome_no is None or params is None:
                            continue
                        tipo = "valor"
                        for param in params.children:
                            if param.type == "self_parameter":
                                texto = param.text.decode()
                                if "&mut" in texto:
                                    tipo = "mut"
                                elif "&" in texto:
                                    tipo = "ref"
                                break
                        recebedores.setdefault(nome_no.text.decode(), set()).add(tipo)
            coletar(filho)

    for _src, arvore in fontes.values():
        coletar(arvore)

    # Um metodo conta como "exige &mut" quando **so** aparece assim. Metodo com
    # `&self` em algum lugar e `&mut self` em outro e' sobrecarga de impl
    # diferente; aqui nao ha esse caso, e tratar como ambiguo e' mais seguro
    # que acusar errado.
    exigem_mut = {n for n, tipos in recebedores.items() if tipos == {"mut"}}
    if not exigem_mut:
        return []

    problemas = []
    for caminho, (src, arvore) in fontes.items():

        def conferir(no):
            if no.type == "function_item":
                params = no.child_by_field_name("parameters")
                corpo = no.child_by_field_name("body")
                recebe_ref = False
                if params is not None:
                    for param in params.children:
                        if (
                            param.type == "self_parameter"
                            and "&" in param.text.decode()
                            and "&mut" not in param.text.decode()
                        ):
                            recebe_ref = True
                if recebe_ref and corpo is not None:

                    def olhar(x):
                        if x.type == "call_expression":
                            func = x.child_by_field_name("function")
                            if func is not None and func.type == "field_expression":
                                campo = func.child_by_field_name("field")
                                alvo = func.child_by_field_name("value")
                                if (
                                    campo is not None
                                    and alvo is not None
                                    and alvo.text.decode() == "self"
                                ):
                                    nome = campo.text.decode()
                                    if nome in exigem_mut:
                                        linha = (
                                            src[: x.start_byte]
                                            .decode("utf-8", "replace")
                                            .count("\n")
                                            + 1
                                        )
                                        problemas.append(
                                            f"{caminho}:{linha}: `self.{nome}()` exige"
                                            f" `&mut self`, mas a funcao recebe `&self`"
                                        )
                        for filho in x.children:
                            olhar(filho)

                    olhar(corpo)
            for filho in no.children:
                conferir(filho)

        conferir(arvore)
    return problemas


def verificar_ajuda():
    """O texto do `ajuda` como o Rust o enxerga: os comandos e a coluna.

    A armadilha: dentro de literal de Rust, `\` no fim da linha apaga o
    newline **e os espacos do inicio da linha seguinte**. Um `AJUDA` escrito
    com espacos literais perde o recuo inteiro, as linhas comecam na coluna 0,
    e o teste `starts_with("  ")` nao acha comando nenhum.

    Foi erro real, custou uma rodada: `cargo test` respondeu "esperava ao menos
    8 comandos". Este checador interpreta o literal e roda as mesmas
    verificacoes aqui, sem compilador.
    """
    import importlib.util

    # Importar `conferir_ajuda` geraria `tools/__pycache__/*.pyc` a cada
    # execucao — arquivo binario no repositorio por acidente (aconteceu uma
    # vez). O `.gitignore` cobre, mas nem gerar e' melhor.
    sys.dont_write_bytecode = True

    caminho_script = os.path.join(os.path.dirname(os.path.abspath(__file__)), "conferir_ajuda.py")
    if not os.path.exists(caminho_script):
        return []
    spec = importlib.util.spec_from_file_location("conferir_ajuda", caminho_script)
    modulo = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(modulo)

    texto = modulo.valor_do_ajuda()
    problemas = []

    comandos = [
        l
        for l in texto.split("\n")
        if l.startswith("  ")
        and l.strip()
        and l.strip()[0].isalpha()
        and "acrescente" not in l
    ]
    # O numero esperado vem do `conferir_ajuda.py`, nao daqui. Antes esta
    # funcao tinha a propria copia do `9` e as duas saiam de sincronia na
    # primeira vez que um comando novo entrou — duas fontes para o mesmo
    # numero e' o defeito que este projeto vive consertando.
    esperados = getattr(modulo, "ESPERADOS", None)
    coluna = getattr(modulo, "COLUNA", 24)
    if esperados is None:
        problemas.append("conferir_ajuda.py nao define ESPERADOS")
        return problemas

    if len(comandos) != esperados:
        problemas.append(
            f"ajuda: esperava {esperados} comandos, achei {len(comandos)}"
            f" (literal perdeu o recuo?)"
        )
        return problemas

    colunas = {l.rfind("  ") + 2 for l in comandos}
    if colunas != {coluna}:
        problemas.append(f"ajuda: descricoes nas colunas {sorted(colunas)}, esperado {coluna}")

    return problemas


def verificar_comandos_em_doc():
    """Comando citado na documentacao que nao existe no `AJUDA`.

    Erro real: escrevi `guilume abrir C: 3` em `docs/etapa-3.md` e no resumo
    da sessao antes de o binario existir no PATH de quem le. A pessoa copia o
    comando, o PowerShell responde "O termo 'guilume' nao e' reconhecido" e a
    conclusao natural e' que o programa esta quebrado.

    A regra: todo `guilume <subcomando>` citado em `.md` precisa aparecer no
    `AJUDA`. Assim, documentacao e ajuda contam a mesma historia — e um comando
    novo obriga a mexer nos dois.
    """
    import os as _os

    problemas = []
    caminho_script = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), "conferir_ajuda.py")
    if not _os.path.exists(caminho_script):
        return problemas

    import importlib.util

    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location("conferir_ajuda_doc", caminho_script)
    modulo = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(modulo)
    texto_ajuda = modulo.valor_do_ajuda()

    conhecidos = {"guilume"}  # o proprio programa
    for linha in texto_ajuda.split("\n"):
        pedaco = linha.strip()
        if not pedaco:
            continue
        primeira = pedaco.split()[0]
        if primeira and primeira[0].isalpha() and " " not in primeira:
            conhecidos.add(primeira)

    for caminho in glob.glob("docs/*.md") + glob.glob("*.md"):
        for numero, linha in enumerate(open(caminho, encoding="utf-8"), 1):
            for achado in __import__("re").finditer(r"\bguilume\s+([a-z][a-z-]*)", linha):
                sub = achado.group(1)
                if sub in conhecidos:
                    continue
                # `guilume` seguido de nome de arquivo ou variavel nao e' comando
                if sub in ("e", "o", "a", "no", "na", "de"):
                    continue
                problemas.append(
                    f"{caminho}:{numero}: `guilume {sub}` nao esta no AJUDA"
                )
    return problemas


def main():
    grupos = [
        ("sintaxe", verificar_sintaxe()),
        ("escapes em literal", verificar_escapes()),
        ("chamadas nao resolvidas", verificar_chamadas()),
        ("mutabilidade", verificar_mut()),
        ("ordem de declaracao", verificar_ordem_declaracao()),
        ("match exaustivo", verificar_match_exaustivo()),
        ("nomes duplicados", verificar_duplicados()),
        ("struct incompleto", verificar_struct_incompleto()),
        ("self mutavel", verificar_self_mutavel()),
        ("self fora de impl", verificar_self_fora_de_impl()),
        ("texto do ajuda", verificar_ajuda()),
        ("comando citado em doc existe", verificar_comandos_em_doc()),
    ]
    total = 0
    for nome, problemas in grupos:
        if problemas:
            total += len(problemas)
            print(f"FALHOU {nome}: {len(problemas)}")
            for linha in problemas:
                print(f"    {linha}")
        else:
            print(f"ok     {nome}")

    if total:
        print(f"\n{total} problema(s).")
        return 1
    print("\nTudo limpo. (Nao substitui `cargo test`: cobre so o que da sem compilador.)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
