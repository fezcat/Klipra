use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, hash_map::Entry},
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    thread,
    time::{Duration, Instant, SystemTime},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub path: PathBuf,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone)]
pub struct Info {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub fps: f64,
    pub audio: bool,
    origin: f64,
    format: String,
    tracks: Vec<Value>,
    stamp: (u64, SystemTime),
}

type Result<T> = std::result::Result<T, String>;
impl Info {
    pub fn unchanged(&self, path: &Path) -> bool {
        stamp(path).is_ok_and(|value| value == self.stamp)
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn tool(name: &str) -> PathBuf {
    #[cfg(test)]
    if let Some(dir) = std::env::var_os("KLIPRA_RUNTIME_DIR") {
        return PathBuf::from(dir).join("tools").join(name);
    }
    let exe = std::env::current_exe().expect("Could not locate the application");
    exe.parent().unwrap().join("tools").join(name)
}

fn command(name: &str) -> Command {
    let mut c = Command::new(tool(name));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c.args(["-v", "error"]);
    c
}
fn ffmpeg() -> Command {
    let mut c = command("ffmpeg.exe");
    c.args(["-nostdin", "-xerror", "-n"]);
    c
}
fn check(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err("Export cancelled.".into())
    } else {
        Ok(())
    }
}

// Drain both pipes independently. The supervising thread remains available to
// stop a stalled process, even before FFmpeg has written its first progress line.
fn run(cmd: &mut Command, cancel: &AtomicBool, progress: Option<&dyn Fn(f64)>) -> Result<Vec<u8>> {
    capture(cmd, cancel, progress, false)
}
fn capture(
    cmd: &mut Command,
    cancel: &AtomicBool,
    progress: Option<&dyn Fn(f64)>,
    index: bool,
) -> Result<Vec<u8>> {
    check(cancel)?;
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{} • {e}", cmd.get_program().to_string_lossy()))?;
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut stderr = child.stderr.take().unwrap();
    let clock = AtomicU64::new(0);
    let encoding = progress.is_some();
    thread::scope(|scope| {
        let out = scope.spawn(|| -> std::io::Result<Vec<u8>> {
            let mut data = Vec::new();
            if encoding {
                for line in stdout.lines() {
                    if let Some(us) = line?
                        .strip_prefix("out_time_us=")
                        .and_then(|v| v.parse::<u64>().ok())
                    {
                        clock.fetch_max(us, Ordering::Relaxed);
                    }
                }
            } else if index {
                // Only retain random access packet timestamps. Decoding the
                // entire source or accumulating all packets is unnecessary.
                let mut line = String::new();
                while stdout.read_line(&mut line)? != 0 {
                    if let Some((pts, flags)) = line.trim_end().split_once(',')
                        && flags.starts_with('K')
                        && !flags.contains('D')
                        && let Ok(t) = pts.parse::<i64>()
                    {
                        data.extend_from_slice(&t.to_le_bytes());
                    }
                    clock.fetch_add(1, Ordering::Relaxed);
                    line.clear();
                }
            } else {
                stdout.read_to_end(&mut data)?;
            }
            Ok(data)
        });
        let errors = scope.spawn(|| {
            let mut message = Vec::new();
            let _ = stderr.by_ref().take(4096).read_to_end(&mut message);
            let _ = std::io::copy(&mut stderr, &mut std::io::sink());
            message
        });
        let mut last = 0;
        let mut changed = Instant::now();
        let timeout = Duration::from_secs(if encoding { 120 } else { 45 });
        let status = loop {
            let us = clock.load(Ordering::Relaxed);
            if us > last {
                if let Some(report) = progress {
                    report(us as f64 / 1e6)
                }
                last = us;
                changed = Instant::now();
            }
            if cancel.load(Ordering::Relaxed) || changed.elapsed() >= timeout {
                let _ = child.kill();
                let _ = child.wait();
                check(cancel)?;
                return Err("Media processing stopped because it timed out.".into());
            }
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(err(e));
                }
            }
        };
        let message = errors.join().map_err(|_| "Could not read the error log.")?;
        let data = out
            .join()
            .map_err(|_| "Could not read the media output.")?
            .map_err(err)?;
        check(cancel)?;
        if !status.success() {
            return Err(format!(
                "{status} • {}",
                String::from_utf8_lossy(&message)
                    .chars()
                    .take(1000)
                    .collect::<String>()
            ));
        }
        Ok(data)
    })
}
fn stamp(path: &Path) -> Result<(u64, SystemTime)> {
    let meta = fs::metadata(path).map_err(err)?;
    if !meta.is_file() {
        return Err("Choose a local file.".into());
    }
    Ok((meta.len(), meta.modified().map_err(err)?))
}
fn number(v: &Value) -> Option<f64> {
    v.as_str()?.parse::<f64>().ok().filter(|n| n.is_finite())
}
pub fn probe(path: &Path) -> Result<Info> {
    probe_job(path, &AtomicBool::new(false))
}
fn probe_job(path: &Path, cancel: &AtomicBool) -> Result<Info> {
    let stamp = stamp(path)?;
    let bytes=run(command("ffprobe.exe").args(["-protocol_whitelist","file","-of","json","-show_data_hash","sha256",
        "-show_entries","format=duration,start_time,format_name:stream=codec_type,codec_name,width,height,pix_fmt,profile,level,time_base,sample_aspect_ratio,avg_frame_rate,r_frame_rate,sample_rate,channels,channel_layout,extradata_hash,color_space,color_transfer,color_primaries,color_range,duration:stream_side_data=rotation:stream_disposition=attached_pic",
        "-i"]).arg(path),cancel,None)?;
    let data: Value = serde_json::from_slice(&bytes).map_err(err)?;
    let mut tracks = data["streams"]
        .as_array()
        .ok_or("No media streams found.")?
        .clone();
    let v = tracks
        .iter()
        .find(|t| t["codec_type"] == "video" && t["disposition"]["attached_pic"] != 1)
        .ok_or("No video stream found.")?;
    let mut width = v["width"].as_u64().unwrap_or(0) as u32;
    let mut height = v["height"].as_u64().unwrap_or(0) as u32;
    if width == 0 || height == 0 {
        return Err("Invalid video dimensions.".into());
    }
    if v["side_data_list"][0]["rotation"].as_i64().unwrap_or(0) % 180 != 0 {
        std::mem::swap(&mut width, &mut height)
    }
    let fps = ["avg_frame_rate", "r_frame_rate"]
        .iter()
        .find_map(|k| {
            let (n, d) = v[*k].as_str()?.split_once('/')?;
            let f = n.parse::<f64>().ok()? / d.parse::<f64>().ok()?;
            (f.is_finite() && f > 0.).then_some(f)
        })
        .unwrap_or(30.);
    let duration = number(&data["format"]["duration"])
        .or_else(|| number(&v["duration"]))
        .filter(|n| *n > 0.)
        .ok_or("Could not read the video duration.")?;
    for t in &mut tracks {
        if let Some(fields) = t.as_object_mut() {
            fields.remove("duration");
            fields.remove("avg_frame_rate");
        }
    }
    Ok(Info {
        width,
        height,
        duration,
        fps,
        audio: tracks.iter().any(|t| t["codec_type"] == "audio"),
        origin: number(&data["format"]["start_time"]).unwrap_or(0.),
        format: data["format"]["format_name"]
            .as_str()
            .unwrap_or("")
            .to_owned(),
        tracks,
        stamp,
    })
}

