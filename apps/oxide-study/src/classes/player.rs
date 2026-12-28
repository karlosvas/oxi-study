//! Video through libmpv, loaded at run time so that the app also starts without it.
//! Frames are drawn by mpv's software renderer into a buffer that Slint shows as an image.
//! That happens in a thread of its own: in the thread of the interface it would hold up everything else.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use libloading::Library;
use slint::{Rgba8Pixel, SharedPixelBuffer};

type Handle = *mut c_void;

#[repr(C)]
struct Param {
    kind: c_int,
    data: *mut c_void,
}

#[repr(C)]
struct Event {
    id: c_int,
    error: c_int,
    reply: u64,
    data: *mut c_void,
}

const EVENT_NONE: c_int = 0;
const EVENT_END_FILE: c_int = 7;
const EVENT_RESTART: c_int = 21;
/// `mpv_event_end_file` starts with the reason and the error.
const REASON_ERROR: c_int = 4;
const PATIENCE: Duration = Duration::from_secs(4);

const FORMAT_FLAG: c_int = 3;
const FORMAT_DOUBLE: c_int = 5;
const PARAM_API: c_int = 1;
const PARAM_BLOCK: c_int = 12;
const PARAM_SW_SIZE: c_int = 17;
const PARAM_SW_FORMAT: c_int = 18;
const PARAM_SW_STRIDE: c_int = 19;
const PARAM_SW_POINTER: c_int = 20;
const UPDATE_FRAME: u64 = 1;

#[cfg(target_os = "linux")]
const NAMES: &[&str] = &["libmpv.so.2", "libmpv.so"];
#[cfg(target_os = "macos")]
const NAMES: &[&str] = &["libmpv.2.dylib", "/opt/homebrew/lib/libmpv.2.dylib", "/usr/local/lib/libmpv.2.dylib"];
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const NAMES: &[&str] = &["libmpv-2.dll", "mpv-2.dll"];

struct Api {
    create: unsafe extern "C" fn() -> Handle,
    initialize: unsafe extern "C" fn(Handle) -> c_int,
    destroy: unsafe extern "C" fn(Handle),
    set_option: unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> c_int,
    command: unsafe extern "C" fn(Handle, *const *const c_char) -> c_int,
    set_property: unsafe extern "C" fn(Handle, *const c_char, c_int, *mut c_void) -> c_int,
    get_property: unsafe extern "C" fn(Handle, *const c_char, c_int, *mut c_void) -> c_int,
    wait_event: unsafe extern "C" fn(Handle, f64) -> *mut Event,
    error: unsafe extern "C" fn(c_int) -> *const c_char,
    render_create: unsafe extern "C" fn(*mut Handle, Handle, *mut Param) -> c_int,
    render_on_update: unsafe extern "C" fn(Handle, Option<unsafe extern "C" fn(*mut c_void)>, *mut c_void),
    render_update: unsafe extern "C" fn(Handle) -> u64,
    render: unsafe extern "C" fn(Handle, *mut Param) -> c_int,
    render_free: unsafe extern "C" fn(Handle),
    _library: Library,
}

impl Api {
    fn load() -> Option<Api> {
        // SAFETY: the signatures are those of client.h and render.h, which are stable within libmpv 2.
        unsafe {
            let library = NAMES.iter().find_map(|n| Library::new(n).ok())?;
            macro_rules! f {
                ($name:literal) => {
                    *library.get($name).ok()?
                };
            }
            Some(Api {
                create: f!(b"mpv_create\0"),
                initialize: f!(b"mpv_initialize\0"),
                destroy: f!(b"mpv_terminate_destroy\0"),
                set_option: f!(b"mpv_set_option_string\0"),
                command: f!(b"mpv_command\0"),
                set_property: f!(b"mpv_set_property\0"),
                get_property: f!(b"mpv_get_property\0"),
                wait_event: f!(b"mpv_wait_event\0"),
                error: f!(b"mpv_error_string\0"),
                render_create: f!(b"mpv_render_context_create\0"),
                render_on_update: f!(b"mpv_render_context_set_update_callback\0"),
                render_update: f!(b"mpv_render_context_update\0"),
                render: f!(b"mpv_render_context_render\0"),
                render_free: f!(b"mpv_render_context_free\0"),
                _library: library,
            })
        }
    }

    fn check(&self, code: c_int) -> Result<(), String> {
        if code >= 0 {
            return Ok(());
        }
        // SAFETY: mpv_error_string always returns a static string.
        Err(unsafe { CStr::from_ptr((self.error)(code)) }.to_string_lossy().into_owned())
    }
}

type Frame = SharedPixelBuffer<Rgba8Pixel>;

#[derive(Default)]
struct Job {
    size: (u32, u32),
    woken: bool,
    quit: bool,
    done: Option<Frame>,
}

/// What the interface and the drawing thread share.
#[derive(Default)]
struct Screen {
    job: Mutex<Job>,
    wake: Condvar,
}

impl Screen {
    fn job(&self) -> MutexGuard<'_, Job> {
        self.job.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, f: impl FnOnce(&mut Job)) {
        f(&mut self.job());
        self.wake.notify_one();
    }
}

