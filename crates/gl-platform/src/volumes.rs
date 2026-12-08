//! Listagem de discos e pendrives.
//!
//! No Windows, a lista sai de `GetLogicalDrives` + `GetDiskFreeSpaceExW` +
//! `GetVolumeInformationW` (em [`crate::win`]). Fora do Windows — e nos testes
//! automatizados — existe [`listar_simulado`], com a mesma assinatura, para que
//! a interface e o banco possam ser exercitados sem hardware.
//!
//! O que **nunca** sai daqui: `\\.\Volume{...}`, GUID de volume, número de
//! série. Esses dados só servem para identificar o disco entre reinícios e
//! ficam no banco, não na tela.

use gl_core::{FileSystem, Volume, VolumeId, VolumeKind};

/// Lista os discos conectados agora, do sistema para os removíveis.
///
/// Unidades óticas vazias e unidades de rede desconectadas **não** entram:
/// elas só gerariam ruído em "Meus espaços".
pub fn listar() -> Vec<Volume> {
    #[cfg(windows)]
    {
        crate::win::listar_volumes()
    }
    #[cfg(not(windows))]
    {
        listar_simulado()
    }
}

/// Discos de exemplo, com o mesmo formato do Windows.
///
/// Usado fora do Windows (protótipo, testes, documentação) para que o resto do
/// código não precise de `cfg` nenhum.
pub fn listar_simulado() -> Vec<Volume> {
    vec![
        Volume {
            id: VolumeId::NOVO,
            letra: "C:".into(),
            rotulo: "Windows".into(),
            kind: VolumeKind::Interno,
            filesystem: FileSystem::Ntfs,
            total: 512_000_000_000,
            livre: 71_000_000_000,
            online: true,
        },
        Volume {
            id: VolumeId::NOVO,
            letra: "D:".into(),
            rotulo: "Dados".into(),
            kind: VolumeKind::Interno,
            filesystem: FileSystem::Ntfs,
            total: 1_000_000_000_000,
            livre: 412_000_000_000,
            online: true,
        },
        Volume {
            id: VolumeId::NOVO,
            letra: "E:".into(),
            rotulo: "KINGSTON".into(),
            kind: VolumeKind::Removivel,
            filesystem: FileSystem::Fat,
            total: 32_000_000_000,
            livre: 8_000_000_000,
            online: true,
        },
    ]
}

/// Traduz o código de tipo do Windows para o tipo do domínio.
///
/// Recebe o valor de `GetDriveTypeW`; separado da chamada para poder ser
/// testado sem Windows.
pub fn classificar_drive_type(tipo: u32) -> Option<VolumeKind> {
    match tipo {
        2 => Some(VolumeKind::Removivel), // DRIVE_REMOVABLE
        3 => Some(VolumeKind::Interno),   // DRIVE_FIXED
        4 => Some(VolumeKind::Rede),      // DRIVE_REMOTE
        5 => None,                        // DRIVE_CDROM — ignorado de propósito
        6 => Some(VolumeKind::Removivel), // DRIVE_RAMDISK
        _ => Some(VolumeKind::Desconhecido),
    }
}

/// Traduz o nome do sistema de arquivos que o Windows devolve.
pub fn classificar_filesystem(nome: &str) -> FileSystem {
    match nome.to_ascii_uppercase().as_str() {
        "NTFS" => FileSystem::Ntfs,
        "FAT" | "FAT32" | "EXFAT" => FileSystem::Fat,
        "REFS" => FileSystem::ReFs,
        _ => FileSystem::Outro,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulado_tem_discos_de_tipos_diferentes() {
        let lista = listar_simulado();
        assert!(lista.iter().any(|v| v.kind == VolumeKind::Interno));
        assert!(lista.iter().any(|v| v.kind == VolumeKind::Removivel));
    }

    #[test]
    fn unidade_de_cd_fica_de_fora() {
        assert_eq!(classificar_drive_type(5), None);
    }

    #[test]
    fn classifica_tipos_do_windows() {
        assert_eq!(classificar_drive_type(3), Some(VolumeKind::Interno));
        assert_eq!(classificar_drive_type(2), Some(VolumeKind::Removivel));
        assert_eq!(classificar_drive_type(4), Some(VolumeKind::Rede));
    }

    #[test]
    fn reconhece_sistema_de_arquivos() {
        assert_eq!(classificar_filesystem("NTFS"), FileSystem::Ntfs);
        assert_eq!(classificar_filesystem("exFAT"), FileSystem::Fat);
        assert_eq!(classificar_filesystem("REFS"), FileSystem::ReFs);
        assert_eq!(classificar_filesystem("CDFS"), FileSystem::Outro);
    }

    #[test]
    fn nenhum_disco_simulado_esta_sem_espaco() {
        for v in listar_simulado() {
            assert!(v.total > 0, "{} sem tamanho", v.letra);
            assert!(v.livre <= v.total, "{} com mais livre do que total", v.letra);
        }
    }
}
