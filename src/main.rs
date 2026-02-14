#![windows_subsystem = "windows"]
use eframe::egui;
use rand::Rng;
use std::time::{Duration, Instant};

fn main() -> eframe::Result<()> {
    // 1. Carrega o ícone na memória em tempo de compilação (Zero I/O em tempo de execução)
    let icon_data = include_bytes!("../icon.png"); 
    
    // 2. Decodifica o PNG para o formato que o eframe entende
    let icon = eframe::icon_data::from_png_bytes(icon_data)
        .expect("Falha ao carregar o ícone. O arquivo icon.png existe?");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 230.0])
            .with_resizable(false)
            // 3. Aplica o ícone aqui
            .with_icon(icon), 
        ..Default::default()
    };

    eframe::run_native(
        "Gerador EAN-13",
        options,
        Box::new(|_cc| Ok(Box::new(EanApp::default()))),
    )
}

// --- Lógica de Negócio (Pura) - Mantida igual ---

/// Gera um código EAN-13 válido (12 aleatórios + 1 verificador)
fn generate_ean13() -> String {
    let mut rng = rand::thread_rng();
    
    let mut digits: Vec<u8> = (0..12).map(|_| rng.gen_range(0..=9)).collect();
    
    let sum: u32 = digits.iter().enumerate().map(|(i, &d)| {
        let weight = if i % 2 == 0 { 1 } else { 3 };
        (d as u32) * weight
    }).sum();

    let remainder = sum % 10;
    let check_digit = if remainder == 0 { 0 } else { 10 - remainder };
    
    digits.push(check_digit as u8);

    digits.into_iter().map(|d| d.to_string()).collect()
}

// --- Estado da Aplicação - Mantido igual ---

struct EanApp {
    code: String,
    status_msg: Option<String>,
    status_timer: Option<Instant>,
}

impl Default for EanApp {
    fn default() -> Self {
        Self {
            code: generate_ean13(),
            status_msg: None,
            status_timer: None,
        }
    }
}

// --- Interface Gráfica (UI) - Atualizada para Tema Adaptativo ---

impl eframe::App for EanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Gerenciamento do timer de feedback
        if let Some(timer) = self.status_timer {
            if timer.elapsed() > Duration::from_secs(2) {
                self.status_msg = None;
                self.status_timer = None;
                ctx.request_repaint(); 
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // --- Lógica de Cores Adaptativas ---
            // Verifica se o egui está renderizando em modo escuro ou claro
            let is_dark_mode = ui.visuals().dark_mode;

            // Define cores baseadas no tema atual para garantir contraste
            let (barcode_color, title_color, success_color) = if is_dark_mode {
                // Paleta para Modo Escuro (Cores claras e brilhantes)
                (
                    egui::Color32::from_rgb(100, 220, 255), // Azul Ciano Brilhante
                    egui::Color32::GRAY,                    // Cinza médio
                    egui::Color32::GREEN                    // Verde padrão
                )
            } else {
                // Paleta para Modo Claro (Cores escuras e fortes)
                (
                    egui::Color32::from_rgb(0, 70, 160),    // Azul Marinho Forte
                    egui::Color32::DARK_GRAY,               // Cinza escuro
                    egui::Color32::from_rgb(0, 150, 0)      // Verde escuro (para leitura em fundo claro)
                )
            };
            // -----------------------------------

            ui.style_mut().spacing.item_spacing = egui::vec2(0.0, 15.0);

            ui.vertical_centered(|ui| {
                ui.add_space(20.0);

                // Título usando a cor adaptativa
                ui.label(egui::RichText::new("CÓDIGO EAN-13").strong().color(title_color));

                // Exibição do Código usando a cor de destaque adaptativa
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&self.code)
                            .monospace()
                            .size(34.0) // Ligeiro aumento para melhorar leitura
                            .strong()
                            .color(barcode_color) // <-- Cor dinâmica aqui
                    )
                );

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let width = ui.available_width();
                    let button_width = 100.0;
                    ui.add_space((width - (button_width * 2.0 + 10.0)) / 2.0);

                    if ui.add(egui::Button::new("🎲 Gerar Novo").min_size(egui::vec2(button_width, 30.0))).clicked() {
                        self.code = generate_ean13();
                        self.status_msg = None;
                    }

                    if ui.add(egui::Button::new("📋 Copiar").min_size(egui::vec2(button_width, 30.0))).clicked() {
                        ui.output_mut(|o| o.copied_text = self.code.clone());
                        self.status_msg = Some("Copiado para a área de transferência!".to_string());
                        self.status_timer = Some(Instant::now());
                    }
                });

                ui.add_space(20.0);

                // Área de Feedback usando cor adaptativa
                if let Some(msg) = &self.status_msg {
                    ui.label(
                        egui::RichText::new(msg)
                            .color(success_color) // <-- Feedback verde adaptado
                            .size(13.0)
                            .strong()
                    );
                } else {
                    ui.label(egui::RichText::new(" ").size(13.0));
                }
            });
        });
    }
}