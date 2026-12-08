//! Discos e pendrives — o que a pessoa vê em **Meus espaços**.
//!
//! O tipo não carrega `\\.\Volume{...}` nem GUID: isso fica em
//! `gl-platform`. Aqui só entra o que a interface mostra.

use crate::ids::VolumeId;
use serde::{Deserialize, Serialize};

/// Que tipo de disco é.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumeKind {
    /// HD ou SSD interno.
    Interno,
    /// HD ou SSD externo (USB).
    Externo,
    /// Pendrive ou cartão.
    Removivel,
    /// Unidade de rede mapeada.
    Rede,
    /// Não deu para saber (disco virtual, unidade ótica…).
    Desconhecido,
}

impl VolumeKind {
    /// Texto para a tela.
    pub fn label(self) -> &'static str {
        match self {
            Self::Interno => "interno",
            Self::Externo => "externo",
            Self::Removivel => "removível",
            Self::Rede => "na rede",
            Self::Desconhecido => "disco",
        }
    }

    /// Ícone lógico (o desenho fica na interface).
    pub fn icon(self) -> &'static str {
        match self {
            Self::Interno => "disk",
            Self::Externo => "usb",
            Self::Removivel => "usb",
            Self::Rede => "cloud",
            Self::Desconhecido => "disk",
        }
    }
}

/// Sistema de arquivos, só para diagnóstico e para saber o que esperar
/// (o NTFS guarda datas de acesso; o FAT32 não guarda nada além do básico).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileSystem {
    /// NTFS — o normal no Windows.
    Ntfs,
    /// FAT32/exFAT — pendrives.
    Fat,
    /// ReFS ou outro formato moderno.
    ReFs,
    /// Unidade de rede.
    Outro,
}

impl FileSystem {
    /// Texto curto para a tela; o usuário comum não precisa disso, mas quem
    /// precisa (pendrive que não aceita arquivo grande) entende na hora.
    pub fn label(self) -> &'static str {
        match self {
            Self::Ntfs => "NTFS",
            Self::Fat => "FAT/exFAT",
            Self::ReFs => "ReFS",
            Self::Outro => "—",
        }
    }
}

/// Um disco ou pendrive conhecido.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    /// Id no banco (ou [`VolumeId::NOVO`] antes de gravar).
    pub id: VolumeId,
    /// Letra: `"C:"`.
    pub letra: String,
    /// Rótulo dado pelo fabricante ou pelo usuário: `"Windows"`, `"KINGSTON"`.
    pub rotulo: String,
    /// Tipo do disco.
    pub kind: VolumeKind,
    /// Sistema de arquivos.
    pub filesystem: FileSystem,
    /// Tamanho total em bytes.
    pub total: u64,
    /// Espaço livre em bytes, na última leitura.
    pub livre: u64,
    /// `true` quando está conectado agora.
    pub online: bool,
}

impl Volume {
    /// Espaço usado em bytes.
    pub fn usado(&self) -> u64 {
        self.total.saturating_sub(self.livre)
    }

    /// Percentual usado, de 0.0 a 1.0.
    pub fn percentual_usado(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.usado() as f64 / self.total as f64) as f32
    }

    /// Nome para a tela: usa o rótulo quando existe, senão a letra.
    ///
    /// `("KINGSTON (E:)", "E:")`
    pub fn nome_exibicao(&self) -> String {
        let rotulo = self.rotulo.trim();
        if rotulo.is_empty() {
            self.letra.clone()
        } else {
            format!("{rotulo} ({})", self.letra)
        }
    }

    /// Caminho raiz no Windows: `"C:\"`.
    pub fn raiz(&self) -> String {
        format!("{}\\", self.letra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pendrive() -> Volume {
        Volume {
            id: VolumeId(1),
            letra: "E:".into(),
            rotulo: "KINGSTON".into(),
            kind: VolumeKind::Removivel,
            filesystem: FileSystem::Fat,
            total: 32_000_000_000,
            livre: 8_000_000_000,
            online: true,
        }
    }

    #[test]
    fn nome_mostra_rotulo_e_letra() {
        assert_eq!(pendrive().nome_exibicao(), "KINGSTON (E:)");
    }

    #[test]
    fn sem_rotulo_mostra_so_a_letra() {
        let mut v = pendrive();
        v.rotulo = "   ".into();
        assert_eq!(v.nome_exibicao(), "E:");
    }

    #[test]
    fn calcula_espaco_usado() {
        let v = pendrive();
        assert_eq!(v.usado(), 24_000_000_000);
        assert!((v.percentual_usado() - 0.75).abs() < 0.001);
    }

    #[test]
    fn disco_sem_leitura_nao_divide_por_zero() {
        let mut v = pendrive();
        v.total = 0;
        v.livre = 0;
        assert_eq!(v.percentual_usado(), 0.0);
    }

    #[test]
    fn raiz_termina_com_barra() {
        assert_eq!(pendrive().raiz(), "E:\\");
    }
}
