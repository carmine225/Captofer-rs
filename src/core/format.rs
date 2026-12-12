use serde::Deserialize;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::{collections::BTreeMap, process::Command, sync::mpsc};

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

#[derive(Clone, PartialEq)]
pub struct CodecOpt {
    pub label: String, // nome del codec come lo dà yt-dlp
    pub detail: String,
}

pub struct Available {
    pub video: Vec<CodecOpt>,
    pub audio: Vec<CodecOpt>,
}

/// "avc1.64001F" -> "avc1"; scarta i valori mancanti e "none"
fn nome_base(codec: Option<&str>) -> Option<String> {
    let c = codec.filter(|c| *c != "none")?;
    c.split('.').next().map(str::to_string)
}

fn opzioni(mappa: BTreeMap<String, u32>, unita: &str) -> Vec<CodecOpt> {
    mappa
        .into_iter()
        .map(|(label, max)| CodecOpt {
            label,
            detail: if max == 0 {
                "qualità n.d.".to_string()
            } else {
                format!("fino a {max}{unita}")
            },
        })
        .collect()
}

fn parse(json: &[u8]) -> Result<Available, String> {
    let info: Info = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let mut video = BTreeMap::new();
    let mut audio = BTreeMap::new();

    for f in &info.formats {
        if let Some(nome) = nome_base(f.vcodec.as_deref()) {
            let max = video.entry(nome).or_insert(0);
            *max = (*max).max(f.height.unwrap_or(0));
        }
        if let Some(nome) = nome_base(f.acodec.as_deref()) {
            let max = audio.entry(nome).or_insert(0);
            *max = (*max).max(f.abr.unwrap_or(0.0) as u32);
        }
    }

    Ok(Available {
        video: opzioni(video, "p"),
        audio: opzioni(audio, " kbps"),
    })
}

pub fn selettore(v: &CodecOpt, a: &CodecOpt) -> String {
    let (v, a) = (&v.label, &a.label);
    format!("bv*[vcodec^={v}]+ba[acodec^={a}]/b[vcodec^={v}][acodec^={a}]")
}

pub fn fetch(
    url: String,
    on_done: impl FnOnce() + Send + 'static,
) -> mpsc::Receiver<Result<Available, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut cmd = Command::new("yt-dlp");
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW

        let out = cmd.args(["-J", "--no-playlist", "--", &url]).output();
        let res = match out {
            Ok(o) if o.status.success() => parse(&o.stdout),
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).into_owned()),
            Err(e) => Err(format!("yt-dlp non avviabile: {e}")),
        };
        let _ = tx.send(res);
        on_done();
    });
    rx
}
