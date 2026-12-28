use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Clipboard, Key, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{LogicalPosition, PhysicalSize, Rgb8Pixel};

const FRAME: Duration = Duration::from_millis(16);

struct Shots {
    window: Rc<MinimalSoftwareWindow>,
    clock: Cell<Duration>,
    script: String,
    out: PathBuf,
    clipboard: RefCell<String>,
}

impl Platform for Shots {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> Duration {
        self.clock.get()
    }

    fn set_clipboard_text(&self, text: &str, _: Clipboard) {
        *self.clipboard.borrow_mut() = text.into();
    }

    fn clipboard_text(&self, _: Clipboard) -> Option<String> {
        Some(self.clipboard.borrow().clone())
    }

    fn run_event_loop(&self) -> Result<(), slint::PlatformError> {
        let mut scale = 1.0f32;
        for line in self.script.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (cmd, rest) = line.split_once(' ').unwrap_or((line, ""));
            let n: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            match cmd {
                "size" => self.resize(n[0], n[1], scale),
                "scale" => {
                    scale = n[0];
                    self.window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
                }
                "wait" => self.wait(n[0] as u64),
                // The video runs on the real clock.
                "real" => {
                    let end = std::time::Instant::now() + Duration::from_millis(n[0] as u64);
                    while std::time::Instant::now() < end {
                        std::thread::sleep(FRAME);
                        self.wait(16);
                    }
                }
                "copy" => *self.clipboard.borrow_mut() = std::fs::read_to_string(rest).expect("no se pudo leer el archivo"),
                "paste" => std::fs::write(rest, self.clipboard.borrow().as_str()).expect("no se pudo escribir el archivo"),
                "click" => self.click(n[0], n[1]),
                "drag" => self.drag(n[0], n[1], n[2], n[3]),
                "type" => {
                    for ch in rest.chars() {
                        self.key(ch.to_string().into());
                    }
                    self.wait(100);
                }
                "key" => {
                    let k = match rest {
                        "enter" => Key::Return,
                        "down" => Key::DownArrow,
                        "up" => Key::UpArrow,
                        "pagedown" => Key::PageDown,
                        "space" => Key::Space,
                        _ => Key::Escape,
                    };
                    self.key(k.into());
                    self.wait(100);
                }
                "shot" => self.shot(rest),
                _ => eprintln!("orden desconocida: {line}"),
            }
        }
        Ok(())
    }
}

impl Shots {
    fn resize(&self, w: f32, h: f32, scale: f32) {
        self.window.set_size(PhysicalSize::new((w * scale) as u32, (h * scale) as u32));
        self.wait(50);
    }

    fn wait(&self, ms: u64) {
        let end = self.clock.get() + Duration::from_millis(ms);
        while self.clock.get() < end {
            self.clock.set(self.clock.get() + FRAME);
            slint::platform::update_timers_and_animations();
        }
    }

    fn pointer(&self, event: WindowEvent) {
        self.window.dispatch_event(event);
        slint::platform::update_timers_and_animations();
    }

    fn click(&self, x: f32, y: f32) {
        let position = LogicalPosition::new(x, y);
        self.pointer(WindowEvent::PointerMoved { position });
        self.pointer(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
        self.wait(80);
        self.pointer(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
        self.wait(120);
    }

    fn drag(&self, x: f32, y: f32, dx: f32, dy: f32) {
        let at = |t: f32| LogicalPosition::new(x + dx * t, y + dy * t);
        self.pointer(WindowEvent::PointerMoved { position: at(0.0) });
        self.pointer(WindowEvent::PointerPressed { position: at(0.0), button: PointerEventButton::Left });
        for i in 1..=12 {
            self.wait(16);
            self.pointer(WindowEvent::PointerMoved { position: at(i as f32 / 12.0) });
        }
        self.pointer(WindowEvent::PointerReleased { position: at(1.0), button: PointerEventButton::Left });
        self.wait(120);
    }

    fn key(&self, text: slint::SharedString) {
        self.window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        self.window.dispatch_event(WindowEvent::KeyReleased { text });
        slint::platform::update_timers_and_animations();
    }

    fn shot(&self, name: &str) {
        let size = self.window.size();
        let (w, h) = (size.width as usize, size.height as usize);
        let mut buffer = vec![Rgb8Pixel::default(); w * h];
        self.window.request_redraw();
        self.window.draw_if_needed(|r| {
            r.render(&mut buffer, w);
        });
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        ppm.extend(buffer.iter().flat_map(|p| [p.r, p.g, p.b]));
        let path = self.out.join(format!("{name}.ppm"));
        std::fs::write(&path, ppm).expect("no se pudo escribir la captura");
        eprintln!("captura: {}", path.display());
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let script = std::fs::read_to_string(args.next().ok_or("falta el guion")?)?;
    let out = PathBuf::from(args.next().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out)?;

    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    window.set_size(PhysicalSize::new(420, 933));
    slint::platform::set_platform(Box::new(Shots { window, clock: Cell::new(Duration::ZERO), script, out, clipboard: RefCell::default() }))
        .map_err(|e| format!("{e:?}"))?;

    let data = std::env::var_os("SHOTS_DATA").map(PathBuf::from);
    let store = match &data {
        Some(dir) => oxide_study::open_store(dir)?,
        None => oxide_study::Store::open_in_memory()?,
    };
    if data.is_none() && std::env::var_os("SHOTS_EMPTY").is_none() {
        let today = oxide_study::today();
        let mut rng = oxide_study::rng::Rng::new(3);
        let subject = std::env::var("SHOTS_SUBJECT").unwrap_or_else(|_| "amd".into());
        store.set_setting("subject", &subject)?;
        let skills = if subject == "ffi" { oxide_study::ffi::skills::SKILLS } else { oxide_study::amd::SKILLS };
        for (i, s) in skills.iter().filter(|s| s.topic <= 3).enumerate() {
            for k in 0..(3 + i % 5) {
                let day = today - chrono::Days::new((k % 3) as u64);
                store.add_attempt(day, s.key, 0, rng.chance(0.35 + 0.1 * (i % 6) as f64), false, oxide_study::store::Mode::Practice)?;
            }
        }
        for key in ["t1.props", "t1.equiv", "f0.vectors", "f1.coulomb"] {
            store.mark_read(key, today)?;
        }
    }
    if let Ok(user) = std::env::var("SHOTS_CLOUD") {
        store.set_setting("cloud_token", "-")?;
        store.set_setting(oxide_study::cloud::USER, &user)?;
    }
    oxide_study::run(store, None)?;
    Ok(())
}
