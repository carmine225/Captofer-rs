# Captofer

*Ex Flumine ad Arcam*

A small desktop GUI for downloading video and audio on **Windows**, written in Rust. Captofer is the Rust rewrite of the [Python prototype](../../tree/v1-python) of the same name. It is a front-end for [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org/) and [Deno](https://deno.com/), and installs and updates those three tools for you: no Docker, no `PATH` to configure.

> **Status: early prototype.** Expect rough edges and missing features. Bug reports are welcome.

<!-- TODO: add a screenshot -->
<!-- ![Captofer screenshot](docs/screenshot.png) -->

## Platform support

Windows only. Other operating systems are not supported.

## Why a Rust rewrite?

The original Captofer was a Python terminal app. It worked, but it needed Python plus either Docker or a manually installed FFmpeg. The Rust version is a successor rather than a 1:1 port: a native Windows app with a GUI that handles its own dependencies.

## Features

- Simple GUI on top of yt-dlp: paste a link, pick options, download.
- Automatic setup: on first launch Captofer downloads yt-dlp, FFmpeg and Deno into its own data folder. Nothing is installed system-wide.
- One-click updates: Captofer compares the installed version of each tool with the latest release. If at least one is missing or outdated, a dialog lists what needs updating and a single **Download** button fetches everything, with progress.
- Checksum verification of downloaded binaries when the upstream project publishes them.
- Keeps working offline with the tools you already have; a failed update check never blocks the app.
<!-- TODO: adjust this list to what is actually implemented -->

## How it works

Captofer does not bundle or redistribute any third-party binaries. The tools are downloaded directly from their official release pages onto your machine, and Captofer runs them as separate processes.

| Tool | Role | License |
|------|------|---------|
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Extracts and downloads media | Unlicense |
| [FFmpeg](https://ffmpeg.org/) | Merging, remuxing and conversion | LGPL / GPL (depends on the build) |
| [Deno](https://github.com/denoland/deno) | JavaScript runtime used by yt-dlp for some extractors | MIT |

The **About** screen lists the exact versions in use, with links to each project's license and source.

## Installation

Download the latest build from the [Releases](../../releases) page and run it. On first launch, accept the prompt to download the required tools.

## Building from source

Requires Windows and a recent stable [Rust toolchain](https://rustup.rs/).

```powershell
git clone https://github.com/carmine225/Captofer-Downloader.git
cd Captofer-Downloader
cargo run --release
```

## Where things are stored

Tools and settings live in `%APPDATA%\captofer`. Deleting this folder removes every tool Captofer downloaded.

## Responsible use

Captofer is a tool; how you use it is up to you. Download only content you own, that is in the public domain or under a license that allows it, or that you otherwise have permission to save. You are responsible for complying with the terms of service of the sites you use and with the copyright laws that apply to you. The authors do not encourage or condone copyright infringement.

## Contributing

Issues and pull requests are welcome. For larger changes, please open an issue first to discuss what you would like to change.

## License

Captofer is released under the [MIT License](LICENSE). The third-party tools it downloads are distributed under their own licenses, listed above.

## Acknowledgments

Thanks to the maintainers and contributors of yt-dlp, FFmpeg and Deno, whose work does all the heavy lifting.