struct Workspace(PathBuf);
impl Workspace {
    fn new(parent: &Path) -> Result<Self> {
        let id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(err)?
            .as_nanos();
        let dir = parent.join(format!(".klipra-{}-{id}", std::process::id()));
        fs::create_dir(&dir).map_err(err)?;
        Ok(Self(dir))
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn is_keyframe(c: &Clip, source: &Info, time: f64, cancel: &AtomicBool) -> Result<bool> {
    if time == 0. || (time - source.duration).abs() < 0.000001 {
        return Ok(true);
    }
    let at = time + source.origin;
    let bytes = run(
        command("ffprobe.exe")
            .args([
                "-protocol_whitelist",
                "file",
                "-of",
                "json",
                "-select_streams",
                "V:0",
                "-read_intervals",
                &format!("{:.6}%+#32", at.max(0.)),
                "-show_entries",
                "packet=pts_time,flags",
                "-i",
            ])
            .arg(&c.path),
        cancel,
        None,
    )?;
    let data: Value = serde_json::from_slice(&bytes).map_err(err)?;
    Ok(data["packets"].as_array().is_some_and(|p| {
        p.iter().any(|t| {
            t["flags"].as_str().is_some_and(|s| s.contains('K'))
                && number(&t["pts_time"]).is_some_and(|time| (time - at).abs() < 0.000001)
        })
    }))
}

#[derive(Debug, Clone, Copy)]
pub struct SaveOptions {
    pub exact: bool,
    pub separate: bool,
    pub height: u32,
    pub high: bool,
}

#[derive(Debug)]
pub struct Saved {
    pub paths: Vec<PathBuf>,
    pub duration: f64,
    pub ranges: Vec<Clip>,
    /// Original zero-based selection indices contributing to each output range.
    pub selections: Vec<std::ops::Range<usize>>,
    pub changed: bool,
}

struct Plan {
    ranges: Vec<Clip>,
    selections: Vec<std::ops::Range<usize>>,
    sources: HashMap<PathBuf, Info>,
    changed: bool,
}

fn keyframes(path: &Path, info: &Info, cancel: &AtomicBool) -> Result<Vec<f64>> {
    let (n, d) = info
        .tracks
        .iter()
        .find(|t| t["codec_type"] == "video" && t["disposition"]["attached_pic"] != 1)
        .and_then(|v| v["time_base"].as_str())
        .and_then(|t| t.split_once('/'))
        .ok_or("Could not read the video time base.")?;
    let n = n.parse::<u32>().map_err(err)?;
    let d = d.parse::<u32>().map_err(err)?;
    if n == 0 || d == 0 {
        return Err("Invalid video time base.".into());
    }
    let bytes = capture(
        command("ffprobe.exe")
            .args([
                "-protocol_whitelist",
                "file",
                "-select_streams",
                "V:0",
                "-show_entries",
                "packet=pts,flags",
                "-of",
                "csv=p=0",
                "-i",
            ])
            .arg(path),
        cancel,
        None,
        true,
    )?;
    // Keep a genuine zero-time key distinct from a missing packet index.
    // A partial request must never silently become a full copy on scan failure.
    let mut keys: Vec<f64> = bytes
        .chunks_exact(8)
        .map(|p| {
            i64::from_le_bytes(p.try_into().unwrap()) as f64 * n as f64 / d as f64 - info.origin
        })
        .filter(|&t| t >= 0. && t < info.duration)
        .collect();
    if keys.is_empty() {
        return Err("No valid keyframes found for a lossless cut. Choose Exact.".into());
    }
    keys.sort_unstable_by(f64::total_cmp);
    keys.dedup();
    check(cancel)?;
    Ok(keys)
}

fn plan(clips: &[Clip], options: SaveOptions, cancel: &AtomicBool) -> Result<Plan> {
    let mut sources = HashMap::new();
    let mut indexes = HashMap::new();
    let mut ranges: Vec<Clip> = Vec::with_capacity(clips.len());
    let mut selections: Vec<std::ops::Range<usize>> = Vec::with_capacity(clips.len());
    let mut changed = false;
    for (i, original) in clips.iter().enumerate() {
        let mut c = original.clone();
        check(cancel)?;
        let info = match sources.entry(c.path.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(probe_job(&c.path, cancel)?),
        };
        if !c.start.is_finite()
            || !c.end.is_finite()
            || c.start < 0.
            || c.start >= info.duration
            || c.end <= c.start
            || c.end > info.duration + 0.001
        {
            return Err("Invalid clip range.".into());
        }
        c.end = c.end.min(info.duration);
        if !options.exact && (c.start != 0. || c.end != info.duration) {
            let keys = match indexes.entry(c.path.clone()) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => entry.insert(keyframes(&c.path, info, cancel)?),
            };
            let left = keys.partition_point(|&t| t <= c.start);
            let right = keys.partition_point(|&t| t < c.end);
            c.start = if left == 0 { 0. } else { keys[left - 1] };
            c.end = keys.get(right).copied().unwrap_or(info.duration);
            changed |= (original.start - c.start).abs() >= 0.0005
                || (original.end - c.end).abs() >= 0.0005;
        }
        // Compare the unmodified timeline first. A real overlap, deliberate
        // replay, reversed ordering or source switch is a hard edit boundary.
        if !options.exact
            && !options.separate
            && let Some(previous) = ranges.last_mut()
            && previous.path == c.path
            && clips[i - 1].end <= original.start
            && c.start < previous.end
        {
            previous.end = previous.end.max(c.end);
            selections.last_mut().unwrap().end = i + 1;
            changed = true;
        } else {
            ranges.push(c);
            selections.push(i..i + 1);
        }
    }
    Ok(Plan {
        ranges,
        selections,
        sources,
        changed,
    })
}

fn verify(
    path: &Path,
    size: (u32, u32),
    audio: bool,
    duration: f64,
    cancel: &AtomicBool,
) -> Result<Info> {
    let m = probe_job(path, cancel)?;
    if (m.width, m.height) != size
        || m.audio != audio
        || (m.duration - duration).abs() > 0.12 + 2. / m.fps
    {
        return Err(format!(
            "Output verification failed. {}×{} • {:.3} s (expected {:.3} s)",
            m.width, m.height, m.duration, duration
        ));
    }
    for at in [0., (duration - 0.4).max(0.)] {
        run(
            ffmpeg()
                .args(["-ss", &format!("{at:.6}"), "-i"])
                .arg(path)
                .args([
                    "-t", "0.4", "-map", "0:V:0", "-map", "0:a?", "-f", "null", "-",
                ]),
            cancel,
            None,
        )?;
        if duration <= 0.4 {
            break;
        }
    }
    Ok(m)
}

struct Job<'a> {
    aligned: bool,
    checked: HashMap<(PathBuf, u64), bool>,
    output_duration: f64,
    height: u32,
    high: bool,
    nvenc: bool,
    cancel: &'a AtomicBool,
    progress: &'a dyn Fn(u8),
    total: f64,
    done: f64,
    last: std::cell::Cell<u8>,
}
impl Job<'_> {
    // Same container and full timeline. Keep all streams, metadata, chapter
    // markers and timestamps. Copy in chunks so cancellation remains responsive.
    fn duplicate(&mut self, c: &Clip, source: &Info, dst: &Path) -> Result<()> {
        let mut reader = fs::File::open(&c.path).map_err(err)?;
        let mut writer = fs::File::create_new(dst).map_err(err)?;
        let mut bytes = vec![0; 1024 * 1024];
        let mut copied = 0u64;
        loop {
            check(self.cancel)?;
            let n = reader.read(&mut bytes).map_err(err)?;
            if n == 0 {
                break;
            }
            writer.write_all(&bytes[..n]).map_err(err)?;
            copied += n as u64;
            self.report(
                2 + ((self.done + source.duration * copied as f64 / source.stamp.0 as f64) * 95.
                    / self.total)
                    .min(95.) as u8,
            );
        }
        drop(writer);
        if copied != source.stamp.0 || stamp(dst)?.0 != copied {
            return Err("Could not verify that the copy matches the source.".into());
        }
        self.done += source.duration;
        self.output_duration += verify(
            dst,
            (source.width, source.height),
            source.audio,
            source.duration,
            self.cancel,
        )?
        .duration;
        Ok(())
    }
    fn report(&self, n: u8) {
        if n > self.last.get() {
            self.last.set(n);
            (self.progress)(n);
        }
    }
    fn encode(&mut self, cmd: &mut Command, duration: f64, weight: f64) -> Result<()> {
        let advance = |time: f64| {
            self.report(
                2 + ((self.done + time.min(duration) * weight) * 95. / self.total)
                    .floor()
                    .min(95.) as u8,
            )
        };
        run(cmd, self.cancel, Some(&advance))?;
        advance(duration);
        self.done += duration * weight;
        check(self.cancel)
    }
}