/// The latest frame, for whoever shows it.
#[derive(Clone)]
pub struct Frames(Arc<Screen>);

impl Frames {
    pub fn take(&self) -> Option<Frame> {
        self.0.job().done.take()
    }
}

/// mpv calls it from its threads, and there it is not allowed to call mpv.
unsafe extern "C" fn on_update(screen: *mut c_void) {
    // SAFETY: the callback is removed before the player lets go of the screen.
    unsafe { &*screen.cast::<Screen>() }.change(|j| j.woken = true);
}

struct Render(Handle);
// SAFETY: a render context can be used from any thread, one at a time.
unsafe impl Send for Render {}

/// Used from the interface thread only.
pub struct Player {
    api: Arc<Api>,
    mpv: Handle,
    render: Handle,
    screen: Arc<Screen>,
    thread: Option<JoinHandle<()>>,
    /// Since when a jump or a new file is on its way.
    jump: Option<Instant>,
}

impl Player {
    /// `ready` is called from another thread when there is a frame and the last one has been taken.
    pub fn new(ready: impl Fn(Frames) + Send + 'static) -> Result<Player, String> {
        let api = Api::load().map(Arc::new).ok_or("Para ver el vídeo hace falta mpv. Instálalo y vuelve a abrir la app.")?;
        // SAFETY: plain use of the client API; `Player` frees both handles in `drop`.
        unsafe {
            let mpv = (api.create)();
            if mpv.is_null() {
                return Err("No se pudo iniciar mpv.".into());
            }
            let mut p = Player { api, mpv, render: ptr::null_mut(), screen: Arc::default(), thread: None, jump: None };
            let audio = if std::env::var_os("OXIDE_STUDY_MUTE").is_some() { "null" } else { "" };
            for (k, v) in [
                ("vo", "libmpv"),
                ("ao", audio),
                ("config", "no"),
                ("terminal", "no"),
                ("ytdl", "no"),
                ("load-scripts", "no"),
                ("idle", "yes"),
                ("pause", "yes"),
                ("keep-open", "yes"),
                ("hr-seek", "yes"),
                ("sid", "no"),
                ("osd-level", "0"),
                ("audio-client-name", "oxide-study"),
            ] {
                let (k, v) = (cstring(k), cstring(v));
                (p.api.set_option)(p.mpv, k.as_ptr(), v.as_ptr());
            }
            p.api.check((p.api.initialize)(p.mpv))?;
            let kind = cstring("sw");
            let mut params = [Param { kind: PARAM_API, data: kind.as_ptr() as *mut c_void }, Param { kind: 0, data: ptr::null_mut() }];
            p.api.check((p.api.render_create)(&mut p.render, p.mpv, params.as_mut_ptr()))?;
            (p.api.render_on_update)(p.render, Some(on_update), Arc::as_ptr(&p.screen).cast_mut().cast());
            let (api, render, screen) = (p.api.clone(), Render(p.render), p.screen.clone());
            let thread = std::thread::Builder::new().name("video".into()).spawn(move || draw(&api, render, &screen, ready));
            p.thread = Some(thread.map_err(|e| e.to_string())?);
            Ok(p)
        }
    }

    fn command(&self, args: &[&str]) {
        let args: Vec<CString> = args.iter().map(|a| cstring(a)).collect();
        let mut list: Vec<*const c_char> = args.iter().map(|a| a.as_ptr()).collect();
        list.push(ptr::null());
        // SAFETY: a null-terminated list of strings that outlives the call.
        if let Err(e) = self.api.check(unsafe { (self.api.command)(self.mpv, list.as_ptr()) }) {
            log::warn!("mpv {:?}: {e}", args.first());
        }
    }

    fn set_number(&self, name: &str, mut v: f64) {
        let name = cstring(name);
        // SAFETY: the format matches the type of `v`.
        unsafe { (self.api.set_property)(self.mpv, name.as_ptr(), FORMAT_DOUBLE, (&raw mut v).cast()) };
    }

    fn number(&self, name: &str) -> Option<f64> {
        let name = cstring(name);
        let mut v = 0.0f64;
        // SAFETY: the format matches the type of `v`.
        let code = unsafe { (self.api.get_property)(self.mpv, name.as_ptr(), FORMAT_DOUBLE, (&raw mut v).cast()) };
        (code >= 0).then_some(v)
    }

    fn flag(&self, name: &str) -> Option<bool> {
        let name = cstring(name);
        let mut v: c_int = 0;
        // SAFETY: the format matches the type of `v`.
        let code = unsafe { (self.api.get_property)(self.mpv, name.as_ptr(), FORMAT_FLAG, (&raw mut v).cast()) };
        (code >= 0).then_some(v != 0)
    }

