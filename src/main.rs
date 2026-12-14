#![windows_subsystem = "windows"]
mod media;
mod player;
mod runtime;
mod ui;
use media::{Clip, Info};
use player::Player;
use rfd::FileDialog;
use slint::{
    ComponentHandle, Image, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            event::{ElementState, WindowEvent},
            keyboard::KeyCode,
        },
    },
};
use std::{
    cell::{Cell, RefCell},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use ui::{App, ExportPhase, Row, SavedRange};
type Res<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn set_output(u: &App, path: &Path) {
    let display = path.to_string_lossy();
    let filename = name(path);
    u.set_output_folder(display.strip_suffix(&filename).unwrap_or_default().into());
    u.set_output_name(filename.into());
    u.set_destination(display.as_ref().into());
}
fn name(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn time(v: f64) -> String {
    let t = (v * 1000.).round() as u64;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        t / 3600000,
        t / 60000 % 60,
        t / 1000 % 60,
        t % 1000
    )
}
#[derive(serde::Serialize, serde::Deserialize)]
struct Project {
    version: u32,
    sources: Vec<PathBuf>,
    selection: Clip,
    clips: Vec<Clip>,
    joined: bool,
    exact: bool,
}
// Compare at the same precision as the timestamps visible in the editor.
fn bounds(a: f64, b: f64) -> (u64, u64) {
    ((a * 1000.).round() as u64, (b * 1000.).round() as u64)
}

enum Target<'a> {
    Empty,
    Selection(&'a Editor),
    List(&'a [Clip]),
}
impl Target<'_> {
    fn snapshot(self, u: &App) -> Option<(Arc<[Clip]>, SharedString)> {
        match self {
            Self::Empty => None,
            Self::Selection(e) => Some((
                Arc::new([e.clip()]),
                format!(
                    "{}   ·   {} – {}",
                    u.get_summary(),
                    u.get_start_time(),
                    u.get_end_time()
                )
                .into(),
            )),
            Self::List(clips) => Some((
                Arc::from(clips),
                if u.get_draft() {
                    format!(
                        "{}   ·   Only the listed clips will be exported.",
                        u.get_summary()
                    )
                    .into()
                } else {
                    u.get_summary()
                },
            )),
        }
    }
}

#[derive(Default)]
struct Editor {
    export_clips: Arc<[Clip]>,
    listed: std::collections::HashSet<(u64, u64)>,
    list_summary: SharedString,
    list_trimmed: bool,
    cancel: Option<Arc<AtomicBool>>,
    sources: Vec<(PathBuf, Info)>,
    index: usize,
    clips: Vec<Clip>,
    player: Option<Player>,
    // At most one inactive decoder. It remains paused, owns its own event
    // queue and cannot publish a frame into the active player's preview.
    previous: Option<Player>,
    first_frames: std::collections::VecDeque<(PathBuf, Image)>,
    opening: Option<mpsc::Receiver<Thumbnail>>,
    start: f64,
    end: f64,
    pos: f64,
    volume: i32,
    films: std::collections::HashMap<PathBuf, Vec<Image>>,
    pending: std::collections::HashSet<PathBuf>,
}

enum Msg {
    Film(PathBuf, Vec<Thumbnail>),
    Export(Res<media::Saved>),
    Progress(u8),
    Open(PathBuf),
}
struct Thumbnail {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}

impl Thumbnail {
    // FFmpeg's P6 header carries the actual scaled size, including rotation
    // and sample aspect ratio. Keep all image pixels, including whitespace bytes.
    fn ppm(bytes: &[u8]) -> Option<Self> {
        let mut lines = bytes.splitn(4, |b| *b == b'\n');
        if lines.next()? != b"P6" {
            return None;
        }
        let mut dims = std::str::from_utf8(lines.next()?)
            .ok()?
            .split_ascii_whitespace();
        let width: u32 = dims.next()?.parse().ok()?;
        let height: u32 = dims.next()?.parse().ok()?;
        if lines.next()? != b"255" || !(1..=1920).contains(&width) || !(1..=1080).contains(&height)
        {
            return None;
        }
        let rgb = lines.next()?;
        if rgb.len() != (width * height * 3) as usize {
            return None;
        }
        Some(Self {
            width,
            height,
            rgb: rgb.to_vec(),
        })
    }

    fn image(self) -> Image {
        Image::from_rgb8(SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(
            &self.rgb,
            self.width,
            self.height,
        ))
    }
}

// Decode only the first video frame while libmpv initializes its playback
// devices. One worker and one queued request bound the cost of rapid switching.
// Each selection owns a unique response channel, so a late reply cannot appear
// after switching, removing a source or opening a project.
fn first_frame(path: &Path) -> Option<mpsc::Receiver<Thumbnail>> {
    type Request = (PathBuf, mpsc::Sender<Thumbnail>);
    static QUEUE: std::sync::OnceLock<mpsc::SyncSender<Request>> = std::sync::OnceLock::new();
    let worker = QUEUE.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<Request>(1);
        std::thread::spawn(move || {
            for (file, reply) in rx {
                if let Ok(result) = Command::new(media::tool("ffmpeg.exe"))
                    .creation_flags(0x08000000)
                    .args([
                        "-nostdin",
                        "-v",
                        "error",
                        "-threads",
                        "2",
                        "-protocol_whitelist",
                        "file",
                        "-i",
                    ])
                    .arg(file)
                    .args([
                        "-map",
                        "0:V:0",
                        "-frames:v",
                        "1",
                        "-vf",
                        "scale='min(iw,1920)':'min(ih,1080)':flags=lanczos:force_original_aspect_ratio=decrease:reset_sar=1",
                        "-c:v",
                        "ppm",
                        "-f",
                        "image2pipe",
                        "pipe:1",
                    ])
                    .output()
                    && result.status.success()
                    && let Some(picture) = Thumbnail::ppm(&result.stdout)
                {
                    let _ = reply.send(picture);
                }
            }
        });
        tx
    });
    let (tx, rx) = mpsc::channel();
    worker.try_send((path.to_owned(), tx)).ok()?;
    Some(rx)
}