fn render(
    clips: &[Clip],
    sources: &HashMap<PathBuf, Info>,
    target: &Path,
    exact: bool,
    job: &mut Job,
) -> Result<()> {
    let first = &sources[&clips[0].path];
    let mut w = first.width;
    let mut h = first.height;
    let mut fps = first.fps;
    let mut audio = false;
    for c in clips {
        let m = &sources[&c.path];
        if !exact {
            if m.tracks != first.tracks {
                return Err(
                    "These clips have incompatible streams or dimensions. Choose Exact.".into(),
                );
            }
            if !job.aligned {
                for t in [c.start, c.end] {
                    let aligned = match job.checked.entry((c.path.clone(), t.to_bits())) {
                        Entry::Occupied(entry) => *entry.get(),
                        Entry::Vacant(entry) => *entry.insert(is_keyframe(c, m, t, job.cancel)?),
                    };
                    if !aligned {
                        return Err("This cut requires frame-accurate encoding.".into());
                    }
                }
            }
        }
        w = w.max(m.width);
        h = h.max(m.height);
        fps = fps.max(m.fps);
        audio |= m.audio;
    }
    if exact {
        if job.height != 0 {
            w = ((w as f64 * job.height as f64 / h as f64 / 2.).round() as u32).max(1) * 2;
            h = job.height;
        } else {
            w = w.next_multiple_of(2);
            h = h.next_multiple_of(2);
        }
    }
    let mut manifest = String::from("ffconcat version 1.0\n");
    let mut total = 0.;
    let ext = target.extension().unwrap().to_string_lossy();
    let continuous_audio = exact && audio && clips.len() > 1;
    let ac = if ext == "webm" { "libopus" } else { "aac" };
    let part_ext = if continuous_audio {
        "mkv"
    } else {
        ext.as_ref()
    };
    let mut verified_parts = HashMap::new();
    for (i, c) in clips.iter().enumerate() {
        let info = &sources[&c.path];
        let duration = c.end - c.start;
        total += duration;
        // A replay still occupies its full duration, but a verified part can
        // appear more than once in the same concat manifest.
        let key = (&c.path, c.start.to_bits(), c.end.to_bits());
        if let Some(name) = verified_parts.get(&key) {
            check(job.cancel)?;
            manifest.push_str(&format!("file {name}\nduration {duration:.6}\n"));
            job.done += duration * 0.9;
            continue;
        }
        let name = format!("part{i}.{part_ext}");
        let part = if clips.len() == 1 {
            target.to_owned()
        } else {
            target.with_file_name(&name)
        };
        let mut cmd = ffmpeg();
        cmd.args(["-nostats", "-stats_period", "0.15", "-progress", "pipe:1"]);
        cmd.args([
            "-protocol_whitelist",
            "file",
            "-ss",
            &format!("{:.6}", c.start),
            "-i",
        ])
        .arg(&c.path);
        if exact {
            if audio && !info.audio {
                cmd.args([
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("anullsrc=r=48000:cl=stereo:d={duration:.6}"),
                ]);
            }
            cmd.args(["-map", "0:V:0"]);
            if audio {
                cmd.args([
                    "-map",
                    if info.audio { "0:a:0" } else { "1:a:0" },
                    "-af",
                    &format!("aresample=48000:async=1:first_pts=0,apad=whole_dur={duration:.6},atrim=duration={duration:.6}"),
                    "-ac",
                    "2",
                    "-c:a",
                    if continuous_audio { "pcm_s16le" } else { ac },
                    "-b:a",
                    if job.high {"192k"} else {"160k"},
                ]);
            }
            let mut vf = format!("pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black,setsar=1");
            if job.height != 0 {
                vf = format!(
                    "scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2:reset_sar=1,{vf}"
                );
            }
            if clips
                .iter()
                .any(|x| (sources[&x.path].fps - fps).abs() > 0.001)
            {
                vf.push_str(&format!(",fps={fps:.8}"));
            }
            cmd.args(["-vf", &vf, "-pix_fmt", "yuv420p"]);
            if ext == "webm" {
                cmd.args([
                    "-c:v",
                    "libvpx-vp9",
                    "-crf",
                    if job.high { "25" } else { "32" },
                    "-b:v",
                    "0",
                ]);
            } else if job.nvenc {
                cmd.args([
                    "-c:v",
                    "h264_nvenc",
                    "-preset",
                    "p4",
                    "-tune",
                    "hq",
                    "-rc",
                    "vbr",
                    "-cq",
                    if job.high { "16" } else { "20" },
                    "-b:v",
                    "0",
                ]);
            } else {
                cmd.args([
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                    "-crf",
                    if job.high { "17" } else { "22" },
                ]);
            }
        } else {
            cmd.args(["-map", "0", "-c", "copy"]);
            if c.end < info.duration {
                cmd.args([
                    "-bsf:v",
                    &format!("noise=drop='lt(pts,0)+gte(pts*tb,{duration:.9}-0.0000001)'"),
                ]);
            }
            if clips.len() > 1 && audio {
                cmd.args([
                    "-bsf:a",
                    &format!("noise=drop='lt(pts,0)+gte(pts*tb,{duration:.6})'"),
                ]);
            }
        }
        if part_ext == "m4v" {
            cmd.args(["-f", "mp4"]);
        }
        cmd.args(["-map_chapters", "-1", "-t", &format!("{duration:.6}")])
            .arg(&part);
        job.encode(&mut cmd, duration, if clips.len() > 1 { 0.9 } else { 1. })?;
        let result = verify(&part, (w, h), audio, duration, job.cancel)?;
        if !exact
            && (result.tracks.len() != info.tracks.len()
                || result.tracks.iter().zip(&info.tracks).any(|(a, b)| {
                    a["codec_type"] != b["codec_type"] || a["codec_name"] != b["codec_name"]
                }))
        {
            return Err("A media stream was lost while copying.".into());
        }
        if clips.len() == 1 {
            job.output_duration += result.duration;
        }
        manifest.push_str(&format!("file {name}\nduration {duration:.6}\n"));
        verified_parts.insert(key, name);
    }
    if clips.len() > 1 {
        let list = target.with_file_name("clips.ffconcat");
        fs::write(&list, manifest).map_err(err)?;
        let mut join = ffmpeg();
        join.args(["-nostats", "-stats_period", "0.15", "-progress", "pipe:1"]);
        join.args(["-f", "concat", "-safe", "1", "-i"])
            .arg(list)
            .args(["-map", "0", "-c:v", "copy"]);
        if continuous_audio {
            join.args(["-c:a", ac, "-b:a", if job.high { "192k" } else { "160k" }]);
        } else {
            join.args(["-c", "copy"]);
        }
        if ext == "m4v" {
            join.args(["-f", "mp4"]);
        }
        job.encode(join.arg(target), total, 0.1)?;
        let output = verify(target, (w, h), audio, total, job.cancel)?;
        if !exact && output.tracks.len() != first.tracks.len() {
            return Err("A media stream was lost while joining clips.".into());
        }
        job.output_duration += output.duration;
    }
    Ok(())
}

