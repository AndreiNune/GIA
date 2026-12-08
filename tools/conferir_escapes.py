#!/usr/bin/env python3
"""Confere o valor que o Rust enxerga nas strings do teste de árvore.

Existe porque o heredoc do shell come barras invertidas e faz um fonte
correto parecer errado (ou o contrário). Aqui o arquivo é lido direto do
disco, sem passar por shell.
"""
import re
import sys

BARRA = chr(92)


def valor_rust(literal):
    """Interpreta um literal de string do Rust como o compilador faria."""
    corpo = literal[1:-1]
    saida = []
    i = 0
    while i < len(corpo):
        if corpo[i] == BARRA:
            saida.append(corpo[i + 1])
            i += 2
        else:
            saida.append(corpo[i])
            i += 1
    return "".join(saida)


def literais_de_string(linha):
    """Devolve cada literal de string da linha, com as aspas.

    Leitor manual em vez de expressão regular: a barra invertida do Windows
    já atrapalhou o diagnóstico duas vezes nesta sessão.
    """
    achados = []
    i = 0
    while i < len(linha):
        if linha[i] == '"':
            j = i + 1
            while j < len(linha) and linha[j] != '"':
                j += 2 if linha[j] == BARRA else 1
            achados.append(linha[i : j + 1])
            i = j + 1
        else:
            i += 1
    return achados


def main():
    with open("crates/gl-cli/src/main.rs", encoding="utf-8") as f:
        fonte = f.read()

    dentro = False
    linhas = []
    for linha in fonte.split("\n"):
        if "fn arvore_nao_cai_toda_na_raiz" in linha:
            dentro = True
            continue
        if dentro:
            if linha == "    }":
                break
            linhas.append(linha)

    problemas = 0
    for linha in linhas:
        for lit in literais_de_string(linha):
            v = valor_rust(lit)
            if "n{nivel}" in lit:
                # precisa virar \n literal + {nivel}: um separador, nada mais
                ok = v == BARRA + "n{nivel}"
                esperado = repr(BARRA + "n{nivel}")
            elif "Users" in v or "ramo" in v:
                if not v.startswith("C:"):
                    # não é caminho: `vec!["Users"]` num assert
                    continue
                # Comparação exata: uma barra a menos junta dois nomes e o
                # caminho deixa de existir na árvore.
                ok = v.count(BARRA) >= 1 and BARRA * 2 not in v
                esperado = "barras simples, sem '\\\\\\\\'"
            else:
                continue
            marca = "ok  " if ok else "ERRO"
            if not ok:
                problemas += 1
            print(f"{marca} fonte={lit}")
            print(f"     rust enxerga={v!r}  esperado={esperado}")

    print()
    if problemas:
        print(f"{problemas} literal(is) errado(s).")
        return 1
    print("Todos os literais batem.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
