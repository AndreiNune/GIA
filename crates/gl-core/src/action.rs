//! Ações sobre arquivos e a confirmação humana.
//!
//! ## Por que um tipo em vez de um `bool`
//!
//! Se `apagar` recebesse `confirmado: bool`, alguém acabaria passando `true`
//! por engano e a regra de ouro cairia. [`Confirmation`] só existe se a pessoa
//! digitou a palavra no diálogo, e o único jeito de obtê-la é [`Confirmation::parse`].
//!
//! ```
//! use gl_core::action::Confirmation;
//!
//! let ok = Confirmation::parse("CONFIRMAR").expect("palavra certa");
//! assert_eq!(ok.palavra(), "CONFIRMAR");
//! assert!(Confirmation::parse("  ").is_none());
//! ```

use serde::{Deserialize, Serialize};

/// A palavra que o usuário digita no diálogo de confirmação.
pub const PALAVRA_DE_CONFIRMACAO: &str = "CONFIRMAR";

/// Acima deste tamanho, o diálogo pede uma segunda confirmação (5 GB).
pub const LIMITE_SEGUNDA_CONFIRMACAO: u64 = 5_000_000_000;

/// O que será feito com os arquivos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    /// Mandar para a lixeira do Windows (padrão).
    Lixeira,
    /// Mover para uma pasta organizada.
    Mover,
    /// Renomear seguindo um padrão ("2026-03 Nota fiscal.pdf").
    Renomear,
}

impl ActionKind {
    /// Texto para a tela, conjugado como ação.
    pub fn label(self) -> &'static str {
        match self {
            Self::Lixeira => "Mandar para a lixeira",
            Self::Mover => "Mover para uma pasta",
            Self::Renomear => "Renomear",
        }
    }

    /// `true` quando o destino da ação pode ser desfeito depois.
    pub fn pode_desfazer(self) -> bool {
        matches!(self, Self::Lixeira | Self::Mover)
    }
}

/// Prova de que a pessoa confirmou a ação, digitando a palavra.
///
/// Não é `Clone` por acidente: cada confirmação vale para **um** plano.
#[derive(Debug, PartialEq, Eq)]
pub struct Confirmation {
    autorizada_em: i64,
}

impl Confirmation {
    /// Único caminho: a pessoa digitou exatamente `CONFIRMAR`.
    ///
    /// Espaços nas pontas são tolerados (colar de outro lugar é comum);
    /// maiúsculas não — aceitar "confirmar" abriria espaço para confirmar sem
    /// ler, que é justamente o que o diálogo quer evitar.
    pub fn parse(texto: &str) -> Option<Self> {
        if texto.trim() != PALAVRA_DE_CONFIRMACAO {
            return None;
        }
        Some(Self {
            autorizada_em: now_epoch(),
        })
    }

    /// Palavra digitada (para registro no histórico).
    pub fn palavra(&self) -> &'static str {
        PALAVRA_DE_CONFIRMACAO
    }

    /// Quando foi dada (epoch em segundos).
    pub fn autorizada_em(&self) -> i64 {
        self.autorizada_em
    }
}

/// Regra da segunda confirmação: planos grandes exigem duas etapas.
pub fn precisa_segunda_confirmacao(tamanho_total: u64) -> bool {
    tamanho_total >= LIMITE_SEGUNDA_CONFIRMACAO
}

fn now_epoch() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_aceita_a_palavra_exata() {
        assert!(Confirmation::parse("CONFIRMAR").is_some());
        assert!(Confirmation::parse("  CONFIRMAR\n").is_some());
    }

    #[test]
    fn recusa_variacoes() {
        for ruim in ["confirmar", "Confirmar", "CONFIRMA", "ok", "", "CONFIRMAR!"]
        {
            assert!(Confirmation::parse(ruim).is_none(), "aceitou {ruim:?}");
        }
    }

    #[test]
    fn registra_o_horario() {
        let c = Confirmation::parse("CONFIRMAR").unwrap();
        assert!(c.autorizada_em() > 1_700_000_000);
        assert_eq!(c.palavra(), "CONFIRMAR");
    }

    #[test]
    fn lista_grande_pede_duas_confirmacoes() {
        assert!(!precisa_segunda_confirmacao(4_999_999_999));
        assert!(precisa_segunda_confirmacao(5_000_000_000));
    }

    #[test]
    fn mover_e_lixeira_podem_desfazer_renomear_nao() {
        assert!(ActionKind::Lixeira.pode_desfazer());
        assert!(ActionKind::Mover.pode_desfazer());
        assert!(!ActionKind::Renomear.pode_desfazer());
    }
}
