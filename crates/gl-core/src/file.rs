//! Arquivos e pastas do ponto de vista de quem usa o programa.
//!
//! Nada de inode, MFT ou índice de sistema aqui: o que interessa é
//! **o que a pessoa vê** — nome, onde está, quanto ocupa, quando mudou.

use crate::ids::{CategoryId, FileId, FolderId, VolumeId};
use crate::size::format_size;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// O que é o item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// Pasta.
    Pasta,
    /// Documento (texto, planilha, PDF…).
    Documento,
    /// Imagem.
    Imagem,
    /// Vídeo.
    Video,
    /// Áudio.
    Audio,
    /// Programa instalador ou executável.
    Programa,
    /// Arquivo compactado (zip, rar, 7z…).
    Compactado,
    /// Qualquer outra coisa.
    Outro,
}

impl EntryKind {
    /// Deduz o tipo pela extensão. Sem extensão e sem pasta → [`EntryKind::Outro`].
    pub fn pela_extensao(nome: &str) -> Self {
        let ext = Path::new(nome)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match ext.as_str() {
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "ods"
            | "csv" | "ppt" | "pptx" | "odp" => Self::Documento,
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "tif" | "tiff" | "svg" => {
                Self::Imagem
            }
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" => Self::Video,
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" => Self::Audio,
            "exe" | "msi" | "msix" | "appx" => Self::Programa,
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => Self::Compactado,
            _ => Self::Outro,
        }
    }

    /// Texto para a tela.
    pub fn label(self) -> &'static str {
        match self {
            Self::Pasta => "Pasta",
            Self::Documento => "Documento",
            Self::Imagem => "Imagem",
            Self::Video => "Vídeo",
            Self::Audio => "Música e áudio",
            Self::Programa => "Programa",
            Self::Compactado => "Arquivo compactado",
            Self::Outro => "Arquivo",
        }
    }

    /// Ícone lógico usado pelo protótipo e pelo egui.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Pasta => "folder",
            Self::Documento => "doc",
            Self::Imagem => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Programa => "app",
            Self::Compactado => "zip",
            Self::Outro => "file",
        }
    }

    /// `true` para tipos em que a prévia visual faz sentido.
    pub fn tem_previa_visual(self) -> bool {
        matches!(self, Self::Imagem | Self::Video | Self::Documento)
    }
}

/// Uma linha da lista de arquivos.
///
/// Os tamanhos e datas vêm da última leitura; a interface deixa claro quando
/// o dado é **Confirmado** (lido agora) ou **Estimado** (de uma leitura
/// anterior). Essa distinção é regra do projeto, não enfeite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRecord {
    /// Id no banco.
    pub id: FileId,
    /// Disco onde está.
    pub volume: VolumeId,
    /// Pasta onde está.
    pub pasta: FolderId,
    /// Nome com extensão: `"Orçamento 2026.pdf"`.
    pub nome: String,
    /// Caminho completo.
    pub caminho: PathBuf,
    /// Tipo deduzido.
    pub kind: EntryKind,
    /// Tamanho em bytes.
    pub tamanho: u64,
    /// Modificado pela última vez (epoch em segundos).
    pub modificado_em: i64,
    /// Última vez que foi aberto (epoch em segundos); `None` quando o sistema
    /// não guarda essa informação.
    pub aberto_em: Option<i64>,
    /// Assunto atribuído, se houver.
    pub assunto: Option<CategoryId>,
    /// `true` quando está em pasta protegida (nunca entra em organização).
    pub protegido: bool,
    /// `true` quando estava em uso na última leitura.
    pub em_uso: bool,
}

impl FileRecord {
    /// Extensão em minúsculas, sem ponto. Vazio quando não há.
    pub fn extensao(&self) -> String {
        Path::new(&self.nome)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase()
    }

    /// "6,8 GB" — texto pronto para a tela.
    pub fn tamanho_legivel(&self) -> String {
        format_size(self.tamanho)
    }

    /// `true` quando pode entrar em uma organização/limpeza.
    ///
    /// Pasta protegida e arquivo em uso ficam de fora **sempre** — não é
    /// escolha da tela, é regra do domínio.
    pub fn pode_ser_organizado(&self) -> bool {
        !self.protegido && !self.em_uso
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arquivo(nome: &str, protegido: bool, em_uso: bool) -> FileRecord {
        FileRecord {
            id: FileId(1),
            volume: VolumeId(1),
            pasta: FolderId(2),
            nome: nome.into(),
            caminho: PathBuf::from(format!("C:\\Users\\Ana\\{nome}")),
            kind: EntryKind::pela_extensao(nome),
            tamanho: 1_000_000,
            modificado_em: 0,
            aberto_em: None,
            assunto: None,
            protegido,
            em_uso,
        }
    }

    #[test]
    fn reconhece_tipo_pela_extensao() {
        assert_eq!(EntryKind::pela_extensao("foto.JPG"), EntryKind::Imagem);
        assert_eq!(EntryKind::pela_extensao("nota.pdf"), EntryKind::Documento);
        assert_eq!(EntryKind::pela_extensao("show.mkv"), EntryKind::Video);
        assert_eq!(EntryKind::pela_extensao("musica.flac"), EntryKind::Audio);
        assert_eq!(EntryKind::pela_extensao("setup.exe"), EntryKind::Programa);
        assert_eq!(EntryKind::pela_extensao("backup.7z"), EntryKind::Compactado);
        assert_eq!(EntryKind::pela_extensao("LEIAME"), EntryKind::Outro);
    }

    #[test]
    fn extensao_sai_em_minusculas_e_sem_ponto() {
        assert_eq!(arquivo("Relatório.PDF", false, false).extensao(), "pdf");
        assert_eq!(arquivo("LEIAME", false, false).extensao(), "");
    }

    #[test]
    fn protegido_ou_em_uso_nunca_entra_na_organizacao() {
        assert!(arquivo("a.txt", false, false).pode_ser_organizado());
        assert!(!arquivo("a.txt", true, false).pode_ser_organizado());
        assert!(!arquivo("a.txt", false, true).pode_ser_organizado());
    }

    #[test]
    fn tamanho_legivel_usa_virgula() {
        assert_eq!(arquivo("a.bin", false, false).tamanho_legivel(), "1 MB");
    }
}
