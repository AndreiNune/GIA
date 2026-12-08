//! Shell de navegação da GUI do Guilume em egui.
//!
//! Esta é a Etapa 5 do documento (GUI: árvore, mapa de blocos, filtros,
//! tarefas com progresso, cartão de consentimento). Por enquanto o esqueleto
//! entrega o que importa para validar a linguagem visual em Rust puro:
//! rail de ícones, sidebar com seções, topbar com selo de admin, barra de
//! status e alternância entre as duas versões.
//!
//! O protótipo web em `apps/prototype` é a referência de comportamento; este
//! binário deve chegar lá componente a componente.

use gl_theme::{Theme, ThemeMode, Trust};

mod pages;

use pages::{Page, Pages};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([1000.0, 640.0])
            .with_title("Guilume"),
        ..Default::default()
    };
    eframe::run_native(
        "Guilume",
        options,
        Box::new(|_cc| Ok(Box::new(GuilumeApp::default()))),
    )
}

pub struct GuilumeApp {
    theme: Theme,
    page: Page,
    /// Texto do campo de busca (no app final, filtra a lista de arquivos).
    busca: String,
}

impl Default for GuilumeApp {
    fn default() -> Self {
        Self {
            // A versão escura (preto + dourado) é o padrão, como no protótipo.
            theme: Theme::new(ThemeMode::Escuro),
            page: Page::Painel,
            busca: String::new(),
        }
    }
}

impl eframe::App for GuilumeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.theme.apply(ctx);

        // Atalho: Ctrl+K alterna as versões (no app final é busca).
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            self.theme.toggle();
        }

        // A cor de fundo é copiada antes do closure: por dentro dele o `self`
        // já é emprestado mutavelmente, e ler `&self.theme` ao mesmo tempo
        // seria empréstimo duplo.
        let fundo = self.theme.tokens().bg_deep;
        let tema_para_colunas = self.theme.clone();

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(fundo))
            .show(ctx, |ui| {
                let (rail_rect, sidebar_rect, main_rect) =
                    gl_theme::widgets::shell_columns(ui, &tema_para_colunas);

                self.rail(ui, rail_rect);
                self.sidebar(ui, sidebar_rect);
                self.main_area(ui, main_rect);
            });

        // `self` deixa de estar emprestado aqui; nada segura referência ao tema.
        Pages::new(&self.theme).render(self.page, ctx);
    }
}

