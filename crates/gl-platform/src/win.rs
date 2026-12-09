//! A casca fina sobre a API do Windows.
//!
//! Só este arquivo conhece `windows-sys`. As funções devolvem tipos do
//! `gl-core`; qualquer falha de uma unidade é ignorada individualmente (um
//! pendrive pode ser removido no meio da leitura) em vez de derrubar a lista.
//!
//! Versão das crates: `windows-sys 0.52`. Se a API mudar em versões novas, é
//! aqui que se ajusta — nada mais no projeto precisa saber.

use gl_core::{FileSystem, Volume, VolumeId, VolumeKind};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;

use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};


/// Buffers de caminho no Windows têm limite de 261 caracteres por padrão.
const TAMANHO_BUFFER: usize = 261;

/// Lista as unidades visíveis agora.
pub fn listar_volumes() -> Vec<Volume> {
    let mut volumes = Vec::new();

    // SAFETY: GetLogicalDrives não recebe ponteiro e não falha de forma
    // perigosa; o valor 0 significa "nenhuma unidade".
    let mascara = unsafe { GetLogicalDrives() };

    for indice in 0..26u32 {
        if mascara & (1 << indice) == 0 {
            continue;
        }
        let letra = (b'A' + indice as u8) as char;
        let raiz = format!("{letra}:\\");
        let wide = to_wide(&raiz);

        // SAFETY: `wide` é uma string terminada em nulo e válida durante a chamada.
        let tipo = unsafe { GetDriveTypeW(wide.as_ptr()) };
        let Some(kind) = super::volumes::classificar_drive_type(tipo) else {
            continue; // unidade ótica
        };

        let Some((total, livre)) = espaco(&wide) else {
            continue; // mídia ausente num leitor de cartão, por exemplo
        };

        let (rotulo, filesystem) = informacoes(&wide);

        volumes.push(Volume {
            id: VolumeId::NOVO,
            letra: format!("{letra}:"),
            rotulo,
            kind,
            filesystem,
            total,
            livre,
            online: true,
        });
    }

    // Sistema primeiro, depois os outros discos, removíveis por último.
    volumes.sort_by_key(|v| match v.kind {
        VolumeKind::Interno => 0,
        VolumeKind::Externo => 1,
        VolumeKind::Rede => 2,
        VolumeKind::Removivel => 3,
        VolumeKind::Desconhecido => 4,
    });
    volumes
}

fn espaco(raiz: &[u16]) -> Option<(u64, u64)> {
    let mut livre_para_usuario = 0u64;
    let mut total = 0u64;
    let mut total_livre = 0u64;

    // SAFETY: três ponteiros para u64 válidos; a raiz é terminada em nulo.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            raiz.as_ptr(),
            &mut livre_para_usuario,
            &mut total,
            &mut total_livre,
        )
    };
    if ok == 0 || total == 0 {
        return None;
    }
    Some((total, total_livre))
}

fn informacoes(raiz: &[u16]) -> (String, FileSystem) {
    let mut nome = vec![0u16; TAMANHO_BUFFER];
    let mut fs = vec![0u16; TAMANHO_BUFFER];
    let mut serial = 0u32;
    let mut tamanho_max = 0u32;
    let mut flags = 0u32;

    // SAFETY: todos os buffers foram alocados com o tamanho informado nos
    // parâmetros seguintes; ponteiros válidos durante a chamada.
    let ok = unsafe {
        GetVolumeInformationW(
            raiz.as_ptr(),
            nome.as_mut_ptr(),
            TAMANHO_BUFFER as u32,
            &mut serial,
            &mut tamanho_max,
            &mut flags,
            fs.as_mut_ptr(),
            TAMANHO_BUFFER as u32,
        )
    };
    if ok == 0 {
        return (String::new(), FileSystem::Outro);
    }

    let rotulo = from_wide(&nome);
    let sistema = from_wide(&fs);
    (rotulo, super::volumes::classificar_filesystem(&sistema))
}

/// Executa o Explorer com uma linha de parâmetros **crua**.
///
/// ## O defeito que isto corrige
///
/// A primeira versão usava `Command::new("explorer.exe").arg("/select,…")` e o
/// Explorer abriu **Documentos**. A causa não era o caminho: era o Rust. Para
/// um argumento com espaço, o `Command` põe o **token inteiro** entre aspas:
///
/// ```text
/// queríamos:  /select,"C:\Users\Ana\Meu Drive\x.zip"
/// ele passou:  "/select,C:\Users\Ana\Meu Drive\x.zip"
/// ```
///
/// Com a aspa na posição 0 o Explorer não reconhece `/select` como chave, e o
/// que ele faz com argumento que não entende é abrir a pasta padrão.
///
/// `ShellExecuteW` recebe `lpParameters` como texto cru, sem requotar: o que a
/// string diz é o que o Explorer lê. É o mesmo caminho do menu de contexto.
///
/// ## Por que o literal `1` no último parâmetro
///
/// É `SW_SHOWNORMAL`. Usar a constante exigiria a feature
/// `Win32_UI_WindowsAndMessaging` e dependeria do nome dela, que mudou entre
/// versões do `windows-sys` — e este código não pode ser compilado fora do
/// Windows para conferir. O valor é estável desde o Windows 3.1 e está aqui
/// escrito para que a escolha seja visível, não um número mágico.
pub fn executar_explorer(parametros: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;

    const SW_SHOWNORMAL: i32 = 1;

    let verbo = to_wide("open");
    let programa = to_wide("explorer.exe");
    let params = to_wide(parametros);

    // SAFETY: os três ponteiros vêm de `Vec<u16>` terminados em nulo e vivem
    // até o fim da chamada; os demais são nulos/constantes aceitos pela API.
    let codigo = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verbo.as_ptr(),
            programa.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;

    // Por convenção do `ShellExecute`, retorno até 32 é falha. Os casos reais
    // aqui: 2 (arquivo não encontrado — o índice ficou velho) e 5
    // (SE_ERR_ACCESSDENIED — pasta protegida).
    if codigo <= 32 {
        return Err(match codigo {
            2 => String::from("o arquivo não está mais no disco"),
            5 => String::from("o Windows não deu permissão para abrir essa pasta"),
            outro => format!("o Windows recusou abrir (código {outro})"),
        });
    }
    Ok(())
}

fn to_wide(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buffer: &[u16]) -> String {
    let fim = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    OsString::from_wide(&buffer[..fim])
        .to_string_lossy()
        .into_owned()
}
