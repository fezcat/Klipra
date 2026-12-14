//! libmpv-2 software rendering. The context and its callbacks never outlive the DLL.
use libloading::Library;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering},
};

type Ptr = *mut c_void;
type Str = *const c_char;
#[repr(C)]
struct Param(i32, Ptr);
#[repr(C)]
struct Event {
    id: i32,
    error: i32,
    reply: u64,
    data: Ptr,
}

unsafe extern "C" fn wake(p: Ptr) {
    unsafe { &*p.cast::<AtomicBool>() }.store(true, Ordering::Release);
}

pub struct Player {
    path: PathBuf,
    first: Option<Image>,
    started: bool,
    lib: Library,
    handle: Ptr,
    ctx: Ptr,
    dirty: Box<AtomicBool>,
    pending: Option<f64>,
    dragging: bool,
    resume: bool,
    busy: bool,
    seeking: bool,
    loaded: bool,
    size: (u32, u32),
}
macro_rules! api {
    ($s:expr,$name:ident,$($ty:tt)+) => {
        $s.lib.get::<unsafe extern "C" fn $($ty)+>(stringify!($name).as_bytes()).unwrap()
    }
}
fn check(n: i32) -> Result<(), String> {
    if n < 0 {
        Err(format!("Player error ({n})"))
    } else {
        Ok(())
    }
}
impl Player {
    pub fn new(path: &Path, large: bool) -> Result<Self, String> {
        let dll = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name("libmpv-2.dll");
        unsafe {
            let lib = Library::new(dll).map_err(|e| format!("Could not load libmpv-2.dll. {e}"))?;
            let handle = lib
                .get::<unsafe extern "C" fn() -> Ptr>(b"mpv_create")
                .map_err(|e| e.to_string())?();
            if handle.is_null() {
                return Err("Could not start the player.".into());
            }
            let mut s = Self {
                path: path.to_owned(),
                first: None,
                started: false,
                lib,
                handle,
                ctx: null_mut(),
                dirty: Box::new(AtomicBool::new(true)),
                pending: None,
                dragging: false,
                resume: false,
                busy: false,
                seeking: false,
                loaded: false,
                size: (0, 0),
            };
            for (k, v) in [
                ("config", "no"),
                ("idle", "yes"),
                ("keep-open", "yes"),
                ("osc", "no"),
                ("input-default-bindings", "no"),
                ("load-scripts", "no"),
                ("load-unsafe-playlists", "no"),
                ("access-references", "no"),
                ("demuxer-lavf-o", "protocol_whitelist=file"),
                ("ytdl", "no"),
                ("autoload-files", "no"),
                ("vo", "libmpv"),
                ("sws-scaler", "lanczos"),
                // Software rendering already needs CPU pixels. Avoid initializing
                // a new hardware copy pipeline on every small/HD file.
                ("hwdec", if large { "auto-copy" } else { "no" }),
                ("pause", "yes"),
            ] {
                check(api!(s,mpv_set_option_string,(Ptr,Str,Str)->i32)(
                    handle,
                    CString::new(k).unwrap().as_ptr(),
                    CString::new(v).unwrap().as_ptr(),
                ))?;
            }
            check(api!(s,mpv_initialize,(Ptr)->i32)(handle))?;
            let args = [Param(1, c"sw".as_ptr() as Ptr), Param(0, null_mut())];
            check(
                api!(s,mpv_render_context_create,(*mut Ptr,Ptr,*const Param)->i32)(
                    &mut s.ctx,
                    handle,
                    args.as_ptr(),
                ),
            )?;
            api!(
                s,
                mpv_render_context_set_update_callback,
                (Ptr, unsafe extern "C" fn(Ptr), Ptr)
            )(s.ctx, wake, &*s.dirty as *const _ as Ptr);
            Ok(s)
        }
    }
    fn command(&self, args: &[&str], asynchronous: bool) -> Result<(), String> {
        let strings = args
            .iter()
            .map(|a| CString::new(*a))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut argv: Vec<_> = strings.iter().map(|a| a.as_ptr()).collect();
        argv.push(std::ptr::null());
        unsafe {
            check(if asynchronous {
                api!(self,mpv_command_async,(Ptr,u64,*const Str)->i32)(
                    self.handle,
                    if args[0] == "seek" { 1 } else { 2 },
                    argv.as_ptr(),
                )
            } else {
                api!(self,mpv_command,(Ptr,*const Str)->i32)(self.handle, argv.as_ptr())
            })
        }
    }
    pub fn matches(&self, path: &Path) -> bool {
        self.path == path
    }
    pub fn started(&self) -> bool {
        self.started
    }
    pub fn open(&mut self, start: f64) -> Result<(), String> {
        self.command(
            &["loadfile", &self.path.to_string_lossy(), "replace"],
            false,
        )?;
        self.pending = (start > 0.).then_some(start);
        Ok(())
    }
    pub fn activate(&mut self, start: f64) -> Image {
        if self.pos().is_none_or(|t| (t - start).abs() > 0.0001) {
            self.seek(start);
        }
        if start == 0. {
            self.first.clone().unwrap_or_default()
        } else {
            Image::default()
        }
    }
    pub fn pause(&mut self, p: bool) -> Result<(), String> {
        self.dragging = false;
        self.resume = false;
        self.command(&["set", "pause", if p { "yes" } else { "no" }], false)
    }
    pub fn volume(&self, v: i32) -> Result<(), String> {
        self.command(&["set", "volume", &v.to_string()], false)
    }
    pub fn seek(&mut self, t: f64) {
        self.pending = Some(t)
    }
    pub fn scrub(&mut self, active: bool, pos: f64, playing: bool) -> Result<(), String> {
        if self.dragging == active {
            return Ok(());
        }
        if active {
            if playing {
                self.command(&["set", "pause", "yes"], true)?;
            }
            self.resume |= playing;
        } else {
            // Even if the last motion already issued a preview seek, finish
            // with an exact one before allowing audio to resume.
            self.seek(pos);
        }
        self.dragging = active;
        Ok(())
    }
    pub fn unsettled(&self) -> bool {
        self.dragging || self.busy || self.seeking || !self.loaded || self.pending.is_some()
    }
    fn number(&self, k: &CStr) -> Option<f64> {
        let mut n = 0f64;
        unsafe {
            (api!(self,mpv_get_property,(Ptr,Str,i32,*mut f64)->i32)(
                self.handle,
                k.as_ptr(),
                5,
                &mut n,
            ) >= 0)
                .then_some(n)
        }
    }
    pub fn pos(&self) -> Option<f64> {
        if self.unsettled() {
            None
        } else {
            self.number(c"time-pos")
        }
    }
    pub fn paused(&self) -> bool {
        let mut v = 1;
        unsafe {
            api!(self,mpv_get_property,(Ptr,Str,i32,*mut i32)->i32)(
                self.handle,
                c"pause".as_ptr(),
                3,
                &mut v,
            );
        }
        v != 0
    }
    pub fn tick(&mut self, w: u32, h: u32) -> Result<Option<Image>, String> {
        unsafe {
            let mut restarted = false;
            loop {
                let ev = &*api!(self,mpv_wait_event,(Ptr,f64)->*const Event)(self.handle, 0.);
                match ev.id {
                    0 => break,
                    8 => self.loaded = true,
                    // A command reply acknowledges the seek before the target
                    // frame exists. Wait for MPV_EVENT_PLAYBACK_RESTART before
                    // replacing the last displayed image or the timeline time.
                    20 => self.seeking = true,
                    21 => {
                        self.seeking = false;
                        self.started = true;
                        restarted = true;
                    }
                    5 if ev.reply == 1 => {
                        self.busy = false;
                        if ev.error < 0 {
                            self.seeking = false;
                        }
                        check(ev.error)?
                    }
                    5 => check(ev.error)?,
                    7 if !ev.data.is_null() && *ev.data.cast::<i32>() == 4 => {
                        return Err("Could not open the preview.".into());
                    }
                    _ => (),
                }
            }
            // Present the completed frame before starting the newest queued
            // seek. Otherwise a continuous drag can hide every decoded frame.
            let frame = self.render(w, h, restarted)?;
            if self.loaded
                && !self.busy
                && !self.seeking
                && let Some(t) = self.pending.take()
            {
                let mode = if self.dragging {
                    "absolute+keyframes"
                } else {
                    "absolute+exact"
                };
                self.command(&["seek", &format!("{t:.6}"), mode], true)?;
                self.busy = true;
                self.seeking = true;
            }
            Ok(frame)
        }
    }
    fn render(&mut self, w: u32, h: u32, restarted: bool) -> Result<Option<Image>, String> {
        unsafe {
            if !self.loaded
                || (!self.dirty.swap(false, Ordering::AcqRel) && self.size == (w, h) && !restarted)
            {
                return Ok(None);
            }
            let updated = api!(self,mpv_render_context_update,(Ptr)->u64)(self.ctx);
            if updated & 1 == 0 && self.size == (w, h) && !restarted {
                return Ok(None);
            }
            self.size = (w, h);
            let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
            let mut dims = [w as i32, h as i32];
            let mut pitch = w as usize * 4;
            let mut block = 0i32;
            let params = [
                Param(17, dims.as_mut_ptr().cast()),
                Param(18, c"rgb0".as_ptr() as Ptr),
                Param(19, (&mut pitch as *mut usize).cast()),
                Param(20, buf.make_mut_bytes().as_mut_ptr().cast()),
                Param(12, (&mut block as *mut i32).cast()),
                Param(0, null_mut()),
            ];
            check(
                api!(self,mpv_render_context_render,(Ptr,*const Param)->i32)(
                    self.ctx,
                    params.as_ptr(),
                ),
            )?;
            if self.seeking || !self.started || (self.pending.is_some() && !self.dragging) {
                return Ok(None);
            }
            if self.resume && !self.dragging {
                self.resume = false;
                self.command(&["set", "pause", "no"], true)?;
            }
            for px in buf.make_mut_slice() {
                px.a = 255;
            }
            let image = Image::from_rgba8(buf);
            if self.first.as_ref().is_none_or(|f| f.size() != image.size())
                && self.pos().is_some_and(|t| t.abs() < 0.0001)
            {
                self.first = Some(image.clone());
            }
            Ok(Some(image))
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        unsafe {
            if !self.ctx.is_null() {
                api!(self, mpv_render_context_free, (Ptr))(self.ctx)
            }
            api!(self, mpv_terminate_destroy, (Ptr))(self.handle);
        }
    }
}