impl GuilumeApp {
    fn rail(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let t = self.theme.tokens().clone();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Center)));
        child.add_space(12.0);

        // Marca: disco com núcleo e órbitas.
        let (mark_rect, _) = child.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
        child.painter().circle_filled(mark_rect.center(), 20.0, t.primary);
        child.painter().circle_stroke(
            mark_rect.center(),
            11.0,
            egui::Stroke::new(2.0_f32, t.on_primary),
        );
        child
            .painter()
            .circle_filled(mark_rect.center(), 4.0, t.on_primary);
        child.add_space(16.0);

        for (page, icon) in [
            (Page::Painel, "◉"),
            (Page::Explorador, "▤"),
            (Page::Categorias, "❏"),
            (Page::Descartaveis, "🗑"),
            (Page::Planos, "☑"),
            (Page::Permissoes, "🛡"),
        ] {
            let selected = self.page == page;
            let (r, resp) =
                child.allocate_exact_size(egui::vec2(44.0, 40.0), egui::Sense::click());
            let bg = if selected {
                t.primary_soft
            } else if resp.hovered() {
                t.hover_bg
            } else {
                egui::Color32::TRANSPARENT
            };
            child
                .painter()
                .rect_filled(r, egui::Rounding::same(10.0), bg);
            if selected {
                let bar = egui::Rect::from_min_size(
                    egui::pos2(r.left() - 6.0, r.center().y - 9.0),
                    egui::vec2(3.0, 18.0),
                );
                child
                    .painter()
                    .rect_filled(bar, egui::Rounding::same(2.0), t.primary);
            }
            child.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                icon,
                egui::FontId::proportional(17.0),
                if selected { t.primary } else { t.text_muted },
            );
            if resp.clicked() {
                self.page = page;
            }
            if resp.hovered() {
                child.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            child.add_space(2.0);
        }

        // Pé do rail: tema + configurações.
        let bottom = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - 96.0),
            rect.max,
        );
        let mut foot = ui.new_child(egui::UiBuilder::new().max_rect(bottom).layout(egui::Layout::top_down(egui::Align::Center)));
        let label = if self.theme.mode() == ThemeMode::Escuro {
            "☀"
        } else {
            "☾"
        };
        let (r, resp) = foot.allocate_exact_size(egui::vec2(44.0, 40.0), egui::Sense::click());
        foot.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(17.0),
            t.text_muted,
        );
        if resp.clicked() {
            self.theme.toggle();
        }
        if resp.hovered() {
            foot.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let t = self.theme.tokens().clone();
        // Cópia do tema para os widgets: por dentro dos closures `self` já está
        // emprestado, e `&self.theme` ao mesmo tempo seria empréstimo duplo.
        let tema = self.theme.clone();
        let mut pagina_escolhida = None;
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(12.0, 0.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.add_space(14.0);
        child.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Guilume")
                    .size(gl_theme::tokens::metrics::FS_LG)
                    .strong()
                    .color(t.text),
            );
            ui.label(
                egui::RichText::new("ALPHA")
                    .size(gl_theme::tokens::metrics::FS_2XS)
                    .strong()
                    .color(t.text_faint),
            );
        });
        child.add_space(12.0);
        child.separator();
        child.add_space(6.0);

        for (group, items) in [
            (
                "Organizar",
                vec![
                    (Page::Painel, "◉", "Painel"),
                    (Page::Volumes, "▣", "Volumes"),
                    (Page::Explorador, "▤", "Explorador"),
                    (Page::Categorias, "❏", "Categorias"),
                    (Page::Descartaveis, "🗑", "Descartáveis"),
                ],
            ),
            (
                "Proteger",
                vec![
                    (Page::Planos, "☑", "Planos e histórico"),
                    (Page::Permissoes, "🛡", "Permissões"),
                ],
            ),
            (
                "Sistema",
                vec![
                    (Page::Config, "⚙", "Configurações"),
                    (Page::Design, "◐", "Sistema de design"),
                ],
            ),
        ] {
            gl_theme::widgets::section_label(&mut child, &tema, group);
            for (page, icon, label) in items {
                let selected = self.page == page;
                if gl_theme::widgets::nav_item(&mut child, &tema, icon, label, selected) {
                    pagina_escolhida = Some(page);
                }
            }
            child.add_space(6.0);
        }

        // Rodapé: resumo do volume principal.
        let foot = egui::Rect::from_min_max(
            egui::pos2(child.min_rect().left(), rect.bottom() - 92.0),
            egui::pos2(child.min_rect().right(), rect.bottom() - 12.0),
        );
        // A troca de página só acontece depois dos closures: mexer em `self`
        // dentro deles seria outro empréstimo duplo.
        if let Some(p) = pagina_escolhida {
            self.page = p;
        }

        let mut f = ui.new_child(egui::UiBuilder::new().max_rect(foot).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::Frame::none()
            .fill(t.surface_2)
            .stroke(egui::Stroke::new(1.0_f32, t.border))
            .rounding(egui::Rounding::same(10.0))
            .inner_margin(egui::Margin::same(10.0))
            .show(&mut f, |ui| {
                ui.label(
                    egui::RichText::new("C: · SSD NVMe")
                        .size(gl_theme::tokens::metrics::FS_XS)
                        .color(t.text_soft),
                );
                ui.add_space(4.0);
                gl_theme::widgets::bar(ui, &tema, 0.77, None, false);
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new("393,8 GB usados · 118,3 GB livres")
                        .size(gl_theme::tokens::metrics::FS_2XS)
                        .color(t.text_muted),
                );
            });
    }

    fn main_area(&mut self, ui: &mut egui::Ui, rect: egui::Rect) {
        let t = self.theme.tokens().clone();
        let tema = self.theme.clone();
        let topbar = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 56.0));
        let status = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - 30.0),
            rect.max,
        );
        let body = egui::Rect::from_min_max(
            egui::pos2(rect.left(), topbar.bottom()),
            egui::pos2(rect.right(), status.top()),
        );

        ui.painter().rect_filled(topbar, egui::Rounding::ZERO, t.surface);
        ui.painter().rect_filled(status, egui::Rounding::ZERO, t.surface);
        ui.painter().hline(
            topbar.x_range(),
            topbar.bottom(),
            egui::Stroke::new(1.0_f32, t.border),
        );
        ui.painter().hline(
            status.x_range(),
            status.top(),
            egui::Stroke::new(1.0_f32, t.border),
        );

        // ---------------------------------------------------------- topbar
        let mut tb = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(topbar.shrink2(egui::vec2(20.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        tb.label(
            egui::RichText::new("Guilume  ›  ")
                .size(gl_theme::tokens::metrics::FS_SM)
                .color(t.text_muted),
        );
        tb.label(
            egui::RichText::new(self.page.title())
                .size(gl_theme::tokens::metrics::FS_SM)
                .strong()
                .color(t.text),
        );
        tb.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            gl_theme::widgets::trust_pill(ui, &tema, Trust::Admin);
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.busca)
                    .hint_text("Buscar arquivos, pastas…")
                    .desired_width(260.0),
            );
        });

        // ------------------------------------------------------------ body
        let mut main = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(body.shrink2(egui::vec2(20.0, 20.0)))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        gl_theme::widgets::section_label(&mut main, &tema, "Painel");
        main.label(
            egui::RichText::new(self.page.heading())
                .size(gl_theme::tokens::metrics::FS_2XL)
                .strong()
                .color(t.text),
        );
        main.add_space(6.0);
        main.label(
            egui::RichText::new(self.page.sub())
                .size(gl_theme::tokens::metrics::FS_SM)
                .color(t.text_muted),
        );
        main.add_space(18.0);

        gl_theme::widgets::alert(
            &mut main,
            &tema,
            gl_theme::widgets::Tone::Info,
            "Protótipo de interface",
            "As telas completas estão no protótipo web (apps/prototype). Este binário valida o tema em Rust puro.",
        );
        main.add_space(16.0);

        gl_theme::widgets::card(
            &mut main,
            &tema,
            self.page.title(),
            Some("mesma grade, mesmos tokens do protótipo"),
            |ui| {
                ui.label(
                    egui::RichText::new("Etapa 5 do documento: árvore, mapa de blocos, filtros, tarefas com progresso e cartão de consentimento.")
                        .size(gl_theme::tokens::metrics::FS_SM)
                        .color(t.text_soft),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let _ = ui.button("Nova varredura");
                    let _ = ui.button("Ver prévia");
                    gl_theme::widgets::trust_pill(ui, &tema, Trust::Verificado);
                    gl_theme::widgets::trust_pill(ui, &tema, Trust::Estimado);
                });
            },
        );

        // -------------------------------------------------------- statusbar
        let mut sb = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(status.shrink2(egui::vec2(20.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        for item in [
            "● Varredura incremental C: · 68%",
            "Banco: guilume.db · 41,2 MB",
            "Daemon: conectado · pipe nomeado",
            "Helper: ativo, só leitura",
        ] {
            sb.label(
                egui::RichText::new(item)
                    .size(gl_theme::tokens::metrics::FS_2XS)
                    .color(t.text_muted),
            );
            sb.add_space(14.0);
        }
    }
}
