//! O que a leitura ignora.
//!
//! Ler tudo parece o certo, mas não é. Há três razões para pular uma pasta, e
//! cada uma tem o seu nome:
//!
//! | Motivo | Exemplo | Por quê |
//! | --- | --- | --- |
//! | Sistema | `C:\Windows` | Somar isso em "o que pode sair" seria mentira: não pode |
//! | Ponto de montagem | junções e links | Entraria em ciclo e repetiria o mesmo arquivo |
//! | Volume diferente | `D:` dentro de `C:\` | O tamanho já é contado no disco certo |
//!
//! Além disso, pastas que o Windows mantém e o usuário nunca vê
//! (`$Recycle.Bin`, `System Volume Information`, `node_modules`?) — aqui só as
//! do sistema; `node_modules` é conteúdo legítimo do usuário e entra na conta.

use std::path::Path;

/// Por que uma pasta não foi lida.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotivoDePular {
    /// Pasta do sistema (`C:\Windows`, `Program Files`…).
    Sistema,
    /// Pasta de dados de programas dentro do perfil (`AppData`…).
    DadosDePrograma,
    /// Cache de programa (`Code Cache`, `.next`, `.skiko`…): recriado sozinho.
    CacheDePrograma,
    /// Pasta de sincronização em nuvem (só quando a pessoa não incluiu).
    Nuvem,
    /// É um atalho/junção que levaria a outro disco (evita contar duas vezes).
    OutroVolume,
    /// A pasta não pôde ser aberta (permissão, sumiu no meio).
    SemAcesso,
}

impl MotivoDePular {
    /// Texto para o resumo final ("128 pastas do sistema não entraram").
    pub fn descricao(self) -> &'static str {
        match self {
            Self::Sistema => "pastas do sistema",
            Self::DadosDePrograma => "pastas de dados de programas",
            Self::CacheDePrograma => "pastas de cache de programas",
            Self::Nuvem => "pastas na nuvem",
            Self::OutroVolume => "atalhos para outro disco",
            Self::SemAcesso => "pastas sem acesso",
        }
    }
}

/// Decide o que entra na leitura.
#[derive(Clone, Debug)]
pub struct Filtro {
    /// Pasta do usuário, para reconhecer `AppData` e afins.
    pub perfil: Option<std::path::PathBuf>,
    /// Quando `true`, pastas de nuvem são lidas como qualquer outra.
    pub incluir_nuvem: bool,
    /// Quando `true`, `AppData` é lida (só para diagnóstico; não é o padrão).
    pub incluir_dados_de_programa: bool,
}

impl Default for Filtro {
    fn default() -> Self {
        Self {
            perfil: gl_platform::protected::pasta_do_usuario(),
            incluir_nuvem: false,
            incluir_dados_de_programa: false,
        }
    }
}

impl Filtro {
    /// Filtro que inclui tudo — usado nos testes, para não depender da máquina.
    pub fn sem_filtro() -> Self {
        Self {
            perfil: None,
            incluir_nuvem: true,
            incluir_dados_de_programa: true,
        }
    }

    /// Verifica uma pasta antes de entrar nela.
    pub fn avaliar(&self, caminho: &Path) -> Option<MotivoDePular> {
        let protecao = gl_platform::protected::verificar(caminho, self.perfil.as_deref());

        match protecao {
            gl_platform::protected::Protecao::Livre => None,
            gl_platform::protected::Protecao::Sistema(_) => Some(MotivoDePular::Sistema),
            gl_platform::protected::Protecao::Perfil(_) => {
                if self.incluir_dados_de_programa {
                    None
                } else {
                    Some(MotivoDePular::DadosDePrograma)
                }
            }
            gl_platform::protected::Protecao::Ferramenta(_) => {
                if self.incluir_dados_de_programa {
                    None
                } else {
                    Some(MotivoDePular::CacheDePrograma)
                }
            }
            gl_platform::protected::Protecao::Nuvem(_) => {
                if self.incluir_nuvem {
                    None
                } else {
                    Some(MotivoDePular::Nuvem)
                }
            }
        }
    }

    /// `true` quando a pasta deve ser lida.
    pub fn permite(&self, caminho: &Path) -> bool {
        self.avaliar(caminho).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Perfil fixo, para o teste não depender da máquina que roda.
    fn filtro_com_perfil() -> Filtro {
        Filtro {
            perfil: Some(PathBuf::from(r"C:\Users\Ana")),
            incluir_nuvem: false,
            incluir_dados_de_programa: false,
        }
    }

    #[test]
    fn pasta_do_sistema_nao_entra() {
        let f = filtro_com_perfil();
        assert_eq!(
            f.avaliar(Path::new(r"C:\Windows\System32")),
            Some(MotivoDePular::Sistema)
        );
    }

    #[test]
    fn documentos_do_usuario_entram() {
        let f = filtro_com_perfil();
        assert!(f.permite(Path::new(r"C:\Users\Ana\Documentos")));
    }

    #[test]
    fn appdata_fica_de_fora_por_padrao_e_entra_se_pedido() {
        let mut f = filtro_com_perfil();
        let appdata = Path::new(r"C:\Users\Ana\AppData\Local");

        assert_eq!(f.avaliar(appdata), Some(MotivoDePular::DadosDePrograma));

        f.incluir_dados_de_programa = true;
        assert!(f.permite(appdata));
    }

    #[test]
    fn nuvem_so_entra_quando_a_pessoa_quer() {
        let mut f = filtro_com_perfil();
        let onedrive = Path::new(r"C:\Users\Ana\OneDrive\Fotos");

        assert_eq!(f.avaliar(onedrive), Some(MotivoDePular::Nuvem));

        f.incluir_nuvem = true;
        assert!(f.permite(onedrive));
    }

    #[test]
    fn motivo_tem_texto_para_o_resumo() {
        assert_eq!(MotivoDePular::Sistema.descricao(), "pastas do sistema");
    }
}
