use eframe::egui;

use crate::{catalog, launcher};

pub struct App {
    query: String,
    status: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.style_mut(|style| {
            use egui::{FontId, TextStyle};
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(26.0));
            style.text_styles.insert(TextStyle::Body, FontId::proportional(18.0));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(19.0));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(14.0));
            style.spacing.item_spacing = egui::vec2(8.0, 10.0);
            style.spacing.button_padding = egui::vec2(12.0, 10.0);
        });
        Self { query: String::new(), status: String::new() }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(28.0); // отступ под строку состояния
            ui.heading("Настройки+");
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Поиск: клавиатура, SIM, батарея…")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let text = if self.status.is_empty() {
                format!("Экранов в каталоге: {}", catalog::total())
            } else {
                self.status.clone()
            };
            ui.add_space(4.0);
            ui.label(text);
            ui.add_space(18.0); // отступ под жестовую панель
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let mut shown = 0usize;
                for cat in catalog::CATEGORIES {
                    let visible: Vec<&catalog::Entry> =
                        cat.entries.iter().filter(|e| catalog::matches(e, &self.query)).collect();
                    if visible.is_empty() {
                        continue;
                    }
                    shown += visible.len();
                    egui::CollapsingHeader::new(cat.title).default_open(true).show(ui, |ui| {
                        for entry in visible {
                            let width = ui.available_width();
                            let resp = ui.add_sized([width, 46.0], egui::Button::new(entry.title));
                            ui.label(egui::RichText::new(entry.hint).small().weak());
                            if resp.clicked() {
                                self.status = match launcher::open(entry.target) {
                                    Ok(()) => format!("Открыто: {}", entry.title),
                                    Err(e) => format!("{}: {}", entry.title, e),
                                };
                            }
                        }
                    });
                }
                if shown == 0 {
                    ui.label("Ничего не найдено");
                }
            });
        });
    }
}