    /// Reads what mpv has to say. Returns the error if the file cannot be played.
    pub fn poll(&mut self) -> Option<String> {
        let mut failed = None;
        loop {
            // SAFETY: the event is valid until the next call.
            let (id, data) = unsafe {
                let e = &*(self.api.wait_event)(self.mpv, 0.0);
                (e.id, e.data.cast::<c_int>())
            };
            match id {
                EVENT_NONE => return failed,
                EVENT_RESTART => self.jump = None,
                EVENT_END_FILE if !data.is_null() => {
                    // SAFETY: the data of this event starts with two integers.
                    let (reason, code) = unsafe { (*data, *data.add(1)) };
                    if reason == REASON_ERROR {
                        failed = self.api.check(code).err();
                    }
                }
                _ => {}
            }
        }
    }

    pub fn open(&mut self, path: &str, at: f64) {
        self.pause(true);
        self.poll();
        self.screen.job().done = None;
        self.jump = Some(Instant::now());
        self.command(&["loadfile", path, "replace", "-1", &format!("start={at:.3}")]);
    }

    pub fn stop(&self) {
        self.command(&["stop"]);
        self.screen.job().done = None;
    }

    pub fn pause(&self, on: bool) {
        let name = cstring("pause");
        let mut v = c_int::from(on);
        // SAFETY: the format matches the type of `v`.
        unsafe { (self.api.set_property)(self.mpv, name.as_ptr(), FORMAT_FLAG, (&raw mut v).cast()) };
    }

    pub fn seek(&mut self, t: f64) {
        self.poll();
        self.jump = Some(Instant::now());
        self.command(&["seek", &format!("{t:.3}"), "absolute+exact"]);
    }

    pub fn speed(&self, v: f64) {
        self.set_number("speed", v);
    }

    pub fn volume(&self, v: f64) {
        self.set_number("volume", v);
    }

    /// `None` while a file is opening or a jump is on its way: the time of before is not worth reading.
    pub fn time(&self) -> Option<f64> {
        if self.jump.is_some_and(|j| j.elapsed() < PATIENCE) { None } else { self.number("time-pos") }
    }

    pub fn duration(&self) -> Option<f64> {
        self.number("duration").filter(|d| *d > 0.0)
    }

    pub fn ended(&self) -> bool {
        self.flag("eof-reached").unwrap_or(false)
    }

    /// In real pixels.
    pub fn resize(&self, width: u32, height: u32) {
        // A row that is a multiple of 64 bytes is the fast path of mpv.
        let size = ((width / 16 * 16).clamp(16, 7680), height.clamp(16, 4320));
        if self.screen.job().size != size {
            self.screen.change(|j| j.size = size);
        }
    }

    pub fn frames(&self) -> Frames {
        Frames(self.screen.clone())
    }
}

fn draw(api: &Api, render: Render, screen: &Arc<Screen>, ready: impl Fn(Frames)) {
    let mut drawn = (0, 0);
    loop {
        let size = {
            let mut job = screen.wake.wait_while(screen.job(), |j| !j.quit && !j.woken && j.size == drawn).unwrap_or_else(PoisonError::into_inner);
            if job.quit {
                return;
            }
            job.woken = false;
            job.size
        };
        // SAFETY: the player waits for this thread before freeing `render`.
        let fresh = unsafe { (api.render_update)(render.0) } & UPDATE_FRAME != 0;
        if size == (0, 0) || (!fresh && size == drawn) {
            continue;
        }
        drawn = size;
        let Some(frame) = paint(api, &render, size) else { continue };
        if screen.job().done.replace(frame).is_none() {
            ready(Frames(screen.clone()));
        }
    }
}

fn paint(api: &Api, render: &Render, (w, h): (u32, u32)) -> Option<Frame> {
    let mut buffer = Frame::new(w, h);
    let bytes = buffer.make_mut_bytes();
    let mut size = [w as c_int, h as c_int];
    let mut stride = w as usize * 4;
    let mut block: c_int = 0;
    let format = cstring("rgb0");
    let mut params = [
        Param { kind: PARAM_BLOCK, data: (&raw mut block).cast() },
        Param { kind: PARAM_SW_SIZE, data: size.as_mut_ptr().cast() },
        Param { kind: PARAM_SW_FORMAT, data: format.as_ptr() as *mut c_void },
        Param { kind: PARAM_SW_STRIDE, data: (&raw mut stride).cast() },
        Param { kind: PARAM_SW_POINTER, data: bytes.as_mut_ptr().cast() },
        Param { kind: 0, data: ptr::null_mut() },
    ];
    // SAFETY: the buffer has `h` rows of `stride` bytes and every parameter outlives the call.
    let code = unsafe { (api.render)(render.0, params.as_mut_ptr()) };
    if let Err(e) = api.check(code) {
        log::warn!("mpv no pudo pintar: {e}");
        return None;
    }
    // The fourth byte comes with garbage.
    bytes.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    Some(buffer)
}

impl Drop for Player {
    fn drop(&mut self) {
        // SAFETY: the render context has to go before the player.
        unsafe {
            if !self.render.is_null() {
                (self.api.render_on_update)(self.render, None, ptr::null_mut());
                self.screen.change(|j| j.quit = true);
                if let Some(t) = self.thread.take() {
                    let _ = t.join();
                }
                (self.api.render_free)(self.render);
            }
            (self.api.destroy)(self.mpv);
        }
    }
}

fn cstring(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}