fn film_frame(path: &Path, t: f64) -> Option<Thumbnail> {
    let out = Command::new(media::tool("ffmpeg.exe"))
        .creation_flags(0x08000000)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-threads",
            "2",
            "-protocol_whitelist",
            "file",
            "-ss",
            &format!("{t:.6}"),
            "-i",
        ])
        .arg(path)
        .args([
            "-an",
            "-sn",
            "-frames:v",
            "1",
            "-vf",
            "scale=192:108:force_original_aspect_ratio=decrease:reset_sar=1",
            "-c:v",
            "ppm",
            "-f",
            "image2pipe",
            "pipe:1",
        ])
        .output()
        .ok()?;
    if out.status.success() {
        Thumbnail::ppm(&out.stdout)
    } else {
        None
    }
}

fn film_worker(rx: mpsc::Receiver<(PathBuf, f64)>, tx: mpsc::Sender<Msg>) {
    // Keep at most two decoders (two threads each) off the UI thread.
    let parallel = std::thread::available_parallelism().is_ok_and(|n| n.get() >= 6);
    for (path, d) in rx {
        let first = film_frame(&path, 0.);
        let count = first
            .as_ref()
            .map_or(10, |f| (16 * f.height / f.width).clamp(10, 24));
        let mut frames = Vec::with_capacity(count as usize);
        frames.extend(first);
        let frame = |i| film_frame(&path, d * i as f64 / count as f64);
        // Fetch adjacent samples in pairs and publish them in timeline order.
        for i in (1..count).step_by(if parallel { 2 } else { 1 }) {
            if parallel && i + 1 < count {
                std::thread::scope(|s| {
                    let next = std::thread::Builder::new().spawn_scoped(s, || frame(i + 1));
                    frames.extend(frame(i));
                    frames.extend(match next {
                        Ok(handle) => handle.join().unwrap_or_default(),
                        Err(_) => frame(i + 1),
                    });
                });
            } else {
                frames.extend(frame(i));
            }
        }
        if tx.send(Msg::Film(path, frames)).is_err() {
            break;
        }
    }
}
fn clamp_selection(a: f64, b: f64, d: f64, step: f64, mode: i32) -> (f64, f64) {
    let delta = step.min(d);
    match mode {
        1 => (a.clamp(0., (b - delta).max(0.)), b),
        2 => (a, b.clamp((a + delta).min(d), d)),
        _ => {
            let len = (b - a).clamp(delta, d);
            let left = a.clamp(0., d - len);
            (left, left + len)
        }
    }
}
impl Editor {
    fn d(&self) -> f64 {
        self.sources.get(self.index).map_or(0., |s| s.1.duration)
    }
    fn step(&self) -> f64 {
        1. / self.sources[self.index].1.fps.max(1.)
    }
    fn clip(&self) -> Clip {
        Clip {
            path: self.sources[self.index].0.clone(),
            start: self.start,
            end: self.end,
        }
    }
    fn target(&self) -> Target<'_> {
        if !self.clips.is_empty() {
            Target::List(&self.clips)
        } else if self.sources.is_empty() {
            Target::Empty
        } else {
            Target::Selection(self)
        }
    }
    // Refresh on list changes and source switches, never on pointer movement.
    fn index_list(&mut self) {
        self.listed.clear();
        self.list_trimmed = false;
        if self.clips.is_empty() {
            return;
        }
        let mut total = 0.;
        for c in &self.clips {
            total += c.end - c.start;
            if c.path == self.sources[self.index].0 {
                self.listed.insert(bounds(c.start, c.end));
            }
            self.list_trimmed |= c.start > 0.
                || self
                    .sources
                    .iter()
                    .any(|(path, info)| *path == c.path && c.end < info.duration - 0.0005);
        }
        let count = self.clips.len();
        let unit = if count == 1 { "clip" } else { "clips" };
        self.list_summary = format!("{count} {unit}  ·  {}", time(total)).into();
    }
    fn update(&self, u: &App) {
        let d = self.d();
        u.set_lo(if d > 0. { (self.start / d) as f32 } else { 0. });
        u.set_hi(if d > 0. { (self.end / d) as f32 } else { 1. });
        u.set_start_time(time(self.start).into());
        u.set_end_time(time(self.end).into());
        let (summary, draft, trimmed) = match self.target() {
            Target::Empty => (SharedString::default(), false, false),
            Target::Selection(_) => (
                format!("Current selection  ·  {}", time(self.end - self.start)).into(),
                false,
                self.start > 0. || self.end < d - 0.0005,
            ),
            Target::List(_) => (
                self.list_summary.clone(),
                !self.listed.contains(&bounds(self.start, self.end)),
                self.list_trimmed,
            ),
        };
        u.set_summary(summary);
        u.set_draft(draft);
        u.set_trimmed(trimmed);
    }
    fn clock(&mut self, u: &App, t: f64) {
        self.pos = t.clamp(0., self.d());
        u.set_pos((self.pos / self.d().max(0.00001)) as f32);
        u.set_clock(format!("{} / {}", time(self.pos), time(self.d())).into());
    }
    fn seek(&mut self, u: &App, t: f64) {
        self.clock(u, t);
        if let Some(p) = self.player.as_mut() {
            p.seek(self.pos)
        }
    }
    fn scrubbing(&mut self, active: bool, playing: bool) -> Res<()> {
        if let Some(p) = self.player.as_mut() {
            p.scrub(active, self.pos, playing)?;
        }
        Ok(())
    }
    fn range(&mut self, u: &App, a: f64, b: f64, mode: i32) {
        (self.start, self.end) = clamp_selection(a, b, self.d(), self.step(), mode);
        self.update(u);
        self.seek(u, if mode == 2 { self.end } else { self.start });
    }
    fn rows(&self, u: &App) {
        let rows: Vec<_> = self
            .clips
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let d = self
                    .sources
                    .iter()
                    .find(|s| s.0 == c.path)
                    .unwrap()
                    .1
                    .duration;
                let thumb = self
                    .films
                    .get(&c.path)
                    .and_then(|frames| {
                        let j = (c.start / d * frames.len() as f64).round() as usize;
                        frames.get(j.min(frames.len().saturating_sub(1)))
                    })
                    .cloned()
                    .unwrap_or_default();
                Row {
                    title: format!("{:02}   {}", i + 1, name(&c.path)).into(),
                    range: format!("{}\n{}", time(c.start), time(c.end)).into(),
                    thumb,
                    left: (c.start / d) as f32,
                    right: (c.end / d) as f32,
                }
            })
            .collect();
        u.set_rows(ModelRc::from(rows.as_slice()));
    }
    fn show_film(&self, u: &App) {
        let frames = self
            .sources
            .get(self.index)
            .and_then(|s| self.films.get(&s.0))
            .map(Vec::as_slice)
            .unwrap_or_default();
        if let Some(image) = frames.first() {
            let size = image.size();
            u.set_frame_ratio(size.width as f32 / size.height as f32);
        }
        u.set_frames(ModelRc::from(frames));
    }
    fn select(
        &mut self,
        u: &App,
        i: usize,
        range: Option<(f64, f64)>,
        work: &mpsc::Sender<(PathBuf, f64)>,
    ) -> Res<()> {
        if i >= self.sources.len() {
            return Ok(());
        }
        let (path, info) = &self.sources[i];
        let d = info.duration;
        let (a, b) = range.unwrap_or((0., d));
        if !info.unchanged(path) {
            return Err("The source file changed or moved. Add it again.".into());
        }
        let fresh = self.player.is_none();
        let same = self.player.as_ref().is_some_and(|p| p.matches(path));
        if let Some(active) = &mut self.player {
            active.pause(true)?;
        }
        let mut preview = if same {
            self.player.as_mut().unwrap().activate(a)
        } else {
            let (next, preview) = if self.previous.as_ref().is_some_and(|p| p.matches(path)) {
                let mut next = self.previous.take().unwrap();
                next.volume(self.volume)?;
                let image = next.activate(a);
                (next, image)
            } else {
                let mut next =
                    Player::new(path, info.width as u64 * info.height as u64 > 1920 * 1080)?;
                next.volume(self.volume)?;
                next.open(a)?;
                (next, Image::default())
            };
            self.previous = self.player.replace(next);
            preview
        };
        self.opening = None;
        if a == 0. && preview.size().width == 0 {
            if let Some((_, image)) = self.first_frames.iter().find(|(p, _)| p == path) {
                preview = image.clone();
            } else {
                self.opening = first_frame(path);
            }
        }
        self.index = i;
        self.start = a;
        self.end = b;
        if !self.films.contains_key(path) && self.pending.insert(path.clone()) {
            let _ = work.send((path.clone(), d));
        }
        if fresh || self.sources.len() != slint::Model::row_count(&u.get_sources()) {
            let names: Vec<SharedString> = self.sources.iter().map(|s| name(&s.0).into()).collect();
            u.set_sources(ModelRc::from(names.as_slice()));
        }
        u.set_current(i as i32);
        u.set_info(
            format!(
                "{} × {}  ·  {:.2} fps{}",
                info.width,
                info.height,
                info.fps,
                if info.audio { "" } else { "  ·  No audio" }
            )
            .into(),
        );
        u.set_playing(false);
        u.set_preview(preview);
        u.set_ready(true);
        u.set_status(
            format!(
                "{}  ·  Click the Start or End time to jump to that point.",
                name(path)
            )
            .into(),
        );
        self.show_film(u);
        self.clock(u, a);
        self.index_list();
        self.update(u);
        if fresh {
            self.rows(u);
        }
        Ok(())
    }
    fn open(&mut self, u: &App, path: PathBuf, work: &mpsc::Sender<(PathBuf, f64)>) -> Res<()> {
        let path = std::path::absolute(path).map_err(err)?;
        if path.extension().is_some_and(|s| s == "kliprar") {
            let pr: Project =
                serde_json::from_slice(&std::fs::read(path).map_err(err)?).map_err(err)?;
            if pr.version != 1 {
                return Err("This project version is not supported.".into());
            }
            let mut sources = vec![];
            for p in pr.sources {
                if !p.is_absolute() || !p.is_file() {
                    return Err(format!("Source file not found · {}", p.display()));
                }
                sources.push((p.clone(), media::probe(&p)?));
            }
            for c in pr.clips.iter().chain([&pr.selection]) {
                if !sources.iter().any(|(path, info)| {
                    *path == c.path
                        && c.start >= 0.
                        && c.end > c.start
                        && c.end <= info.duration + 0.000001
                }) {
                    return Err("The project contains an invalid clip range.".into());
                }
            }
            let i = sources
                .iter()
                .position(|s| s.0 == pr.selection.path)
                .unwrap();
            let mut next = Editor {
                sources,
                clips: pr.clips,
                volume: self.volume,
                ..Default::default()
            };
            next.select(u, i, Some((pr.selection.start, pr.selection.end)), work)?;
            // A project may contain rows from sources that were never selected
            // in this session. Populate their previews after the active clip.
            for (path, info) in &next.sources {
                if next.clips.iter().any(|clip| clip.path == *path)
                    && next.pending.insert(path.clone())
                {
                    let _ = work.send((path.clone(), info.duration));
                }
            }
            *self = next;
            u.set_joined(pr.joined);
            u.set_exact(pr.exact);
            u.set_status("Project opened.".into());
            return Ok(());
        }
        if !path.is_file() {
            return Err("File not found.".into());
        }
        if let Some(i) = self.sources.iter().position(|s| s.0 == path) {
            return self.select(u, i, None, work);
        }
        let info = media::probe(&path)?;
        self.sources.push((path, info));
        let result = self.select(u, self.sources.len() - 1, None, work);
        if result.is_err() {
            self.sources.pop();
        }
        result
    }
    fn export_options(&mut self, u: &App, direct: bool) {
        u.set_direct(direct);

        u.set_saved_ranges(ModelRc::default());
        if let Some(p) = &mut self.player {
            let _ = p.pause(true);
        }
        let Some((clips, scope)) = self.target().snapshot(u) else {
            return;
        };
        self.export_clips = clips;
        let first = &self.export_clips[0];
        let stem = first.path.file_stem().unwrap_or_default().to_string_lossy();
        let original = first
            .path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let ext = if !direct {
            extension(u)
        } else if matches!(
            original.as_str(),
            "mp4" | "mkv" | "mov" | "webm" | "ts" | "m4v"
        ) {
            &original
        } else {
            "mp4"
        };
        let suffix = if direct { "lossless" } else { "cut" };
        let mut base = format!("{stem}-{suffix}");
        let mut n = 1;
        // Separate exports append a three-digit index. Check every derived name.
        let path = loop {
            let candidate = first.path.with_file_name(format!("{base}.{ext}"));
            let conflict = if self.export_clips.len() > 1 && !u.get_joined() {
                (1..=self.export_clips.len()).any(|i| {
                    first
                        .path
                        .with_file_name(format!("{base}-{i:03}.{ext}"))
                        .exists()
                })
            } else {
                candidate.exists()
            };
            if !conflict {
                break candidate;
            }
            n += 1;
            base = format!("{stem}-{suffix}-{n}");
        };
        set_output(u, &path);
        u.set_export_scope(scope);
        u.set_export_note("".into());
        u.set_phase(ExportPhase::Options);
    }
    fn export_action(&mut self, u: &App, op: &str, i: usize, tx: &mpsc::Sender<Msg>) -> Res<()> {
        if u.get_busy() {
            if op == "dismiss"
                && let Some(flag) = &self.cancel
            {
                flag.store(true, Ordering::Release);
                u.set_phase(ExportPhase::Cancelling);
                u.set_status("Cancelling export…".into());
            }
            return Ok(());
        }
        match op {
            "dismiss" => {
                u.set_phase(ExportPhase::Closed);
                self.export_clips = Arc::default();
            }
            "file" if u.get_done() => {
                Command::new("explorer.exe")
                    .arg(u.get_destination().as_str())
                    .spawn()
                    .map_err(err)?;
            }
            "folder" if u.get_done() => {
                let path = PathBuf::from(u.get_destination().as_str());
                if let Some(parent) = path.parent() {
                    Command::new("explorer.exe")
                        .arg(parent)
                        .spawn()
                        .map_err(err)?;
                }
            }
            _ if u.get_done() => (),
            "options" => {
                self.export_options(u, false);
                u.set_exact(true);
            }
            "format" => {
                u.set_container(i.min(2) as i32);
                let path = PathBuf::from(u.get_destination().as_str()).with_extension(extension(u));
                set_output(u, &path);
                u.set_export_note("".into());
            }
            "browse" => {
                let path = PathBuf::from(u.get_destination().as_str());
                let ext = extension(u);
                let mut dialog = FileDialog::new()
                    .set_title("Save video")
                    .add_filter(ext.to_uppercase(), &[ext])
                    .set_file_name(name(&path));
                if let Some(directory) = path.parent() {
                    dialog = dialog.set_directory(directory);
                }
                if let Some(out) = dialog.save_file() {
                    let out = out.with_extension(ext);
                    set_output(u, &out);
                    u.set_export_note("".into());
                }
            }
            "start" => {
                let clips = self.export_clips.clone();
                if clips.is_empty() {
                    return Err("No video to export.".into());
                }
                let out = PathBuf::from(u.get_destination().as_str());
                let exact = !u.get_direct() && u.get_exact();
                let separate = clips.len() > 1 && !u.get_joined();
                let height = if exact {
                    match u.get_resolution() {
                        1 => 720,
                        2 => 1080,
                        _ => 0,
                    }
                } else {
                    0
                };
                let high = exact && u.get_high();
                let flag = Arc::new(AtomicBool::new(false));
                let worker_cancel = flag.clone();
                let tx = tx.clone();
                std::thread::Builder::new()
                    .name("klipra-export".into())
                    .spawn(move || {
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let progress = |v| {
                                let _ = tx.send(Msg::Progress(v));
                            };
                            if out.parent().is_some_and(|p| !p.is_dir()) {
                                return Err(
                                    "Output folder not found. Click Browse to choose another folder."
                                        .into(),
                                );
                            }
                            media::save(
                                &clips,
                                &out,
                                media::SaveOptions {
                                    exact,
                                    separate,
                                    height,
                                    high,
                                },
                                &worker_cancel,
                                progress,
                            )
                        }))
                        .unwrap_or_else(|_| Err("The export stopped unexpectedly.".into()));
                        let _ = tx.send(Msg::Export(result));
                    })
                    .map_err(err)?;
                self.cancel = Some(flag);
                u.set_export_note("".into());
                u.set_progress(0);
                u.set_phase(ExportPhase::Running);
                u.set_status(format!("Exporting · {}", u.get_destination()).into());
            }
            _ => (),
        }
        Ok(())
    }
    fn finish_export(&mut self, u: &App, r: Res<media::Saved>) {
        let cancelled = self
            .cancel
            .take()
            .is_some_and(|flag| flag.load(Ordering::Acquire));

        match r {
            Ok(media::Saved {
                paths,
                ranges: aligned,
                duration,
                changed,
                selections,
            }) if !paths.is_empty() => {
                if changed {
                    let range = |c: &Clip| format!("{} – {}", time(c.start), time(c.end));
                    let rows: Vec<_> = selections
                        .iter()
                        .zip(&aligned)
                        .map(|(span, saved)| SavedRange {
                            number: if span.len() == 1 {
                                format!("{:02}", span.start + 1)
                            } else {
                                format!("{}–{}", span.start + 1, span.end)
                            }
                            .into(),
                            selected: if span.len() == 1 {
                                range(&self.export_clips[span.start])
                            } else {
                                format!("{} clips combined", span.len())
                            }
                            .into(),
                            saved: range(saved).into(),
                        })
                        .collect();
                    u.set_saved_ranges(ModelRc::from(rows.as_slice()));
                }
                u.set_progress(100);
                u.set_destination(paths[0].to_string_lossy().as_ref().into());
                let count = paths.len();
                let unit = if count == 1 { "file" } else { "files" };
                u.set_export_scope(
                    format!("{count} {unit}  ·  Total duration {}", time(duration)).into(),
                );
                u.set_status(format!("Saved · {count} {unit} · {}", paths[0].display()).into());
                u.set_phase(ExportPhase::Success);
            }
            other => {
                let note = other
                    .err()
                    .unwrap_or_else(|| "Could not create the output file.".into());
                u.set_progress(0);
                u.set_status(note.clone().into());
                u.set_export_note(note.into());
                if !cancelled {
                    u.set_phase(if u.get_direct() {
                        ExportPhase::Failed
                    } else {
                        ExportPhase::Options
                    });
                } else {
                    u.set_phase(ExportPhase::Closed);
                    self.export_clips = Arc::default();
                }
            }
        }
    }
    fn action(
        &mut self,
        u: &App,
        op: &str,
        i: usize,
        work: &mpsc::Sender<(PathBuf, f64)>,
        tx: &mpsc::Sender<Msg>,
    ) -> Res<()> {
        if u.get_export_open() {
            if let Err(note) = self.export_action(u, op, i, tx) {
                u.set_export_note(note.clone().into());
                u.set_status(note.into());
            }
            return Ok(());
        }
        match op {
            "add" | "project" => {
                let files = if op == "project" {
                    FileDialog::new()
                        .set_title("Open project")
                        .add_filter("Klipra projects", &["kliprar"])
                        .pick_file()
                        .into_iter()
                        .collect()
                } else {
                    FileDialog::new()
                        .set_title("Add video")
                        .add_filter(
                            "Video files",
                            &[
                                "mp4", "mov", "mkv", "webm", "m4v", "ts", "avi", "mts", "m2ts",
                            ],
                        )
                        .pick_files()
                        .unwrap_or_default()
                };
                for path in files {
                    self.open(u, path, work)?;
                }
            }
            _ if !u.get_ready() => (),
            "save" => {
                if let Some(path) = FileDialog::new()
                    .set_title("Save project")
                    .add_filter("Klipra projects", &["kliprar"])
                    .set_file_name("Project.kliprar")
                    .save_file()
                {
                    if path.extension().is_none_or(|x| x != "kliprar") {
                        return Err("Project files must use the .kliprar extension.".into());
                    }
                    let project = Project {
                        version: 1,
                        sources: self.sources.iter().map(|s| s.0.clone()).collect(),
                        selection: self.clip(),
                        clips: self.clips.clone(),
                        joined: u.get_joined(),
                        exact: u.get_exact(),
                    };
                    save_project(&path, &project)?;
                    u.set_status(format!("Project saved · {}", path.display()).into());
                }
            }
            "export" | "lossless" => {
                let direct = op == "lossless";
                self.export_options(u, direct);
                if direct && let Err(note) = self.export_action(u, "start", 0, tx) {
                    u.set_phase(ExportPhase::Failed);
                    u.set_export_note(note.clone().into());
                    u.set_status(note.into());
                }
            }
            "source" => self.select(u, i, None, work)?,
            "remove" if i < self.sources.len() => {
                let path = &self.sources[i].0;
                if self.clips.iter().any(|c| c.path == *path) {
                    return Err("Remove all clips from this source first.".into());
                }
                // Open the replacement before changing the source collection.
                // A missing replacement must not leave the editor without a player.
                if self.index == i && self.sources.len() > 1 {
                    let replacement = if i + 1 < self.sources.len() {
                        i + 1
                    } else {
                        i - 1
                    };
                    self.select(u, replacement, None, work)?;
                }
                let path = &self.sources[i].0;
                self.films.remove(path);
                self.first_frames.retain(|(file, _)| file != path);
                self.pending.remove(path);
                if self.previous.as_ref().is_some_and(|p| p.matches(path)) {
                    self.previous = None;
                }
                self.sources.remove(i);
                if self.sources.is_empty() {
                    self.player = None;
                    self.previous = None;
                    self.index = 0;
                    self.opening = None;
                    self.start = 0.;
                    self.end = 0.;
                    u.set_ready(false);
                    u.set_playing(false);
                    u.set_preview(Image::default());
                    u.set_sources(ModelRc::default());
                    u.set_info("".into());
                    u.set_status("Ready".into());
                    self.clock(u, 0.);
                    self.update(u);
                    self.show_film(u);
                } else {
                    if i < self.index {
                        self.index -= 1;
                    }
                    let names: Vec<SharedString> =
                        self.sources.iter().map(|s| name(&s.0).into()).collect();
                    u.set_sources(ModelRc::from(names.as_slice()));
                    u.set_current(self.index as i32);
                }
            }
            "play" | "control" => match i {
                0 => {
                    let p = self.player.as_mut().unwrap();
                    let paused = p.paused();
                    p.pause(!paused)?;
                    if paused && self.pos >= self.d() - 0.001 {
                        self.seek(u, 0.)
                    }
                }
                1 => {
                    self.player.as_mut().unwrap().pause(true)?;
                    self.seek(u, 0.);
                }
                _ => {
                    self.player.as_mut().unwrap().pause(true)?;
                    self.seek(
                        u,
                        self.pos + if i == 2 { -self.step() } else { self.step() },
                    );
                }
            },
            "clip" => {
                self.clips.push(self.clip());
                self.index_list();
                self.rows(u);
                self.update(u);
                u.set_status("Ready".into());
            }
            "activate" if i < self.clips.len() => {
                let c = &self.clips[i];
                let j = self.sources.iter().position(|s| s.0 == c.path).unwrap();
                let (start, end) = (c.start, c.end);
                if j == self.index {
                    // Reopening the same file blanks the preview and rebuilds
                    // the scrolling list while the new decoder is starting.
                    self.player.as_mut().unwrap().pause(true)?;
                    self.start = start;
                    self.end = end;
                    self.update(u);
                    self.seek(u, start);
                } else {
                    self.select(u, j, Some((start, end)), work)?;
                }
            }
            "order" if i / 3 < self.clips.len() => {
                let k = i / 3;
                match i % 3 {
                    0 if k > 0 => self.clips.swap(k, k - 1),
                    1 if k + 1 < self.clips.len() => self.clips.swap(k, k + 1),
                    2 => {
                        self.clips.remove(k);
                    }
                    _ => (),
                }
                self.index_list();
                self.rows(u);
                self.update(u);
            }
            "step" => {
                let delta = if i % 2 == 0 {
                    self.step()
                } else {
                    -self.step()
                };
                if i < 2 {
                    self.range(u, self.start + delta, self.end, 1)
                } else {
                    self.range(u, self.start, self.end + delta, 2)
                }
            }
            "mark" => {
                if i == 0 {
                    self.range(u, self.pos, self.end, 1)
                } else {
                    self.range(u, self.start, self.pos, 2)
                }
            }
            _ => (),
        }
        Ok(())
    }
    fn tick(&mut self, u: &App) -> Res<()> {
        if let Some(p) = self.player.as_mut() {
            let dpi = u.window().scale_factor();
            let w = (u.get_view_width() as f32 * dpi).round().clamp(16., 3840.) as u32;
            let h = (u.get_view_height() as f32 * dpi).round().clamp(16., 2160.) as u32;
            if let Some(frame) = p.tick(w, h)? {
                self.opening = None;
                let path = &self.sources[self.index].0;
                if self.pos == 0. && p.pos().is_some_and(|t| t.abs() < 0.0001) {
                    self.first_frames.retain(|(file, _)| file != path);
                    if self.first_frames.len() >= 4 {
                        self.first_frames.pop_front();
                    }
                    self.first_frames.push_back((path.clone(), frame.clone()));
                }
                u.set_preview(frame)
            } else if self.pos == 0.
                && let Some(rx) = &self.opening
            {
                match rx.try_recv() {
                    Ok(frame) => {
                        let image = frame.image();
                        u.set_preview(image);
                        self.opening = None;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => self.opening = None,
                    Err(mpsc::TryRecvError::Empty) => (),
                }
            }
            if !p.started() || p.unsettled() {
                return Ok(());
            }
            let playing = !p.paused();
            if playing != u.get_playing() {
                u.set_playing(playing)
            }
            if let Some(t) = p.pos()
                && (self.pos - t).abs() > 0.0001
            {
                self.clock(u, t)
            }
        }
        Ok(())
    }
}
fn extension(u: &App) -> &'static str {
    match u.get_container() {
        1 => "mkv",
        2 => "mov",
        _ => "mp4",
    }
}
fn save_project(path: &Path, project: &Project) -> Res<()> {
    use std::io::Write;
    let bytes = serde_json::to_vec_pretty(project).map_err(err)?;
    let temp = path.with_extension(format!("kliprar-{}.tmp", std::process::id()));
    let mut f = std::fs::File::create_new(&temp).map_err(err)?;
    let result = f.write_all(&bytes).and_then(|_| f.sync_all());
    drop(f);
    result
        .and_then(|_| std::fs::rename(&temp, path))
        .map_err(|e| {
            let _ = std::fs::remove_file(temp);
            err(e)
        })
}
fn report(u: &App, r: Res<()>) {
    if let Err(e) = r {
        u.set_status(e.into())
    }
}
fn main() -> Result<(), slint::PlatformError> {
    if let Err(error) = runtime::ensure() {
        rfd::MessageDialog::new()
            .set_title("Klipra setup failed")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{error}\n\nCheck your connection, free space and folder permissions. Relaunch Klipra to retry."))
            .show();
        return Ok(());
    }
    let u = App::new()?;
    let state = Rc::new(RefCell::new(Editor {
        volume: 100,
        ..Default::default()
    }));
    let (tx, rx) = mpsc::channel();
    let (work, jobs) = mpsc::channel();
    let result = tx.clone();
    std::thread::spawn(move || film_worker(jobs, result));
    u.set_status("Ready".into());
    state.borrow_mut().clock(&u, 0.);
    state.borrow().update(&u);
    let s = state.clone();
    let w = u.as_weak();
    let sender = tx.clone();
    let worker = work.clone();
    u.on_action(move |op, i| {
        let u = w.unwrap();
        if let Ok(mut e) = s.try_borrow_mut() {
            report(&u, e.action(&u, &op, i as usize, &worker, &sender))
        }
    });
    let s = state.clone();
    let w = u.as_weak();
    u.on_scrubbing(move |active| {
        let u = w.unwrap();
        report(&u, s.borrow_mut().scrubbing(active, u.get_playing()))
    });
    let s = state.clone();
    let w = u.as_weak();
    u.on_seek(move |t| {
        let mut e = s.borrow_mut();
        let d = e.d();
        e.seek(&w.unwrap(), d * t as f64)
    });
    let s = state.clone();
    let w = u.as_weak();
    u.on_selection(move |a, b, m| {
        let mut e = s.borrow_mut();
        let d = e.d();
        if d > 0. {
            e.range(&w.unwrap(), a as f64 * d, b as f64 * d, m)
        }
    });
    let s = state.clone();
    let w = u.as_weak();
    u.on_volume(move |v| {
        let mut e = s.borrow_mut();
        e.volume = v;
        if let Some(p) = &e.player {
            report(&w.unwrap(), p.volume(v))
        }
    });
    for path in std::env::args_os().skip(1) {
        let _ = tx.send(Msg::Open(path.into()));
    }
    let w = u.as_weak();
    let ctrl = Cell::new(false);
    u.window().on_winit_window_event(move |_, event| {
        match event {
            WindowEvent::DroppedFile(p) if !w.unwrap().get_export_open() => {
                let _ = tx.send(Msg::Open(p.clone()));
            }
            WindowEvent::ModifiersChanged(m) => ctrl.set(m.state().control_key()),
            WindowEvent::KeyboardInput { .. } if w.unwrap().get_menu_open() => {
                return EventResult::Propagate;
            }
            WindowEvent::KeyboardInput { event: k, .. } if w.unwrap().get_export_open() => {
                if k.physical_key == KeyCode::Escape
                    && k.state == ElementState::Pressed
                    && !k.repeat
                {
                    w.unwrap().invoke_action("dismiss".into(), 0);
                }
                return EventResult::PreventDefault;
            }
            WindowEvent::KeyboardInput { event: k, .. }
                if k.state == ElementState::Pressed && !k.repeat =>
            {
                let op = match k.physical_key {
                    x if x == KeyCode::Space => "play",
                    x if x == KeyCode::KeyE && ctrl.get() => "export",
                    x if x == KeyCode::KeyS && ctrl.get() => "save",
                    x if x == KeyCode::KeyO && ctrl.get() => "add",
                    _ => "",
                };
                if !op.is_empty() {
                    w.unwrap().invoke_action(op.into(), 0);
                    return EventResult::PreventDefault;
                }
            }
            _ => (),
        }
        EventResult::Propagate
    });
    let w = u.as_weak();
    u.window().on_close_requested(move || {
        if w.unwrap().get_busy() {
            w.unwrap()
                .set_status("You can close the window when the export finishes.".into());
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            slint::CloseRequestResponse::HideWindow
        }
    });
    let timer = slint::Timer::default();
    let w = u.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(16),
        move || {
            let Some(u) = w.upgrade() else { return };
            let Ok(mut e) = state.try_borrow_mut() else {
                return;
            };
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    Msg::Open(path) => report(&u, e.open(&u, path, &work)),
                    Msg::Film(path, data) => {
                        e.pending.remove(&path);
                        if e.sources.iter().any(|s| s.0 == path) {
                            let active = e.sources.get(e.index).is_some_and(|s| s.0 == path);
                            let in_rows = e.clips.iter().any(|c| c.path == path);
                            if !data.is_empty() {
                                e.films
                                    .insert(path, data.into_iter().map(Thumbnail::image).collect());
                            }
                            if active {
                                e.show_film(&u);
                            }
                            if in_rows {
                                e.rows(&u);
                            }
                        }
                    }
                    Msg::Progress(p) => u.set_progress(i32::from(p).min(99)),
                    Msg::Export(r) => e.finish_export(&u, r),
                }
            }
            report(&u, e.tick(&u));
        },
    );
    u.run()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_pixels_are_not_trimmed_or_padded() {
        let frame = Thumbnail::ppm(b"P6\n1 2\n255\n\n\x00\x02\x03\x04\x20").unwrap();
        assert_eq!((frame.width, frame.height), (1, 2));
        assert_eq!(frame.rgb, [10, 0, 2, 3, 4, 32]);
        assert!(Thumbnail::ppm(b"P6\n1 2\n255\n\x00").is_none());
    }
    #[test]
    fn selection_bounds() {
        assert_eq!(clamp_selection(-1., 2., 8., 0.04, 3), (0., 3.));
        assert_eq!(clamp_selection(7., 10., 8., 0.04, 3), (5., 8.));
        assert_eq!(clamp_selection(4., 2., 8., 0.04, 1), (1.96, 2.));
        assert_eq!(clamp_selection(1., 0., 8., 0.04, 2), (1., 1.04));
    }
}
