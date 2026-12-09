#!/usr/bin/env python3
"""Interpreta o literal `AJUDA` como o Rust faria e roda o teste do ajuda.

Existe porque a armadilha aqui é invisível no diff: dentro de um literal de
Rust, `\` no fim da linha apaga o newline **e todos os espaços do começo da
linha seguinte**. O `\x20` é o único jeito de ter espaço inicial.

A versão anterior deste arquivo usou espaços literais, o `cargo test` respondeu
"esperava ao menos 8 comandos" (o filtro `starts_with("  ")` não achou nada) e
custou uma rodada do usuário.
"""
import re
import sys

ARQUIVO = "crates/gl-cli/src/main.rs"


def valor_do_ajuda():
    fonte = open(ARQUIVO, encoding="utf-8").read()
    inicio = fonte.index('const AJUDA: &str = "')
    i = fonte.index('"', inicio + len("const AJUDA: &str = ")) + 1

    saida = []
    while i < len(fonte):
        c = fonte[i]
        if c == "\\":
            prox = fonte[i + 1]
            if prox == "n":
                saida.append("\n")
                i += 2
            elif prox == "t":
                saida.append("\t")
                i += 2
            elif prox == '"':
                saida.append('"')
                i += 2
            elif prox == "x":
                saida.append(chr(int(fonte[i + 2 : i + 4], 16)))
                i += 4
            elif prox == "\\":
                saida.append("\\")
                i += 2
            elif prox == "\n":
                # Continuação de linha: come o newline E os espaços seguintes.
                i += 2
                while i < len(fonte) and fonte[i] in " \t":
                    i += 1
            else:
                saida.append(prox)
                i += 2
        elif c == '"':
            break
        else:
            saida.append(c)
            i += 1
    return "".join(saida)


# Quantos comandos a ajuda anuncia e em que coluna as descricoes comecam.
#
# Ficam no topo, e nao dentro de `main`, porque `verificar.py` tambem precisa
# deles: antes cada arquivo tinha a propria copia e as duas saiam de sincronia
# na primeira vez que um comando novo entrava. Numero repetido em dois lugares
# e' um numero que vai divergir.
ESPERADOS = 10
COLUNA = 24


def main():
    texto = valor_do_ajuda()
    problemas = []

    print("Texto que a pessoa vê:")
    print("-" * 60)
    print(texto)
    print("-" * 60)

    # Reproduz `ajuda_alinha_as_descricoes_na_mesma_coluna`.
    comandos = [
        l
        for l in texto.split("\n")
        if l.startswith("  ") and l.strip() and l.strip()[0].isalpha() and "acrescente" not in l
    ]

    # O `>= 8` do teste em Rust deixava passar a perda de um comando — foi o
    # que aconteceu na prova de sabotagem: 9 viraram 8 e a checagem disse "ok".
    # Aqui o número é exato (`ESPERADOS`, no topo), e qualquer comando novo

    # obriga a olhar para o lugar certo.
    if len(comandos) != ESPERADOS:
        problemas.append(
            f"esperava exatamente {ESPERADOS} comandos, achei {len(comandos)}"
        )

    colunas = set()
    for linha in comandos:
        pos = linha.rfind("  ")
        colunas.add(pos + 2)

    if colunas != {COLUNA}:
        problemas.append(f"colunas das descricoes: {sorted(colunas)} (esperado [{COLUNA}])")

    # Reproduz `ajuda_lista_todos_os_comandos`.
    for comando in [
        "volumes", "ler", "maiores", "pastas", "buscar",
        "assuntos", "retrato", "diagnosticar", "ajuda",
    ]:
        if comando not in texto:
            problemas.append(f"comando {comando!r} nao aparece")

    # A linha de continuacao tem de estar alinhada com as descricoes.
    for linha in texto.split("\n"):
        if "acrescente" in linha:
            inicio = len(linha) - len(linha.lstrip(" "))
            if inicio != 24:
                problemas.append(f"continuacao recuada em {inicio}, esperado 24")

    print()
    if problemas:
        for p in problemas:
            print(f"FALHOU: {p}")
        return 1
    print(f"ok: {len(comandos)} comandos, todos com descricao na coluna 24")
    return 0


if __name__ == "__main__":
    sys.exit(main())
