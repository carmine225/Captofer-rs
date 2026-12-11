use serde::Deserialize;
use std::{process::Command, sync::mpsc};

#[derive(Deserialize)]
struct Format {
    vcodec: Option<String>,
    acodec: Option<String>,
    height: Option<u32>,
    abr: Option<f64>,
}
#[derive(Deserialize)]
struct Info {
    formats: Vec<Format>,
}

/// Una riga della colonna: prefisso (per -f), etichetta, dettaglio.
#[derive(Clone, PartialEq)]
struct CodecOpt {
    prefix: &'static str,
    label: &'static str,
    detail: String,
}

fn video_family(c: &str) -> Option<(&'static str, &'static str)> {
    match c {
        c if c.starts_with("avc1") => Some(("avc1", "avc1 / H.264")),
        c if c.starts_with("hev1") || c.starts_with("hvc1") => Some(("hev1", "hevc / H.265")),
        c if c.starts_with("vp09") || c == "vp9" => Some(("vp09", "vp9")),
        c if c.starts_with("av01") => Some(("av01", "av01 / AV1")),
        _ => None, // "none" e codec sconosciuti
    }
}

fn audio_family(c: &str) -> Option<(&'static str, &'static str)> {
    match c {
        c if c.starts_with("mp4a") => Some(("mp4a", "aac (m4a)")),
        "opus" => Some(("opus", "opus")),
        "mp3" => Some(("mp3", "mp3")),
        "vorbis" => Some(("vorbis", "vorbis")),
        _ => None,
    }
}

struct Available {
    video: Vec<CodecOpt>,
    audio: Vec<CodecOpt>,
}

fn parse(json: &[u8]) -> Result<Available, String> {
    let info: Info = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let mut video: Vec<(CodecOpt, u32)> = vec![];
    let mut audio: Vec<(CodecOpt, u32)> = vec![];

    for f in &info.formats {
        if let Some(v) = f.vcodec.as_deref().and_then(video_family) {
            let h = f.height.unwrap_or(0);
            match video.iter_mut().find(|(o, _)| o.prefix == v.0) {
                Some((o, best)) => {
                    if h > *best {
                        *best = h;
                        o.detail = format!("fino a {h}p");
                    }
                }
                None => video.push((
                    CodecOpt {
                        prefix: v.0,
                        label: v.1,
                        detail: format!("fino a {h}p"),
                    },
                    h,
                )),
            }
        }
        if let Some(a) = f.acodec.as_deref().and_then(audio_family) {
            let kbps = f.abr.unwrap_or(0.0) as u32;
            match audio.iter_mut().find(|(o, _)| o.prefix == a.0) {
                Some((o, best)) => {
                    if kbps > *best {
                        *best = kbps;
                        o.detail = format!("fino a {kbps} kbps");
                    }
                }
                None => audio.push((
                    CodecOpt {
                        prefix: a.0,
                        label: a.1,
                        detail: format!("fino a {kbps} kbps"),
                    },
                    kbps,
                )),
            }
        }
    }
    Ok(Available {
        video: video.into_iter().map(|(o, _)| o).collect(),
        audio: audio.into_iter().map(|(o, _)| o).collect(),
    })
}

fn fetch(url: String, ctx: egui::Context, tx: mpsc::Sender<Result<Available, String>>) {
    std::thread::spawn(move || {
        let out = Command::new("yt-dlp")
            .args(["-J", "--no-playlist", &url])
            .output();
        let res = match out {
            Ok(o) if o.status.success() => parse(&o.stdout),
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).into_owned()),
            Err(e) => Err(format!("yt-dlp non avviabile: {e}")),
        };
        let _ = tx.send(res);
        ctx.request_repaint();
    });
}