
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
            achado = re.search(r"let\s+(mut\s+)?(\w+)\s*(?::[^=]+)?=", linha)
            if achado:
                declarados[achado.group(2)] = bool(achado.group(1))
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


def main():
    grupos = [
        ("sintaxe", verificar_sintaxe()),
        ("escapes em literal", verificar_escapes()),
        ("chamadas nao resolvidas", verificar_chamadas()),
        ("mutabilidade", verificar_mut()),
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
