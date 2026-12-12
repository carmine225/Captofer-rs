use crate::core::{
    format::{self, CodecOpt},
    update,
};
use std::{ffi::OsString, path::Path, sync::mpsc, thread};

pub fn cerca(
    url: String,
    on_done: impl FnOnce() + Send + 'static,
) -> mpsc::Receiver<Result<format::Available, String>> {
    format::fetch(url, on_done)
}

pub fn fetch(
    url: String,
    on_done: impl FnOnce() + Send + 'static,
) -> mpsc::Receiver<Result<format::Available, String>> {
    cerca(url, on_done)
}

/// Lancia yt-dlp; il canale si chiude quando il processo è finito.
pub fn run(
    args: Vec<OsString>,
    notify: impl Fn() + Clone + Send + 'static,
) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        update::esegui("yt-dlp", &args, &tx, &notify);
        drop(tx);
        notify();
    });
    rx
}

fn args_download(
    url: &str,
    formato: &str,
    extra: &[&str],
    out_dir: Option<&Path>,
) -> Vec<OsString> {
    let mut args = ["--newline", "--no-playlist", "-f", formato]
        .map(OsString::from)
        .to_vec();
    args.extend(extra.iter().map(|arg| OsString::from(*arg)));
    if let Some(out_dir) = out_dir {
        args.push(OsString::from("-P"));
        args.push(out_dir.as_os_str().to_os_string());
    }
    args.extend(["--", url].map(OsString::from));
    args
}
fn formato_selezionato(
    solo_audio: bool,
    video: Option<&CodecOpt>,
    audio: Option<&CodecOpt>,
) -> String {
    if solo_audio {
        return audio
            .map(|codec| format!("ba[acodec^={}]/ba", codec.label))
            .unwrap_or_else(|| "ba".to_string());
    }

    match (video, audio) {
        (Some(video), Some(audio)) => format::selettore(video, audio),
        (Some(video), None) => format!(
            "bv*[vcodec^={}]+ba/b[vcodec^={}]/b",
            video.label, video.label
        ),
        (None, Some(audio)) => {
            format!("bv*+ba[acodec^={}]/b[acodec^={}]", audio.label, audio.label)
        }
        (None, None) => "bv*+ba/b".to_string(),
    }
}

pub fn scarica(
    url: &str,
    tipo_file: &str,
    solo_audio: bool,
    video: Option<&CodecOpt>,
    audio: Option<&CodecOpt>,
    out_dir: Option<&Path>,
    notify: impl Fn() + Clone + Send + 'static,
) -> mpsc::Receiver<String> {
    let formato = formato_selezionato(solo_audio, video, audio);
    let tipo_file = tipo_file.to_ascii_lowercase();
    let extra = if solo_audio {
        vec!["-x", "--audio-format", tipo_file.as_str()]
    } else {
        vec![
            "--merge-output-format",
            tipo_file.as_str(),
            "--remux-video",
            tipo_file.as_str(),
        ]
    };
    run(args_download(url, &formato, &extra, out_dir), notify)
}
fn args_formato(tipo_file: &str, solo_audio: bool) -> Vec<&str> {
    if solo_audio {
        vec!["-x", "--audio-format", tipo_file]
    } else {
        vec![
            "--merge-output-format",
            tipo_file,
            "--remux-video",
            tipo_file,
        ]
    }
}

pub fn scarica_migliore(
    url: &str,
    tipo_file: &str,
    solo_audio: bool,
    out_dir: Option<&Path>,
    notify: impl Fn() + Clone + Send + 'static,
) -> mpsc::Receiver<String> {
    let tipo_file = tipo_file.to_ascii_lowercase();
    let formato = if solo_audio { "ba/b" } else { "bv*+ba/b" };
    let extra = args_formato(&tipo_file, solo_audio);
    run(args_download(url, formato, &extra, out_dir), notify)
}

#[cfg(test)]
mod tests {
    use super::args_download;
    use std::{ffi::OsStr, path::Path};

    #[test]
    fn passes_output_directory_as_native_path_before_url() {
        let output_dir = Path::new("folder with spaces");
        let url = "https://example.test/video";
        let args = args_download(url, "best", &[], Some(output_dir));

        let path_flag = args
            .iter()
            .position(|arg| arg.as_os_str() == OsStr::new("-P"))
            .unwrap();
        let url_separator = args
            .iter()
            .position(|arg| arg.as_os_str() == OsStr::new("--"))
            .unwrap();

        assert_eq!(args[path_flag + 1].as_os_str(), output_dir.as_os_str());
        assert!(path_flag < url_separator);
        assert_eq!(args[url_separator + 1].as_os_str(), OsStr::new(url));
    }
}