// A rejected copy or hardware encode cannot contaminate the next attempt.
// Only verified output leaves this private directory.
fn try_render(
    group: &[Clip],
    sources: &HashMap<PathBuf, Info>,
    file: &Path,
    encode: bool,
    job: &mut Job,
) -> Result<bool> {
    let attempt = Workspace::new(file.parent().unwrap())?;
    let tmp = attempt.0.join(file.file_name().unwrap());
    let prior = (job.done, job.output_duration);
    let ok = render(group, sources, &tmp, encode, job).is_ok();
    check(job.cancel)?;
    if ok {
        fs::rename(tmp, file).map_err(err)?;
    } else {
        (job.done, job.output_duration) = prior;
    }
    Ok(ok)
}

pub fn save(
    clips: &[Clip],
    output: &Path,
    options: SaveOptions,
    cancel: &AtomicBool,
    progress: impl Fn(u8),
) -> Result<Saved> {
    check(cancel)?;
    let SaveOptions {
        exact,
        separate,
        height,
        high,
    } = options;
    if !matches!(height, 0 | 720 | 1080) {
        return Err("Invalid resolution.".into());
    }
    if !exact && height != 0 {
        return Err("Choose Exact to change the resolution.".into());
    }
    if clips.is_empty() {
        return Err("Select a clip.".into());
    }
    let output = std::path::absolute(output).map_err(err)?;
    let ext = output
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "mp4" | "mkv" | "mov" | "webm" | "ts" | "m4v") {
        return Err("Unsupported output file extension.".into());
    }
    let stem = output.file_stem().unwrap().to_string_lossy();
    let count = if separate { clips.len() } else { 1 };
    let outputs: Vec<_> = (0..count)
        .map(|i| {
            if count == 1 {
                output.clone()
            } else {
                output.with_file_name(format!("{stem}-{:03}.{ext}", i + 1))
            }
        })
        .collect();
    for path in &outputs {
        if path.try_exists().map_err(err)? {
            return Err(format!("File already exists • {}", path.display()));
        }
    }
    let Plan {
        ranges,
        selections,
        sources,
        changed,
    } = plan(clips, options, cancel)?;
    let clips = &ranges[..];
    let mut job = Job {
        aligned: !exact,
        checked: HashMap::new(),
        output_duration: 0.,
        height,
        high,
        nvenc: ext != "webm",
        cancel,
        progress: &progress,
        total: clips.iter().map(|c| c.end - c.start).sum(),
        done: 0.,
        last: std::cell::Cell::new(0),
    };
    job.report(2);
    check(cancel)?;
    let work = Workspace::new(output.parent().ok_or("Choose an output folder.")?)?;
    let mut staged = Vec::new();
    for i in 0..count {
        let file = work.0.join(format!("ready{i}.{ext}"));
        let group = if separate { &clips[i..=i] } else { clips };
        let c = &group[0];
        let source = &sources[&c.path];
        let no_filters = height == 0;
        let same_container = c
            .path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case(&ext))
            && source.format.split(',').any(|name| {
                name == match ext.as_str() {
                    "ts" => "mpegts",
                    "mkv" => "matroska",
                    "m4v" => "mp4",
                    other => other,
                }
            });
        if no_filters
            && group.len() == 1
            && c.start == 0.
            && c.end == source.duration
            && same_container
        {
            job.duplicate(c, source, &file)?;
        } else if !exact {
            // Explicit lossless is strict: never silently transcode on failure.
            render(group, &sources, &file, false, &mut job)?;
        } else {
            let copyable = no_filters
                && group.iter().all(|clip| {
                    let info = &sources[&clip.path];
                    info.tracks
                        .iter()
                        .filter(|s| s["codec_type"] == "video")
                        .count()
                        == 1
                        && info.tracks.iter().all(|s| {
                            s["codec_type"] == "audio"
                                || s["codec_name"] == "h264"
                                || s["codec_name"] == "hevc"
                        })
                });
            let copied = copyable && try_render(group, &sources, &file, false, &mut job)?;
            if !copied && !(job.nvenc && try_render(group, &sources, &file, true, &mut job)?) {
                job.nvenc = false;
                render(group, &sources, &file, true, &mut job)?;
            }
        }
        staged.push(file);
    }
    for (path, info) in sources {
        if !info.unchanged(&path) {
            return Err("The source file changed during export.".into());
        }
    }
    job.report(99);
    check(cancel)?;
    // Publish only verified files without replacing a concurrent writer.
    for (i, (src, dst)) in staged.iter().zip(&outputs).enumerate() {
        publish(src, dst).map_err(|e| {
            let unit = if i == 1 { "file" } else { "files" };
            format!("{i} {unit} saved. Could not save {} • {e}", dst.display())
        })?;
    }
    job.report(100);
    Ok(Saved {
        paths: outputs,
        duration: job.output_duration,
        ranges,
        selections,
        changed,
    })
}

#[cfg(windows)]
fn publish(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (from, to) = (wide(src), wide(dst));
    // Both NUL-terminated buffers live until return. No REPLACE_EXISTING.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
#[cfg(not(windows))]
fn publish(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::hard_link(src, dst)
}
