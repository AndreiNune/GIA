//! Ler um disco inteiro e guardar no banco, em uma chamada.
//!
//! Junta as peças que já existem: lista os discos (`gl-platform`), grava-os
//! (`gl-store`), percorre a raiz ([`crate::Leitura`]) e grava os arquivos em
//! lote — **em uma passada só**. Contar primeiro e gravar depois custaria o
//! dobro de leitura e poderia ver um disco diferente do que foi contado.
//!
//! O que **não** faz parte desta etapa: rodar em segundo plano, retomar de onde
//! parou depois de fechar o programa e ler só o que mudou. Isso é a Etapa 4, com
//! o daemon. Aqui a leitura é uma chamada só, que termina quando termina.

use crate::gravacao::TAMANHO_DO_LOTE;
use crate::{Filtro, Leitura, Progresso, Resultado};
use gl_core::{Error, Result};
use gl_store::{ArquivoNovo, Db};
use std::path::{Path, PathBuf};

/// O que foi lido e onde.
#[derive(Clone, Debug)]
pub struct LeituraDeDisco {
    /// Disco lido (`"C:"`).
    pub letra: String,
    /// Raiz percorrida (`C:\`).
    pub raiz: PathBuf,
    /// Id do disco no banco.
    pub volume_id: i64,
    /// Arquivos gravados.
    pub gravados: u64,
    /// Números da leitura.
    pub resultado: Resultado,
    /// Quando a varredura começou, em segundos desde 1970.
    ///
    /// O `ler` usa isto para apagar o que a leitura passada viu e esta não viu:
    /// tudo com carimbo anterior a este instante é resto. Guardado aqui (e não
    /// recalculado depois) porque a varredura pode durar minutos — recalcular
    /// no fim apagaria o que foi lido no começo.
    pub comecou_em: i64,
}

/// Lê um disco e grava tudo no banco.
///
/// `letra` aceita `"C:"`, `"C:\"` e `"c"`.
pub fn ler_disco<F>(
    db: &mut Db,
    letra: &str,
    filtro: Filtro,
    mut ao_progredir: F,
) -> Result<LeituraDeDisco>
where
    F: FnMut(&Progresso),
{
    let letra = normalizar_letra(letra)?;
    let raiz = crate::gravacao::raiz_do_disco(&letra);

    // Antes de qualquer gravação: o carimbo das linhas gravadas é maior que
    // este número, e o das antigas é menor. É essa comparação que separa o que
    // continua existindo do que sumiu do disco.
    //
    // O número vem do **próprio banco** (`strftime('%s','now')`), não do
    // `SystemTime` do processo. Os dois deveriam dar o mesmo segundo, mas se
    // divergirem — fuso, NTP ajustando o relógio no meio da leitura, Windows
    // com hora trocada — a comparação `<` que a limpeza usa falha para o lado
    // errado e apaga arquivos que acabaram de ser gravados. Uma fonte só
    // elimina a possibilidade.
    let comecou_em = db.agora_do_banco()?;

    // O perfil sai do filtro **antes** de o filtro ser consumido pelo
    // `Leitura`: é ele que decide se `C:\Users\X` é a conta do dono ou
    // "outra conta" (e portanto protegida). Sem passar isso adiante,
    // `gravar_itens` recai em `pasta_do_usuario()`, que é a conta de quem
    // roda — e um disco externo do usuário pode acabar classificado como
    // alheio.
    let perfil = filtro.perfil.clone();

    // Garante que o disco está no banco antes de gravar arquivos dele.
    let discos = gl_platform::listar();
    db.salvar_volumes(&discos)?;
    let volume_id = db
        .volume_por_letra(&letra)?
        .ok_or_else(|| Error::VolumeMissing(letra.clone()))?
        .id
        .0;

    // Lote acumulado em memória; descarrega no banco a cada TAMANHO_DO_LOTE.
    let mut lote: Vec<ArquivoNovo> = Vec::with_capacity(TAMANHO_DO_LOTE);
    let mut gravados = 0u64;
    let mut erro_de_gravacao: Option<Error> = None;

    let resultado = Leitura::nova(&raiz, filtro).executar_com(
        |p| ao_progredir(p),
        |item| {
            if erro_de_gravacao.is_some() {
                return;
            }
            lote.push(item);
            if lote.len() >= TAMANHO_DO_LOTE {
                match db.gravar_itens_para(volume_id, &lote, perfil.as_deref()) {
                    Ok(()) => {
                        gravados += lote.len() as u64;
                        lote.clear();
                    }
                    Err(e) => erro_de_gravacao = Some(e),
                }
            }
        },
    )?;

    if let Some(e) = erro_de_gravacao {
        return Err(e);
    }

    if !lote.is_empty() {
        db.gravar_itens_para(volume_id, &lote, perfil.as_deref())?;
        gravados += lote.len() as u64;
    }

    Ok(LeituraDeDisco {
        letra,
        raiz,
        volume_id,
        gravados,
        resultado,
        comecou_em,
    })
}


/// Lê uma pasta qualquer sem gravar nada (usado pelos testes e pela prévia).
pub fn ler_pasta(raiz: &Path, filtro: Filtro) -> Result<Vec<ArquivoNovo>> {
    if !raiz.exists() {
        return Err(Error::NotFound(raiz.display().to_string()));
    }
    Leitura::nova(raiz, filtro).coletar(usize::MAX)
}

/// `"c"`, `"C:"`, `"C:\"` → `"C:"`.
pub fn normalizar_letra(texto: &str) -> Result<String> {
    let limpo = texto.trim().trim_end_matches('\\').trim_end_matches(':');
    let mut chars = limpo.chars();
    let letra = chars
        .next()
        .ok_or_else(|| Error::Other("Diga a letra do disco (C:, D:, E:…)".into()))?;
    if !letra.is_ascii_alphabetic() || chars.next().is_some() {
        return Err(Error::Other(format!(
            "\"{texto}\" não parece uma letra de disco. Use C:, D:, E:…"
        )));
    }
    Ok(format!("{}:", letra.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn aceita_as_tres_formas_de_letra() {
        assert_eq!(normalizar_letra("c").unwrap(), "C:");
        assert_eq!(normalizar_letra("C:").unwrap(), "C:");
        assert_eq!(normalizar_letra(r"C:\").unwrap(), "C:");
    }

    #[test]
    fn recusa_o_que_nao_e_letra() {
        assert!(normalizar_letra("").is_err());
        assert!(normalizar_letra("CD:").is_err());
        assert!(normalizar_letra("1:").is_err());
    }

    #[test]
    fn ler_pasta_inexistente_da_erro_claro() {
        let erro = ler_pasta(Path::new(r"Z:\nao-existe"), Filtro::sem_filtro()).unwrap_err();
        assert!(matches!(erro, Error::NotFound(_)));
    }

    #[test]
    fn le_uma_pasta_de_verdade() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.pdf"), vec![0u8; 100]).unwrap();
        fs::write(dir.path().join("b.jpg"), vec![0u8; 200]).unwrap();

        let itens = ler_pasta(dir.path(), Filtro::sem_filtro()).unwrap();
        assert_eq!(itens.len(), 2);
    }
}
