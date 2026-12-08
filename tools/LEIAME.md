# Ferramentas de verificação

Este projeto é desenvolvido num ambiente sem `rustc`. `cargo test` no Windows
do usuário é o juiz final, mas cada erro só descoberto lá custa um ciclo
completo de ida e volta.

## `verificar.py`

Precisa de duas bibliotecas (uma vez só):

```powershell
python -m pip install tree_sitter tree_sitter_rust
```

Depois:

```powershell
python3 tools/verificar.py
```

Checa, com árvore sintática (`tree_sitter_rust`):

1. **sintaxe** de todos os `.rs`;
2. **escape inválido em literal de texto** — `"C:\Users"` precisa ser `r"C:\Users"`;
3. **chamada a função inexistente** no arquivo;
4. **`&mut self` em receptor declarado sem `mut`**;
5. **atribuição a variável sem `mut`**.

Sai com código 1 quando encontra problema, o que permite usar em `&&` antes de
um commit.

### Por que precisa de `tree_sitter` e não de expressão regular

Tentei a versão "sem dependência" e ela deu **65 falsos positivos**: atributos
(`#[derive(...)]`, `#[cfg(...)]`) parecem chamadas de função, e campos de macro
também. Uma ferramenta que grita 65 vezes por nada deixa de ser usada — e aí não
protege ninguém. A árvore sintática de verdade custa duas bibliotecas e acerta.

### O que ele **não** cobre

Tipos, traits, lifetimes, empréstimos, e erro de SQL (nenhum compilador pega
isso — só teste com banco de verdade). As consultas SQL são validadas
separadamente rodando o mesmo SQL em `sqlite3` com dados de amostra.

## Antes de enviar qualquer mudança

```powershell
python3 tools/verificar.py && git add -A && git commit -m "..."
```
