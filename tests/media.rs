#[path = "../src/media.rs"]
mod media;
use media::{Clip, SaveOptions, Saved, probe, save, tool};
use std::{fs, path::Path, process::Command};

fn export(clips: &[Clip], path: &Path, exact: bool, separate: bool) -> Result<Saved, String> {
    save(
        clips,
        path,
        SaveOptions {
            exact,
            separate,
            height: 0,
            high: true,
        },
        &std::sync::atomic::AtomicBool::new(false),
        |_| {},
    )
}

#[test]
fn current_selection_progress_cancel_and_resolution() {
    use std::{
        cell::RefCell,
        sync::atomic::{AtomicBool, Ordering},
    };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("selection-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut clip = fixture(&dir.join("input.mp4"), "320x180", true);
    clip.end = probe(&clip.path).unwrap().duration;
    let cancel = AtomicBool::new(false);
    for (height, high) in [(0, false), (720, true), (1080, false)] {
        let out = dir.join(format!("selection-{height}.mp4"));
        let history = RefCell::new(Vec::new());
        save(
            std::slice::from_ref(&clip),
            &out,
            SaveOptions {
                exact: true,
                separate: false,
                height,
                high,
            },
            &cancel,
            |p| history.borrow_mut().push(p),
        )
        .unwrap();
        let info = probe(&out).unwrap();
        let history = history.into_inner();
        eprintln!(
            "selection {height} high={high}, {}x{}, duration {}, progress {history:?}",
            info.width, info.height, info.duration
        );
        assert_eq!(
            (info.width, info.height),
            match height {
                0 => (320, 180),
                720 => (1280, 720),
                _ => (1920, 1080),
            }
        );
        assert!(info.audio);
        if height == 0 {
            assert_eq!(fs::read(&out).unwrap(), fs::read(&clip.path).unwrap());
        }
        assert!(history.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(history.last(), Some(&100));
        clip.end = 0.92;
    }
    let mut tiny = fixture(&dir.join("tiny.mp4"), "64x64", false);
    tiny.start = 0.16;
    let tiny_out = dir.join("tiny-cut.mp4");
    export(&[tiny], &tiny_out, true, false).unwrap();
    let status = Command::new(tool("ffprobe.exe"))
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream_tags=encoder",
            "-of",
            "compact",
        ])
        .arg(tiny_out)
        .output()
        .unwrap();
    assert!(status.status.success());
    eprintln!(
        "64x64 fallback {}",
        String::from_utf8_lossy(&status.stdout).trim()
    );
    clip.end = 3.;
    let out = dir.join("cancelled.mp4");
    let history = RefCell::new(Vec::new());
    let result = save(
        &[clip],
        &out,
        SaveOptions {
            exact: true,
            separate: false,
            height: 1080,
            high: true,
        },
        &cancel,
        |p| {
            history.borrow_mut().push(p);
            if p > 2 {
                cancel.store(true, Ordering::Relaxed)
            }
        },
    );
    eprintln!("active cancel {history:?} = {result:?}");
    assert_eq!(result.unwrap_err(), "Kayıt iptal edildi.");
    assert!(!out.exists());
    assert!(!fs::read_dir(&dir).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".klipra")
    }));
    fs::remove_dir_all(dir).unwrap();
}

fn fixture(path: &Path, size: &str, audio: bool) -> Clip {
    let mut ff = Command::new(tool("ffmpeg.exe"));
    ff.args([
        "-nostdin",
        "-n",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("testsrc2=s={size}:r=25:d=3"),
    ]);
    if audio {
        ff.args([
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=550:duration=3",
            "-c:a",
            "aac",
        ]);
    }
    assert!(
        ff.args(["-c:v", "libx264", "-g", "25", "-sc_threshold", "0"])
            .arg(path)
            .status()
            .unwrap()
            .success()
    );
    Clip {
        path: path.to_owned(),
        start: 0.,
        end: 1.,
    }
}

fn decode(path: &Path, at: &str, args: &[&str]) -> Vec<u8> {
    let out = Command::new(tool("ffmpeg.exe"))
        .args(["-nostdin", "-v", "error", "-xerror", "-ss", at, "-i"])
        .arg(path)
        .args(args)
        .arg("-")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.stdout.is_empty());
    out.stdout
}

