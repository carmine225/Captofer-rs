use eframe::egui::{self, response};
use std::path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OutputKind {
    Mp4,
    Mkv,
    mov,
    Mp3,
    Opus,
    flac,
}

impl OutputKind {
    const VIDEO: [Self; 3] = [Self::Mp4, Self::Mkv, Self::mov];
    const AUDIO: [Self; 3] = [Self::Mp3, Self::Opus, Self::flac];
    fn is_audio_only(self) -> bool {
        Self::AUDIO.contains(&self)
    }
    fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::mov => "MOV",
            Self::Mp3 => "MP3",
            Self::Opus => "Opus",
            Self::flac => "FLAC",
        }
    }
}

pub struct Ui {
    url: String,
    out_dir: Option<path::PathBuf>,
    search_clicked: bool,
    output_kind: OutputKind,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            out_dir: None,
            search_clicked: false,
            output_kind: OutputKind::Mp4,
        }
    }
}

impl eframe::App for Ui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // ───────────── BARRA SUPERIORE ─────────────
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Folder").clicked() {
                    // TODO: apri il folder picker (es. rfd::FileDialog::new().pick_folder())
                    // e salva il risultato: self.out_dir = Some(path);
                }
                let dir_txt = self
                    .out_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "nessuna cartella selezionata".into());
                ui.label(egui::RichText::new(dir_txt).weak());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Aggiorna").clicked() {}

                    // Tendina "Info formati"
                    ui.menu_button("Info", |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        ui.label(
                            "• Codec video:
    ◦ avc1 / h.264: il più compatibile, si apre su qualsiasi dispositivo.
        Se non sai cosa scegliere, scegli questo.
    ◦ hevc / h.265: file circa la metà di H.264 a parità di qualità,
        ma non tutti i dispositivi lo supportano.
    ◦ vp9: alternativa gratuita di Google, usata da YouTube in alta risoluzione. Pesa poco,
        ma su alcuni dispositivi non va.
    ◦ av01 / av1: il più efficiente, file piccolissimi, ma richiede un dispositivo recente.",
                        );
                        ui.label(
                            "• Codec audio:
    ◦ mp3: funziona ovunque, ma a parità di peso suona peggio dei formati più nuovi.
    ◦ opus: migliore di mp3 a parità di dimensione. È l'audio che YouTube usa di default.
    ◦ flac: senza perdita di qualità, file grandi. Utile solo per archivio o montaggio.",
                        );
                        ui.label(
                            "• File (estensione in uscita):
    ◦ mp4: il più compatibile, si apre ovunque.
    ◦ mkv: il più flessibile, regge qualsiasi codec, ma alcuni player di sistema non lo riconoscono.
    ◦ mov: contenitore Apple, simile a mp4.
    ◦ mp3 / opus / flac: file solo audio, con codec omonimo.",
                        );
                    });
                });
            });
        });
        // ───────────── RIGA CENTRALE SUPERIORE ─────────────
        let row = ui.available_rect_before_wrap().shrink(8.0);

        // SINISTRA: ancorata al bordo sinistro
        let left = ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::left_to_right(egui::Align::Min)),
            |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            for kind in OutputKind::VIDEO {
                                ui.radio_value(&mut self.output_kind, kind, kind.label());
                            }
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            for kind in OutputKind::AUDIO {
                                ui.radio_value(&mut self.output_kind, kind, kind.label());
                            }
                        });
                    });
                });

                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.url)
                            .hint_text("URL")
                            .background_color(egui::Color32::from_gray(35)),
                    );
                    ui.button("cerca").clicked()
                })
                .inner
            },
        );

        if left.inner && !self.url.is_empty() {
            self.search_clicked = true;
        }

        // DESTRA: stessa riga, stessa altezza di quella sinistra, ancorata al bordo destro
        let right_rect =
            egui::Rect::from_min_max(row.min, egui::pos2(row.max.x, left.response.rect.max.y));

        let right = ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                // altezza della colonna: 2 bottoni + lo spazio tra i due
                let btn_h = ui.spacing().interact_size.y;
                let col_h = btn_h * 2.0 + ui.spacing().item_spacing.y;
                let offset = ((right_rect.height() - col_h) / 2.0).max(0.0);
                let btn_w = 130.0; // abbastanza per "scarica migliore"
                let btn_h = ui.spacing().interact_size.y;

                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.add_space(offset);
                    if ui
                        .add_sized([btn_w, btn_h], egui::Button::new("scarica"))
                        .clicked()
                    {}
                    if ui
                        .add_sized([btn_w, btn_h], egui::Button::new("scarica migliore"))
                        .clicked()
                    {}
                });
            },
        );
        let row_bottom = left.response.rect.max.y.max(right.response.rect.max.y);
        ui.allocate_rect(
            egui::Rect::from_min_max(row.min, egui::pos2(row.max.x, row_bottom)),
            egui::Sense::hover(),
        );
        ui.separator();

        // ───────────── RIGA CENTRALE ─────────────
        if self.search_clicked {
            ui.horizontal(|ui| ui.label("text"));
        }

        // ───────────── INFERIORE ─────────────
    }
}
