//! Per-application audio streams (the entries pavucontrol shows under "Playback" and
//! "Recording"), listed and controlled through PipeWire's PulseAudio layer (`pipewire-pulse`).
//!
//! WirePlumber and PipeWire have no D-Bus interface for streams, so this goes through `pactl`:
//! `pactl subscribe` says when something changed, `pactl list` reads the streams, and
//! `pactl set-*` changes them. Only `std` and `amane` are used, since a shell can't add crates.
//!
//! ```ignore
//! let streams = AudioStreams::read();            // in a view: redraws when streams change
//! for s in &streams.playback {
//!     // s.name, s.media, s.volume, s.muted ...
//! }
//! audio_streams::set_volume(Kind::Playback, id, 60);
//! audio_streams::toggle_mute(Kind::Playback, id);
//! ```

use std::{thread::sleep, time::Duration};

use amane::Service;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An app playing sound (a PulseAudio "sink input").
    Playback,
    /// An app recording sound (a PulseAudio "source output").
    Recording,
}

impl Kind {
    fn noun(self) -> &'static str {
        match self {
            Kind::Playback => "sink-input",
            Kind::Recording => "source-output",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    /// Index to pass to the control functions. Stable while the stream lives.
    pub id: u32,
    pub kind: Kind,
    /// Application name, like "Firefox". Falls back to the binary name, then the stream name.
    pub name: String,
    /// What the app calls this stream, like "Playback" or a video title.
    pub media: String,
    pub binary: String,
    /// Icon name from the app, if it gave one.
    pub icon: Option<String>,
    /// 0 to 100, can go above (up to 150 in most mixers). The loudest channel.
    pub volume: u32,
    pub muted: bool,
    /// The app paused it (PulseAudio calls this "corked").
    pub paused: bool,
    /// Index of the sink (playback) or source (recording) it is connected to.
    pub device: Option<u32>,
}

#[derive(Default)]
pub struct AudioStreams {
    pub playback: Vec<Stream>,
    pub recording: Vec<Stream>,
}

impl Service for AudioStreams {
    fn new() -> Self {
        Self::default()
    }

    fn listen() {
        loop {
            refresh();
            // One line per event: "Event 'change' on sink-input #52"
            for line in amane::lines("pactl subscribe") {
                if line.contains("sink-input") || line.contains("source-output") {
                    refresh();
                }
            }
            // pactl ended, usually because the sound server restarted. Reconnect.
            sleep(Duration::from_secs(2));
        }
    }
}

impl AudioStreams {
    // ---- Controls ---------------------------------------------------------------------------------
    // They return right away. The new value arrives through the subscription a moment later.

    /// Sets a stream's volume, in percent (clamped to 0..=150).
    pub fn set_volume(kind: Kind, id: u32, percent: u32) {
        amane::spawn(&format!(
            "pactl set-{}-volume {} {}%",
            kind.noun(),
            id,
            percent.min(150)
        ));
    }

    pub fn toggle_mute(kind: Kind, id: u32) {
        amane::spawn(&format!("pactl set-{}-mute {} toggle", kind.noun(), id));
    }

    pub fn set_muted(kind: Kind, id: u32, muted: bool) {
        amane::spawn(&format!(
            "pactl set-{}-mute {} {}",
            kind.noun(),
            id,
            if muted { 1 } else { 0 }
        ));
    }

    /// Moves a stream to another sink (playback) or source (recording), by index or name.
    pub fn move_to(kind: Kind, id: u32, device: &str) {
        // `device` goes into a shell command, so only plain names and numbers are allowed.
        if device.is_empty()
            || !device
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | ':'))
        {
            return;
        }
        amane::spawn(&format!("pactl move-{} {} {}", kind.noun(), id, device));
    }
}

fn refresh() {
    let playback = parse(
        &amane::output("LC_ALL=C pactl list sink-inputs"),
        Kind::Playback,
    );
    let recording = parse(
        &amane::output("LC_ALL=C pactl list source-outputs"),
        Kind::Recording,
    );

    // Writing redraws every window that reads the service, so only write real changes.
    let changed = {
        let now = AudioStreams::read();
        now.playback != playback || now.recording != recording
    };
    if changed {
        let mut now = AudioStreams::write();
        now.playback = playback;
        now.recording = recording;
    }
}

// <parse>
/// Reads the output of `pactl list sink-inputs` / `source-outputs` (run with `LC_ALL=C`).
fn parse(text: &str, kind: Kind) -> Vec<Stream> {
    let (header, device_key) = match kind {
        Kind::Playback => ("Sink Input #", "Sink: "),
        Kind::Recording => ("Source Output #", "Source: "),
    };

    let mut out: Vec<Stream> = Vec::new();
    let mut cur: Option<Stream> = None;
    let mut binary = String::new();

    let finish = |s: Option<Stream>, binary: &str, out: &mut Vec<Stream>| {
        if let Some(mut s) = s {
            if s.name.is_empty() {
                s.name = if binary.is_empty() {
                    s.media.clone()
                } else {
                    binary.to_owned()
                };
            }
            // Level meters (like pavucontrol's) record every source. They aren't real apps.
            if s.media != "Peak detect" {
                out.push(s);
            }
        }
    };

    for line in text.lines() {
        if let Some(id) = line.strip_prefix(header) {
            finish(cur.take(), &binary, &mut out);
            binary.clear();
            cur = id.trim().parse().ok().map(|id| Stream {
                id,
                kind,
                name: String::new(),
                media: String::new(),
                binary: String::new(),
                icon: None,
                volume: 0,
                muted: false,
                paused: false,
                device: None,
            });
            continue;
        }
        let Some(s) = cur.as_mut() else { continue };
        let line = line.trim();

        if let Some(v) = line.strip_prefix(device_key) {
            s.device = v.trim().parse().ok();
        } else if let Some(v) = line.strip_prefix("Mute: ") {
            s.muted = v.trim() == "yes";
        } else if let Some(v) = line.strip_prefix("Corked: ") {
            s.paused = v.trim() == "yes";
        } else if let Some(v) = line.strip_prefix("Volume: ") {
            s.volume = max_percent(v);
        } else if let Some(v) = property(line, "application.name") {
            s.name = v;
        } else if let Some(v) = property(line, "application.process.binary") {
            s.binary = v.clone();
            binary = v;
        } else if let Some(v) = property(line, "media.name") {
            s.media = v;
        } else if let Some(v) = property(line, "application.icon_name") {
            s.icon = Some(v);
        }
    }
    finish(cur.take(), &binary, &mut out);
    out
}

/// `application.name = "Firefox"` with key `application.name` gives `Firefox`.
fn property(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?.trim_start().strip_prefix('=')?;
    let rest = rest.trim();
    let rest = rest.strip_prefix('"')?.strip_suffix('"')?;
    Some(rest.replace("\\\"", "\"").replace("\\\\", "\\"))
}

/// `front-left: 65536 / 100% / 0.00 dB,   front-right: 52428 / 80% / -5.81 dB` gives 100.
fn max_percent(volume: &str) -> u32 {
    volume
        .split(',')
        .filter_map(|channel| {
            let percent = channel.split('/').nth(1)?.trim().strip_suffix('%')?;
            percent.trim().parse::<u32>().ok()
        })
        .max()
        .unwrap_or(0)
}
// </parse>