#[test]
fn joined_expansion_preserves_timeline() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("timeline-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let src = fixture(&dir.join("source.mp4"), "320x180", true);
    let clip = |start, end| Clip {
        start,
        end,
        ..src.clone()
    };
    let parts = [clip(0.2, 1.4), clip(1.4, 2.6)];
    let joined = dir.join("joined.mp4");
    let now = std::time::Instant::now();
    let result = export(&parts, &joined, false, false).unwrap();
    let ms = now.elapsed().as_millis();
    let raw = ["-an", "-pix_fmt", "gray", "-f", "rawvideo"];
    let frames = decode(&joined, "0", &raw);
    let duration = probe(&joined).unwrap().duration;
    eprintln!(
        "adjacent: {ms} ms, duration {duration:.6}, {} frames",
        frames.len() / (320 * 180)
    );
    assert_eq!(frames.len(), 320 * 180 * 75);
    assert!(frames == decode(&src.path, "0", &raw));
    assert!((duration - 3.).abs() < 0.04);
    assert!(result.changed);
    assert_eq!(result.selections, vec![0..2]);
    assert_eq!(result.ranges.len(), 1);
    assert_eq!((result.ranges[0].start, result.ranges[0].end), (0., 3.));
    let split = export(&parts, &dir.join("split.mp4"), false, true).unwrap();
    assert_eq!(split.selections, vec![0..1, 1..2]);
    assert_eq!(split.paths.len(), 2);
    assert!((split.duration - 4.).abs() < 0.05);
    let cases = [
        (
            "one-gop",
            vec![clip(0.1, 0.2), clip(0.4, 0.7)],
            vec![0..2],
            1.,
        ),
        (
            "chain",
            vec![clip(0.1, 0.2), clip(0.3, 1.1), clip(1.7, 2.4)],
            vec![0..3],
            3.,
        ),
        (
            "repeat",
            vec![clip(0., 1.), clip(0., 1.)],
            vec![0..1, 1..2],
            2.,
        ),
        (
            "overlap",
            vec![clip(0.1, 1.4), clip(1.2, 2.8)],
            vec![0..1, 1..2],
            4.,
        ),
        (
            "reverse",
            vec![clip(1.4, 2.6), clip(0.2, 1.4)],
            vec![0..1, 1..2],
            4.,
        ),
    ];
    for (name, edits, groups, seconds) in cases {
        let out = dir.join(format!("{name}.mp4"));
        let r = export(&edits, &out, false, false).unwrap();
        assert_eq!(r.selections, groups, "{name}");
        assert!(r.ranges.iter().all(|c| c.end > c.start));
        assert!(
            (r.duration - seconds).abs() < 0.05,
            "{name}: {}",
            r.duration
        );
        eprintln!("{name}: {:?} {:.6}s", r.selections, r.duration);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn synthetic_media() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("Medya 'Örnek' {}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let a = fixture(&dir.join("a.mp4"), "320x180", true);
    let b = fixture(&dir.join("b.mp4"), "180x240", false);
    let input = fs::read(&a.path).unwrap();
    let key = Clip {
        start: 1.,
        end: 2.,
        ..a.clone()
    };
    let mid = Clip {
        start: 0.32,
        end: 1.6,
        ..a.clone()
    };
    let one = std::slice::from_ref(&a);
    let out = dir.join("copy.mp4");
    assert!(export(one, &a.path, false, false).is_err());
    use std::sync::atomic::AtomicBool;
    let cancel = AtomicBool::new(false);
    let plan = export(
        &[
            mid.clone(),
            key.clone(),
            Clip {
                start: 2.22,
                end: 2.9,
                ..a.clone()
            },
        ],
        &dir.join("check.mp4"),
        false,
        true,
    )
    .unwrap();
    assert_eq!(
        plan.ranges
            .iter()
            .map(|c| (c.start, c.end))
            .collect::<Vec<_>>(),
        vec![(0., 2.), (1., 2.), (2., 3.)]
    );
    let expanded = dir.join("expanded.mp4");
    export(std::slice::from_ref(&mid), &expanded, false, false).unwrap();
    assert!((probe(&expanded).unwrap().duration - 2.).abs() < 0.04);
    let precise = dir.join("precise.mp4");
    export(std::slice::from_ref(&mid), &precise, true, false).unwrap();
    assert!((probe(&precise).unwrap().duration - 1.28).abs() < 0.04);
    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        save(
            one,
            &out,
            SaveOptions {
                exact: false,
                separate: false,
                height: 0,
                high: true
            },
            &cancel,
            |_| {}
        )
        .is_err()
    );
    assert!(export(&[a.clone(), b.clone()], &out, false, false).is_err());
    assert!(
        export(
            &[Clip {
                end: f64::NAN,
                ..a.clone()
            }],
            &out,
            true,
            false
        )
        .is_err()
    );
    assert!(!out.exists());
    export(one, &out, false, false).unwrap();
    assert!(export(one, &out, true, false).is_err());
    export(&[a.clone(), key], &dir.join("join.mp4"), false, false).unwrap();
    let digest = ["-an", "-t", "2", "-f", "md5"];
    assert_eq!(
        decode(&a.path, "0", &digest),
        decode(&dir.join("join.mp4"), "0", &digest)
    );
    let joined = dir.join("mixed.mp4");
    export(&[mid.clone(), b.clone()], &joined, true, false).unwrap();
    let m = probe(&joined).unwrap();
    assert_eq!((m.width, m.height, m.audio), (320, 240, true));
    assert!((m.duration - 2.28).abs() < 0.1);
    let pcm = ["-vn", "-t", "0.2", "-f", "s16le"];
    assert!(decode(&joined, "0.5", &pcm).iter().any(|b| *b != 0));
    assert!(decode(&joined, "1.7", &pcm).iter().all(|b| *b == 0));
    for (time, x, y) in [("0.5", 160, 10), ("1.7", 10, 120)] {
        let frame = decode(
            &joined,
            time,
            &["-frames:v", "1", "-pix_fmt", "gray", "-f", "rawvideo"],
        );
        assert!(frame[y * 320 + x] < 8);
        assert!(frame[120 * 320 + 160] > 15);
    }
    let split = export(&[mid, b], &dir.join("split.mp4"), true, true).unwrap();
    assert_eq!(split.paths.len(), 2);
    for (p, n) in split.paths.iter().zip([(320, 180), (180, 240)]) {
        let m = probe(p).unwrap();
        assert_eq!((m.width, m.height), n);
    }
    assert_eq!(input, fs::read(&a.path).unwrap());
    assert!(!fs::read_dir(&dir).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".klipra")
    }));
    fs::remove_dir_all(dir).unwrap();
}
