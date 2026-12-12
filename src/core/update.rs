use std::{
    ffi::OsStr,
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
};
fn comando(prog: &str) -> Command {
    let mut c = Command::new(prog);
    c.env("NO_COLOR", "1"); // niente codici ANSI nell'output
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

fn inoltra(r: impl Read, tx: mpsc::Sender<String>, notify: impl Fn()) {
    for riga in BufReader::new(r).split(b'\n').map_while(Result::ok) {
        let testo = String::from_utf8_lossy(&riga);
        // le progress bar usano \r: tengo solo l'ultimo stato
        let ultima = testo.trim_end().rsplit('\r').next().unwrap_or("");
        let _ = tx.send(ultima.to_string());
        notify();
    }
}

/// Esegue un programma (bloccante) e inoltra stdout e stderr nel canale.
pub(super) fn esegui(
    prog: &str,
    args: &[impl AsRef<OsStr>],
    tx: &mpsc::Sender<String>,
    notify: &(impl Fn() + Clone + Send + 'static),
) {
    let child = comando(prog)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let esito = match child {
        Ok(mut c) => {
            let (out, err) = (c.stdout.take().unwrap(), c.stderr.take().unwrap());
            let (tx2, n2) = (tx.clone(), notify.clone());
            let t = thread::spawn(move || inoltra(out, tx2, n2));
            inoltra(err, tx.clone(), notify.clone());
            let _ = t.join();
            match c.wait() {
                Ok(s) if s.success() => format!("{prog}: finito"),
                _ => format!("{prog}: terminato con errore"),
            }
        }
        Err(e) => format!("{prog} non avviabile: {e}"),
    };
    let _ = tx.send(esito);
    notify();
}

/// stdout del programma; None se non si riesce ad avviarlo.
fn leggi(prog: &str, args: &[&str]) -> Option<String> {
    let out = comando(prog).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn scarica(url: &str) -> Option<String> {
    ureq::get(url)
        .header("User-Agent", "Captofer")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()
}

// Some(true) = da aggiornare o mancante, None = controllo fallito
fn serve_ytdlp() -> Option<bool> {
    let Some(locale) = leggi("yt-dlp", &["--version"]) else {
        return Some(true);
    };
    let body = scarica("https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest")?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    // formato AAAA.MM.GG: il confronto tra stringhe basta
    Some(json["tag_name"].as_str()? > locale.trim())
}

fn serve_deno() -> Option<bool> {
    let Some(out) = leggi("deno", &["--version"]) else {
        return Some(true);
    };
    let locale = out.split_whitespace().nth(1)?; // "deno X.Y.Z (...)"
    let remota = scarica("https://dl.deno.land/release-latest.txt")?;
    Some(remota.trim().trim_start_matches('v') != locale)
}

fn serve_ffmpeg() -> Option<bool> {
    if leggi("ffmpeg", &["-version"]).is_none() {
        return Some(true);
    }
    let out = leggi(
        "winget",
        &[
            "list",
            "--id",
            "Gyan.FFmpeg",
            "-e",
            "--upgrade-available",
            "--accept-source-agreements",
        ],
    )?;
    Some(out.contains("Gyan.FFmpeg"))
}

/// Si deve aggiornare? Controlla i tre in parallelo (bloccante).
pub fn da_aggiornare() -> bool {
    thread::scope(|s| {
        let controlli = [
            s.spawn(serve_ytdlp),
            s.spawn(serve_deno),
            s.spawn(serve_ffmpeg),
        ];
        controlli
            .into_iter()
            .any(|t| matches!(t.join(), Ok(Some(true))))
    })
}

pub fn check_update(notify: impl FnOnce() + Send + 'static) -> mpsc::Receiver<bool> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(da_aggiornare());
        notify();
    });
    rx
}

type Passo = (fn() -> Option<bool>, &'static str, &'static [&'static str]);

/// Aggiorna in parallelo; il canale si chiude quando hanno finito tutti.
pub fn aggiorna(notify: impl Fn() + Clone + Send + 'static) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    let passi: [Passo; 3] = [
        (serve_ytdlp, "yt-dlp", &["-U"]),
        (serve_deno, "deno", &["upgrade"]),
        (
            serve_ffmpeg,
            "winget",
            &[
                "install",
                "--id",
                "Gyan.FFmpeg",
                "-e",
                "--accept-source-agreements",
                "--accept-package-agreements",
            ],
        ),
    ];
    for (serve, prog, args) in passi {
        let (tx, notify) = (tx.clone(), notify.clone());
        thread::spawn(move || {
            if serve() == Some(true) {
                esegui(prog, args, &tx, &notify);
            }
            drop(tx);
            notify();
        });
    }
    rx // il tx originale viene droppato qui
}
