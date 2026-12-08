//! Páginas do shell. Cada variante corresponde a uma rota do protótipo web.
//!
//! O conteúdo real de cada página é implementação da Etapa 5. Aqui ficam os
//! metadados (título, cabeçalho, subtítulo) para o shell já ficar coerente.

use gl_theme::{Theme, Tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Painel,
    Volumes,
    Explorador,
    Categorias,
    Descartaveis,
    Planos,
    Permissoes,
    Config,
    Design,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Painel => "Painel",
            Self::Volumes => "Volumes",
            Self::Explorador => "Explorador",
            Self::Categorias => "Categorias",
            Self::Descartaveis => "Descartáveis",
            Self::Planos => "Planos e histórico",
            Self::Permissoes => "Permissões",
            Self::Config => "Configurações",
            Self::Design => "Sistema de design",
        }
    }

    pub fn heading(self) -> &'static str {
        match self {
            Self::Painel => "O que está ocupando seu disco",
            Self::Volumes => "Discos, pendrives e nuvem",
            Self::Explorador => "Arquivos, com prévia antes de decidir",
            Self::Categorias => "Agrupamento por conteúdo real",
            Self::Descartaveis => "O que provavelmente pode sair",
            Self::Planos => "Ver antes, decidir depois",
            Self::Permissoes => "Admin só quando necessário",
            Self::Config => "Preferências do Guilume",
            Self::Design => "Tokens das duas versões",
        }
    }

    pub fn sub(self) -> &'static str {
        match self {
            Self::Painel => {
                "Inventário de C:, B: e do pendrive. Nada aqui altera arquivos: esta tela só mostra o que a varredura encontrou."
            }
            Self::Volumes => {
                "Cada volume tem um GUID estável. HD e disco externo usam 1 thread para não travar o computador."
            }
            Self::Explorador => {
                "Clique em uma linha para ver a prévia — a decisão de mover ou apagar continua exigindo plano e confirmação."
            }
            Self::Categorias => {
                "Extensão, conteúdo, caminho, app dono e pasta predominante. Suas regras vencem as automáticas."
            }
            Self::Descartaveis => {
                "Toda sugestão traz o motivo. O Guilume nunca marca nada sozinho."
            }
            Self::Planos => {
                "Criar plano, ver prévia, confirmar com token, executar, registrar. Não há atalho."
            }
            Self::Permissoes => {
                "O app nunca se eleva sozinho. Admin só num helper separado, com lista fechada e somente leitura."
            }
            Self::Config => "Interface em português do Brasil. As regras de proteção não são configuráveis.",
            Self::Design => {
                "Claro = branco + azul-céu. Escuro = preto + dourado. Os mesmos nomes de token nas duas versões."
            }
        }
    }
}

/// Renderiza o corpo da página selecionada.
///
/// Hoje só o cabeçalho e o cartão de exemplo do shell; as páginas reais entram
/// na Etapa 5, uma por vez, cada uma comparada ao protótipo web.
/// Os tokens são **copiados** (`Clone`), não emprestados do `Theme`: assim o
/// shell pode ser desenhado com `&mut self` enquanto as páginas usam as cores.
pub struct Pages {
    tokens: Tokens,
}

impl Pages {
    pub fn new(theme: &Theme) -> Self {
        Self {
            tokens: theme.tokens().clone(),
        }
    }

    pub fn render(&self, page: Page, _ctx: &egui::Context) {
        // As páginas reais entram na Etapa 5; por ora nada é desenhado além do
        // que o shell já desenhou.
        let _ = (page, &self.tokens);
    }
}
