use crate::core::download;
use crate::core::format::{Available, CodecOpt};
use crate::core::update;
use eframe::egui;
use std::path;
use std::sync::mpsc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OutputKind {
    Mp4,
    Mkv,
    Mov,
    Mp3,
    Opus,
    Flac,
}

impl OutputKind {
    const VIDEO: [Self; 3] = [Self::Mp4, Self::Mkv, Self::Mov];
    const AUDIO: [Self; 3] = [Self::Mp3, Self::Opus, Self::Flac];
    fn audio_only(self) -> bool {
        Self::AUDIO.contains(&self)
    }
    fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::Mov => "MOV",
            Self::Mp3 => "MP3",
            Self::Opus => "Opus",
            Self::Flac => "FLAC",
        }
    }
}

pub struct Ui {
    url: String,
    out_dir: Option<path::PathBuf>,
    search_clicked: bool,
    output_kind: OutputKind,
    logs: String,
    rx: Option<mpsc::Receiver<Result<Available, String>>>,
    available: Option<Available>,
    video_scelto: Option<CodecOpt>,
    audio_scelto: Option<CodecOpt>,
    job: Option<mpsc::Receiver<String>>,
    download_attivo: bool,
    download_progress: Option<f32>,
    rx_update: Option<mpsc::Receiver<bool>>,
    aggiornamento: bool,
    controllo_avviato: bool,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            url: String::new(),
            out_dir: None,
            search_clicked: false,
            output_kind: OutputKind::Mp4,
            logs: String::new(),
            rx: None,
            available: None,
            video_scelto: None,
            audio_scelto: None,
            job: None,
            download_attivo: false,
            download_progress: None,
            rx_update: None,
            aggiornamento: false,
            controllo_avviato: false,
        }
    }
}

impl eframe::App for Ui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.controllo_avviato {
            let ctx = ui.ctx().clone();
            self.rx_update = Some(update::check_update(move || ctx.request_repaint()));
            self.controllo_avviato = true;
        }

        let risultato_aggiornamento = self.rx_update.as_ref().map(|rx| rx.try_recv());
        match risultato_aggiornamento {
            Some(Ok(disponibile)) => {
                self.rx_update = None;
                self.aggiornamento = disponibile;
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => self.rx_update = None,
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
        }

        let mut job_terminato = false;
        if let Some(job) = &self.job {
            loop {
                match job.try_recv() {
                    Ok(riga) => {
                        if let Some(progress) = progresso_download(&riga) {
                            self.download_progress = Some(progress);
                        } else {
                            self.logs.push_str(&riga);
                            self.logs.push('\n');
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        job_terminato = true;
                        break;
                    }
                }
            }
        }
        if job_terminato {
            self.job = None;
            self.download_attivo = false;
            self.download_progress = None;
        }

        // ───────────── BARRA SUPERIORE ─────────────
        egui::Panel::top("menu").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Folder").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_title("Seleziona la cartella di destinazione")
                        .pick_folder()
                    {
                        self.out_dir = Some(path);
                    }
                }
                let dir_txt = self
                    .out_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "nessuna cartella selezionata".into());
                ui.label(egui::RichText::new(dir_txt).weak());

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.aggiornamento && ui.button("Aggiorna").clicked() {
                        let ctx = ui.ctx().clone();
                        self.job = Some(update::aggiorna(move || ctx.request_repaint()));
                        self.aggiornamento = false;
                    }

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
        // ───────────── BARRA INFERIORE ─────────────
        egui::Panel::bottom("log")
            .resizable(true)
            .default_size(90.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for riga in self.logs.lines() {
                            ui.monospace(riga);
                        }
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
                    let url_box = ui.add(
                        egui::TextEdit::singleline(&mut self.url)
                            .hint_text("URL")
                            .background_color(egui::Color32::from_gray(35)),
                    );
                    let clicked = ui.button("cerca").clicked();
                    if clicked {
                        self.search_clicked = true;
                        self.available = None;
                        self.video_scelto = None;
                        self.audio_scelto = None;
                        let ctx = ui.ctx().clone();
                        self.rx = Some(download::fetch(self.url.clone(), move || {
                            ctx.request_repaint()
                        }));
                    }

                    // unica barra, larga quanto il campo URL
                    if self.download_attivo {
                        let progress_bar = match self.download_progress {
                            Some(progress) => egui::ProgressBar::new(progress).show_percentage(),
                            None => egui::ProgressBar::new(0.0)
                                .animate(true)
                                .text("Download in corso"),
                        };
                        ui.add(progress_bar.desired_width(url_box.rect.width()));
                    }

                    clicked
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

                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.add_space(offset);
                    if ui
                        .add_sized([btn_w, btn_h], egui::Button::new("scarica"))
                        .clicked()
                    {
                        let ctx = ui.ctx().clone();
                        self.download_attivo = true;
                        self.download_progress = None;
                        self.job = Some(download::scarica(
                            &self.url,
                            self.output_kind.label(),
                            self.output_kind.audio_only(),
                            self.video_scelto.as_ref(),
                            self.audio_scelto.as_ref(),
                            self.out_dir.as_deref(),
                            move || ctx.request_repaint(),
                        ));
                    }
                    if ui
                        .add_sized([btn_w, btn_h], egui::Button::new("scarica migliore"))
                        .clicked()
                    {
                        let ctx = ui.ctx().clone();
                        self.download_attivo = true;
                        self.download_progress = None;
                        self.job = Some(download::scarica_migliore(
                            &self.url,
                            self.output_kind.label(),
                            self.output_kind.audio_only(),
                            self.out_dir.as_deref(),
                            move || ctx.request_repaint(),
                        ));
                    }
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
        if let Some(res) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.rx = None;
            match res {
                Ok(a) => self.available = Some(a),
                Err(e) => {
                    self.logs.push_str(&e);
                    self.logs.push('\n');
                }
            }
        }

        if self.search_clicked {
            if self.rx.is_some() {
                ui.spinner();
            } else if let Some(av) = &self.available {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let w = (ui.available_width() - 24.0) / 2.0;
                        ui.horizontal_top(|ui| {
                            Self::colonna(ui, w, "Video", &av.video, &mut self.video_scelto);
                            ui.separator();
                            Self::colonna(ui, w, "Audio", &av.audio, &mut self.audio_scelto);
                        });
                    });
            }
        }
    }
}

fn progresso_download(riga: &str) -> Option<f32> {
    let percentuale = riga
        .trim()
        .strip_prefix("[download]")?
        .split_once('%')?
        .0
        .trim()
        .parse::<f32>()
        .ok()?;
    Some((percentuale / 100.0).clamp(0.0, 1.0))
}

impl Ui {
    fn colonna(
        ui: &mut egui::Ui,
        w: f32,
        titolo: &str,
        opzioni: &[CodecOpt],
        scelto: &mut Option<CodecOpt>,
    ) {
        ui.vertical(|ui| {
            ui.set_width(w);
            ui.label(titolo);
            for o in opzioni {
                let testo = format!("{} ({})", o.label, o.detail);
                ui.radio_value(scelto, Some(o.clone()), testo);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::progresso_download;

    #[test]
    fn parses_yt_dlp_download_progress() {
        assert_eq!(
            progresso_download("[download] 42.5% of 10.00MiB at 2.00MiB/s"),
            Some(0.425)
        );
        assert_eq!(progresso_download("[download] Destination: file.mp4"), None);
    }
}
