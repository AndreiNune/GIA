#!/usr/bin/env python3
"""Reescreve o teste de escala sem barras invertidas no fonte.

O teste é sobre a *montagem da árvore*, não sobre escapes do Windows. Deixar
`\\` no fonte fez esta sessão gastar três diagnósticos errados. Aqui a barra
vem de `char::from(92)`, que não tem ambiguidade nenhuma.
"""
import sys

BARRA = chr(92)

ANTES = '''        let mut pastas = Vec::new();
        // Os ancestrais precisam existir: sem eles toda pasta viraria órfã e
        // cairia na raiz pelo caminho de segurança — o teste passaria a medir
        // outra coisa.
        pastas.push(na_arvore("C:\\\\Users", 0, 0, false));
        pastas.push(na_arvore("C:\\\\Users\\\\Ana", 0, 0, false));
        for ramo in 0..10 {
            // 10 ramos de 200 níveis: caminhos longos, ancestrais comuns.
            let mut caminho = format!("C:\\\\Users\\\\Ana\\\\ramo{ramo}");
            pastas.push(na_arvore(&caminho, 10, 1, false));
            for nivel in 0..200 {
                caminho.push_str(&format!("\\\\n{nivel}"));
                pastas.push(na_arvore(&caminho, 10, 1, false));
            }
        }'''

DEPOIS = '''        // A barra vem de `char::from(92)` em vez de aparecer no fonte: assim
        // este teste fala de árvore, e não de escape de string.
        let b = char::from(92).to_string();
        let separa = |a: &str, c: &str| format!("{a}{b}{c}");

        let mut pastas = Vec::new();
        // Os ancestrais precisam existir: sem eles toda pasta viraria órfã e
        // cairia na raiz pelo caminho de segurança — o teste passaria a medir
        // outra coisa.
        let users = separa("C:", "Users");
        pastas.push(na_arvore(&users, 0, 0, false));
        let ana = separa(&users, "Ana");
        pastas.push(na_arvore(&ana, 0, 0, false));
        for ramo in 0..10 {
            // 10 ramos de 200 níveis: caminhos longos, ancestrais comuns.
            let mut caminho = separa(&ana, &format!("ramo{ramo}"));
            pastas.push(na_arvore(&caminho, 10, 1, false));
            for nivel in 0..200 {
                caminho = separa(&caminho, &format!("n{nivel}"));
                pastas.push(na_arvore(&caminho, 10, 1, false));
            }
        }'''

caminho = "crates/gl-cli/src/main.rs"
fonte = open(caminho, encoding="utf-8").read()

if ANTES not in fonte:
    print("Trecho de origem nao encontrado. O fonte tem:")
    for linha in fonte.split("\n"):
        if "na_arvore(&caminho" in linha or "push_str" in linha:
            print("   ", repr(linha))
    sys.exit(1)

fonte = fonte.replace(ANTES, DEPOIS)
open(caminho, "w", encoding="utf-8").write(fonte)
print("Teste reescrito sem barras literais.")
