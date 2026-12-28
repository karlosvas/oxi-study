use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, NaiveDate, Timelike};
use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::classes;
use crate::cloud;
use crate::exercise::{Answer, Exercise};
use crate::rng::Rng;
use crate::store::{Exam, Mode, Store};
use crate::study::{self, Grade, TestItem};
use crate::style::{self, MODES, PENS};
use crate::subject::{self, Block, Lesson, Question, Subject};
use crate::sync::{self, Role};
use crate::tutor;
use crate::typeset::{Face, Look, Typesetter, esc};
use crate::ui::*;

const PRACTICE_LEN: usize = 10;
const SKILL_LEN: usize = 8;
const TEST_LEN: usize = 10;
const EXAM_LEN: usize = 20;
const DAILY_GOAL: i32 = 15;
const MAX_RETRIES: usize = 3;
const MAX_INPUT: usize = 14;
const SUBJECT_KEY: &str = "subject";
const CLOUD_EVERY: Duration = Duration::from_secs(90);
const CLOUD_RETRY: Duration = Duration::from_secs(60);
const SOLUTION_RULE: &str = "#line(length: 100%, stroke: 0.5pt + rule)";

const PRAISE: [&str; 6] = ["¡Exacto!", "¡Muy bien!", "¡Perfecto!", "¡Eso es!", "¡Bravo!", "¡Genial!"];
const NUDGE: [&str; 4] = ["Casi…", "Uy, no era", "No pasa nada", "A la próxima"];

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

struct Item {
    key: String,
    name: String,
    topic: u8,
    seed: u64,
    ex: Exercise,
    hints: Vec<String>,
    hints_used: usize,
}

enum Kind {
    Practice { topics: Vec<u8>, focus: u8, skills: Vec<&'static str>, label: String },
    Test { topic: u8, items: Vec<TestItem>, answers: Vec<Option<usize>>, manual: bool },
    Cards { topic: u8, queue: Vec<&'static str>, requeued: HashMap<&'static str, u32>, grades: [u32; 3] },
}

#[derive(Default, Clone)]
struct Shown {
    statement: String,
    options: Vec<String>,
    hint: String,
    solution: String,
    summary: String,
    front: String,
    back: String,
    ai: String,
}

struct Session {
    kind: Kind,
    index: usize,
    total: usize,
    phase: i32,
    item: Option<Item>,
    inputs: Vec<String>,
    active: usize,
    bits: Vec<bool>,
    selected: Option<usize>,
    results: Vec<(String, bool)>,
    last_skill: Option<String>,
    retry: Vec<String>,
    retries: usize,
    summary_topic: u8,
    mastery_before: f64,
    shown: Shown,
}

impl Session {
    fn new(kind: Kind, total: usize, summary_topic: u8, mastery_before: f64) -> Session {
        Session {
            kind,
            index: 0,
            total,
            phase: 0,
            item: None,
            inputs: Vec::new(),
            active: 0,
            bits: Vec::new(),
            selected: None,
            results: Vec::new(),
            last_skill: None,
            retry: Vec::new(),
            retries: 0,
            summary_topic,
            mastery_before,
            shown: Shown::default(),
        }
    }
}

struct Reader {
    key: &'static str,
    chosen: Vec<i32>,
}

struct State {
    store: Store,
    subject: &'static Subject,
    today: NaiveDate,
    rng: Rng,
    session: Option<Session>,
    reader: Option<Reader>,
    page_topic: u8,
    mode: usize,
    pen: usize,
    bursts: i32,
    shakes: i32,
    ts: Typesetter,
    session_w: f32,
    reader_w: f32,
    role: Option<Role>,
    db: Option<PathBuf>,
    cloud_user: Option<String>,
    cloud_busy: bool,
    cloud_dirty: Cell<bool>,
    cloud_due: Instant,
    cloud_hold: Instant,
    classes: Option<Rc<RefCell<classes::view::Room>>>,
}

impl State {
    fn history(&self) -> HashMap<String, Vec<f64>> {
        self.store.history().unwrap_or_else(|e| {
            log::error!("no se pudo leer el historial: {e}");
            HashMap::new()
        })
    }

    fn read(&self) -> HashSet<String> {
        self.store.read_lessons().unwrap_or_default()
    }

    fn seen(&self) -> Vec<u8> {
        self.subject.seen_topics(self.today)
    }

    fn record(&self, key: &str, seed: u64, ok: bool, hinted: bool, mode: Mode) {
        if let Err(e) = self.store.add_attempt(self.today, key, seed, ok, hinted, mode) {
            log::error!("no se pudo guardar el intento: {e}");
        }
        self.saved();
    }

    fn saved(&self) {
        self.cloud_dirty.set(true);
        if let Some(Role::Phone(dir)) = &self.role {
            sync::publish(&self.store, dir);
        }
    }

    fn receive(&self) -> bool {
        match &self.role {
            Some(Role::Phone(dir)) => sync::receive(&self.store, dir).is_some(),
            _ => false,
        }
    }

    fn setting(&self, key: &str) -> Option<String> {
        self.store.setting(key).unwrap_or_else(|e| {
            log::error!("no se pudo leer {key}: {e}");
            None
        })
    }

    fn palette(&self) -> ([u8; 4], [u8; 4], [u8; 4], [u8; 4]) {
        let m = &MODES[self.mode.min(MODES.len() - 1)];
        let p = &PENS[self.pen.min(PENS.len() - 1)];
        (m.text, m.line, if m.dark { p.dark } else { p.light }, m.on_accent)
    }

    fn look(&self, width: f32, size: f32) -> Look {
        let (text, line, accent, _) = self.palette();
        Look::new(width, size, text, line).accent(accent)
    }

    fn rich(&self, markup: &str, width: f32, size: f32) -> Rich {
        self.rich_with(markup, self.look(width, size))
    }

    fn rich_with(&self, markup: &str, look: Look) -> Rich {
        if markup.trim().is_empty() || look.width <= 1.0 {
            return Rich { img: Image::default(), h: 0.0 };
        }
        let result = self.ts.render(markup, &look).or_else(|_| self.ts.render(&esc(markup), &look));
        match result {
            Ok(r) => Rich { img: Image::load_from_svg_data(r.svg.as_bytes()).unwrap_or_default(), h: r.height },
            Err(e) => {
                log::error!("typst: {e}");
                Rich { img: Image::default(), h: 0.0 }
            }
        }
    }

    fn code(&self, topic: u8) -> String {
        if topic == 0 { "Examen".into() } else { self.subject.topic(topic).code.into() }
    }
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn strings(v: &[String]) -> ModelRc<SharedString> {
    model(v.iter().map(SharedString::from).collect())
}

fn decimal(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

fn percent(m: f64) -> i32 {
    (m * 100.0).round() as i32
}

fn rgba(c: style::Rgb) -> Color {
    Color::from_argb_u8(c[3], c[0], c[1], c[2])
}

pub fn plain(markup: &str) -> String {
    markup.replace("dots.c", "…").replace(" times ", " × ").replace("->", "→").replace(['$', '*', '_', '\\'], "")
}

fn label_text(markup: &str) -> String {
    const GREEK: [(&str, &str); 10] = [
        ("epsilon", "ε"),
        ("lambda", "λ"),
        ("alpha", "α"),
        ("omega", "ω"),
        ("Omega", "Ω"),
        ("theta", "θ"),
        ("Phi", "Φ"),
        ("phi", "φ"),
        ("tau", "τ"),
        ("rho", "ρ"),
    ];
    let mut out = markup.replace('"', "");
    for (name, sym) in GREEK {
        out = out.replace(name, sym);
    }
    plain(&out)
}

fn pretty_input(raw: &str) -> String {
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    match raw.split_once("·10^") {
        None => raw.to_string(),
        Some((m, e)) => {
            let exp: String = e
                .chars()
                .map(|c| match c {
                    '−' | '-' => '⁻',
                    d => d.to_digit(10).map(|i| SUP[i as usize]).unwrap_or(d),
                })
                .collect();
            format!("{m}·10{}", if exp.is_empty() { "ⁿ".into() } else { exp })
        }
    }
}

pub fn run(store: Store, role: Option<Role>) -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let mut st = State {
        store,
        subject: subject::subjects()[0],
        today: today(),
        rng: Rng::new(seed),
        session: None,
        reader: None,
        page_topic: 1,
        mode: 0,
        pen: 0,
        bursts: 0,
        shakes: 0,
        ts: Typesetter::new(),
        session_w: 384.0,
        reader_w: 388.0,
        role,
        db: None,
        cloud_user: None,
        cloud_busy: false,
        cloud_dirty: Cell::new(false),
        cloud_due: Instant::now(),
        cloud_hold: Instant::now(),
        classes: None,
    };
    st.db = st.store.path();
    st.cloud_user = cloud::user(&st.store);
    st.subject = subject::by_key(st.setting(SUBJECT_KEY).as_deref().unwrap_or("amd"));
    st.mode = style::index_of(MODES, st.setting(style::MODE_KEY).as_deref(), |m| m.key);
    st.pen = style::index_of(PENS, st.setting(style::PEN_KEY).as_deref(), |p| p.key);
    st.page_topic = st.subject.topics[0].n;
    st.receive();
    st.saved();
    ui.global::<Study>().set_can_sync(matches!(st.role, Some(Role::Pc(_))));
    ui.global::<Study>().set_cloud_user(st.cloud_user.clone().unwrap_or_default().into());
    if st.cloud_user.is_some() {
        ui.global::<Study>().set_cloud_status("Pendiente de sincronizar".into());
    }
    apply_style(&ui, &st);
    refresh_home(&ui, &st);
    let state = Rc::new(RefCell::new(st));

    let inbox = Timer::default();
    if matches!(state.borrow().role, Some(Role::Phone(_))) {
        inbox.start(TimerMode::Repeated, Duration::from_secs(3), {
            let ui = ui.as_weak();
            let state = state.clone();
            move || {
                let Some(ui) = ui.upgrade() else { return };
                let Ok(st) = state.try_borrow() else { return };
                if st.receive() {
                    refresh_home(&ui, &st);
                }
            }
        });
    }

    bind(&ui, &state);
    let db = state.borrow().db.clone();
    let folder = db.as_deref().and_then(std::path::Path::parent).unwrap_or(std::path::Path::new(".")).join(classes::library::FOLDER);
    let room = match db.map_or_else(Store::open_in_memory, |p| Store::open(&p)) {
        Ok(store) => Some(classes::view::bind(&ui, store, folder, seed, state.borrow().subject.key)),
        Err(e) => {
            log::error!("no se pudieron abrir las clases: {e}");
            None
        }
    };
    state.borrow_mut().classes = room.clone();

    let cloud_timer = Timer::default();
    cloud_timer.start(TimerMode::Repeated, Duration::from_secs(5), {
        let ui = ui.as_weak();
        let state = state.clone();
        move || {
            let Some(ui) = ui.upgrade() else { return };
            let Ok(mut st) = state.try_borrow_mut() else { return };
            let now = Instant::now();
            if (st.cloud_dirty.get() && now >= st.cloud_hold) || now >= st.cloud_due {
                cloud_sync(&ui, &mut st);
            }
        }
    });

    let clock = Timer::default();
    clock.start(TimerMode::Repeated, Duration::from_secs(30), {
        let ui = ui.as_weak();
        let state = state.clone();
        move || {
            let Some(ui) = ui.upgrade() else { return };
            let now = today();
            let mut st = state.borrow_mut();
            if now != st.today {
                st.today = now;
                if st.session.is_none() {
                    refresh_home(&ui, &st);
                }
            }
        }
    });

    start_motion_after_first_frame(&ui);
    #[cfg(not(target_os = "android"))]
    ui.window().set_maximized(true);
    let result = ui.run();
    if let Some(room) = room {
        room.borrow_mut().save_position();
    }
    result
}

fn bind(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let s = ui.global::<Study>();

    macro_rules! handler {
        ($method:ident, |$ui:ident, $st:ident $(, $arg:ident : $t:ty)*| $body:block) => {{
            let weak = ui.as_weak();
            let state = state.clone();
            s.$method(move |$($arg: $t),*| {
                let Some($ui) = weak.upgrade() else { return };
                let mut guard = state.borrow_mut();
                let $st: &mut State = &mut guard;
                $body
            });
        }};
    }

    handler!(on_layout, |ui, st, session_w: f32, reader_w: f32| {
        if session_w > 1.0 && (session_w - st.session_w).abs() > 0.5 {
            st.session_w = session_w;
            if st.session.is_some() {
                paint_session(&ui, st);
            }
        }
        if reader_w > 1.0 && (reader_w - st.reader_w).abs() > 0.5 {
            st.reader_w = reader_w;
            if st.reader.is_some() {
                paint_reader(&ui, st);
            }
        }
    });
    handler!(on_open_topic, |ui, st, n: i32| {
        st.page_topic = n as u8;
        fill_page(&ui, st);
        ui.global::<Study>().set_page_open(true);
    });
    handler!(on_open_lesson, |ui, st, key: SharedString| {
        open_lesson(&ui, st, &key);
    });
    handler!(on_answer_check, |ui, st, block: i32, option: i32| {
        let Some(r) = st.reader.as_mut() else { return };
        let Some(slot) = r.chosen.get_mut(block as usize) else { return };
        if *slot >= 0 {
            return;
        }
        *slot = option;
        let blocks = ui.global::<Study>().get_reader_blocks();
        if let Some(mut b) = blocks.row_data(block as usize) {
            b.chosen = option;
            blocks.set_row_data(block as usize, b);
        }
    });
    handler!(on_finish_lesson, |ui, st| {
        let Some(r) = st.reader.as_ref() else { return };
        if let Err(e) = st.store.mark_read(r.key, st.today) {
            log::error!("no se pudo marcar la lección: {e}");
        }
        st.saved();
        ui.global::<Study>().set_reader_read(true);
        fill_page(&ui, st);
        refresh_home(&ui, st);
    });
    handler!(on_go_next_lesson, |ui, st| {
        let Some(r) = st.reader.as_ref() else { return };
        if let Some(next) = st.subject.next_lesson(r.key) {
            open_lesson(&ui, st, next.key);
        }
    });
    handler!(on_practice_lesson, |ui, st| {
        let Some(r) = st.reader.as_ref() else { return };
        let Some(l) = st.subject.lesson(r.key) else { return };
        ui.global::<Study>().set_reader_open(false);
        if l.skills.is_empty() {
            start_test(&ui, st, l.topic);
            return;
        }
        let kind = Kind::Practice { topics: vec![l.topic], focus: l.topic, skills: l.skills.to_vec(), label: format!("Práctica · {}", plain(l.title)) };
        start_session(&ui, st, kind, PRACTICE_LEN, l.topic);
    });
    handler!(on_start_practice, |ui, st, topic: i32| {
        let topic = topic as u8;
        let (topics, focus, label) = if topic == 0 {
            (st.seen(), st.subject.current_topic(st.today), "Práctica del día".to_string())
        } else {
            (vec![topic], topic, format!("Práctica · {} {}", st.code(topic), st.subject.topic(topic).name))
        };
        if !topics.iter().any(|t| st.subject.skills_of(*t).next().is_some()) {
            start_test(&ui, st, topic);
            return;
        }
        start_session(&ui, st, Kind::Practice { topics, focus, skills: Vec::new(), label }, PRACTICE_LEN, focus);
    });
    handler!(on_start_skill, |ui, st, key: SharedString| {
        if let Some(t) = st.subject.concept_topic(&key) {
            start_test(&ui, st, t);
            return;
        }
        let Some(skill) = st.subject.skill(&key) else { return };
        let kind = Kind::Practice { topics: vec![skill.topic], focus: skill.topic, skills: vec![skill.key], label: skill.name.to_string() };
        start_session(&ui, st, kind, SKILL_LEN, skill.topic);
    });
    handler!(on_start_test, |ui, st, topic: i32| {
        start_test(&ui, st, topic as u8);
    });
    handler!(on_start_manual, |ui, st, topic: i32| {
        start_manual(&ui, st, topic as u8);
    });
    handler!(on_start_cards, |ui, st, topic: i32| {
        start_cards(&ui, st, topic as u8);
    });
    handler!(on_open_method, |ui, st| {
        let key = st.session.as_ref().and_then(|s| s.item.as_ref()).map(|i| i.key.clone());
        let Some(key) = key else { return };
        let lesson = match st.subject.concept_topic(&key) {
            Some(t) => st.subject.lessons_of(t).next(),
            None => st.subject.lesson_for_skill(&key),
        };
        if let Some(l) = lesson {
            open_lesson(&ui, st, l.key);
        }
    });
    handler!(on_ask_ai, |ui, st| {
        let Some(sess) = st.session.as_ref() else { return };
        if sess.phase != 1 || sess.shown.ai.is_empty() {
            return;
        }
        let opened = tutor::ask(&sess.shown.ai);
        if let Err(e) = &opened {
            log::error!("no se pudo abrir Claude: {e}");
        }
        ui.global::<Study>().set_ai_state(if opened.is_ok() { 1 } else { 3 });
    });
    handler!(on_sync_phone, |ui, st| {
        let Some(Role::Pc(db)) = &st.role else { return };
        let db = db.clone();
        let s = ui.global::<Study>();
        s.set_sync_busy(true);
        s.set_sync_status("".into());
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let (ok, msg) = match sync::with_phone(&db) {
                Ok(m) if m.received + m.sent == 0 => (true, "Ya estaba todo sincronizado.".to_string()),
                Ok(m) => (true, format!("Hecho: {} del móvil y {} al móvil.", m.received, m.sent)),
                Err(e) => (false, e),
            };
            let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Study>().invoke_sync_done(ok, msg.into()));
        });
    });
    handler!(on_sync_done, |ui, st, ok: bool, msg: SharedString| {
        let s = ui.global::<Study>();
        s.set_sync_busy(false);
        s.set_sync_ok(ok);
        s.set_sync_status(msg);
        if ok && st.session.is_none() {
            refresh_home(&ui, st);
        }
    });
    handler!(on_login, |ui, st, user: SharedString, password: SharedString| {
        let s = ui.global::<Study>();
        let Some(db) = st.db.clone() else {
            s.set_login_error("Esta copia de la app no guarda datos.".into());
            return;
        };
        s.set_login_busy(true);
        s.set_login_error("".into());
        let weak = ui.as_weak();
        let (user, password) = (user.to_string(), password.to_string());
        std::thread::spawn(move || {
            let result = Store::open(&db).map_err(cloud::Error::from).and_then(|store| {
                let name = cloud::login(&store, &user, &password)?;
                let note = match cloud::sync(&store) {
                    Ok(m) if m.received > 0 => format!("Recibidos {} registros de tu cuenta", m.received),
                    Ok(_) => synced_at(),
                    Err(e) => e.message(),
                };
                Ok((name, note))
            });
            let (ok, a, b) = match result {
                Ok((name, note)) => (true, name, note),
                Err(e) => (false, String::new(), e.message()),
            };
            let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Study>().invoke_login_done(ok, a.into(), b.into()));
        });
    });
    handler!(on_login_done, |ui, st, ok: bool, user: SharedString, msg: SharedString| {
        let s = ui.global::<Study>();
        s.set_login_busy(false);
        if !ok {
            s.set_login_error(msg);
            return;
        }
        st.cloud_user = Some(user.to_string());
        st.cloud_due = Instant::now() + CLOUD_EVERY;
        st.cloud_dirty.set(false);
        s.set_cloud_user(user);
        s.set_cloud_ok(true);
        s.set_cloud_status(msg);
        s.set_account_open(false);
        cloud_refresh(&ui, st);
    });
    handler!(on_logout, |ui, st| {
        st.cloud_user = None;
        let s = ui.global::<Study>();
        s.set_cloud_user("".into());
        s.set_cloud_status("".into());
        let Some(db) = st.db.clone() else { return };
        std::thread::spawn(move || match Store::open(&db) {
            Ok(store) => cloud::logout(&store),
            Err(e) => log::error!("no se pudo cerrar la sesión: {e}"),
        });
    });
    handler!(on_cloud_sync, |ui, st| {
        cloud_sync(&ui, st);
    });
    handler!(on_cloud_done, |ui, st, ok: bool, expired: bool, msg: SharedString, received: i32| {
        st.cloud_busy = false;
        let s = ui.global::<Study>();
        s.set_cloud_busy(false);
        s.set_cloud_ok(ok);
        let now = Instant::now();
        if ok {
            st.cloud_due = now + CLOUD_EVERY;
            s.set_cloud_status(synced_at().into());
        } else {
            st.cloud_due = now + CLOUD_RETRY;
            st.cloud_hold = now + CLOUD_RETRY;
            s.set_cloud_status(msg);
        }
        if expired {
            st.cloud_user = None;
            s.set_cloud_user("".into());
            s.set_login_error("La sesión se ha cerrado. Vuelve a entrar.".into());
        }
        if received > 0 {
            cloud_refresh(&ui, st);
        }
    });
    handler!(on_key, |ui, st, k: SharedString| {
        let Some(sess) = st.session.as_mut() else { return };
        if sess.phase != 0 || sess.inputs.is_empty() {
            return;
        }
        let n = sess.inputs.len();
        let cur = &mut sess.inputs[sess.active];
        let has_digit = cur.chars().any(|c| c.is_ascii_digit());
        match k.as_str() {
            "del" => {
                if cur.ends_with("·10^") {
                    cur.truncate(cur.len() - "·10^".len());
                } else {
                    cur.pop();
                }
            }
            "next" => sess.active = (sess.active + 1) % n,
            "prev" => sess.active = (sess.active + n - 1) % n,
            "-" => {
                if cur.ends_with('^') {
                    cur.push('−');
                } else if let Some(rest) = cur.strip_prefix('−') {
                    *cur = rest.to_string();
                } else {
                    cur.insert(0, '−');
                }
            }
            "exp" => {
                if has_digit && !cur.contains("·10^") {
                    cur.push_str("·10^");
                }
            }
            "/" => {
                if !cur.contains('/') && !cur.contains(',') && has_digit {
                    cur.push('/');
                }
            }
            "," => {
                if !cur.contains('/') && !cur.contains(',') && !cur.contains('^') {
                    if !has_digit {
                        cur.push('0');
                    }
                    cur.push(',');
                }
            }
            d if d.len() == 1 && d.chars().all(|c| c.is_ascii_digit()) && cur.chars().count() < MAX_INPUT => {
                cur.push_str(d);
            }
            _ => {}
        }
        push_inputs(&ui, sess);
    });
    handler!(on_select_slot, |ui, st, i: i32| {
        let Some(sess) = st.session.as_mut() else { return };
        if (i as usize) < sess.inputs.len() {
            sess.active = i as usize;
            push_inputs(&ui, sess);
        }
    });
    handler!(on_toggle_bit, |ui, st, i: i32| {
        let Some(sess) = st.session.as_mut() else { return };
        if let Some(b) = sess.bits.get_mut(i as usize) {
            *b = !*b;
            ui.global::<Study>().set_bits(model(sess.bits.clone()));
        }
    });
    handler!(on_choose, |ui, st, i: i32| {
        let Some(sess) = st.session.as_mut() else { return };
        if sess.phase == 0 {
            sess.selected = Some(i as usize);
            ui.global::<Study>().set_selected(i);
        }
    });
    handler!(on_check, |ui, st| {
        check(&ui, st, false);
    });
    handler!(on_give_up, |ui, st| {
        check(&ui, st, true);
    });
    handler!(on_use_hint, |ui, st| {
        let Some(sess) = st.session.as_mut() else { return };
        let Some(item) = sess.item.as_mut() else { return };
        if item.hints_used < item.hints.len() {
            item.hints_used += 1;
            sess.shown.hint = item.hints[..item.hints_used].join("\n\n");
            let used = item.hints_used;
            let hint = sess.shown.hint.clone();
            let s = ui.global::<Study>();
            s.set_hints_used(used as i32);
            s.set_hint(st.rich(&hint, st.session_w - 58.0, 14.5));
        }
    });
    handler!(on_next, |ui, st| {
        next(&ui, st);
    });
    handler!(on_close_session, |ui, st| {
        st.session = None;
        ui.global::<Study>().set_session_open(false);
        if ui.global::<Study>().get_page_open() {
            fill_page(&ui, st);
        }
        refresh_home(&ui, st);
    });
    handler!(on_reveal, |ui, st| {
        if st.session.is_some() {
            ui.global::<Study>().set_card_revealed(true);
        }
    });
    handler!(on_grade, |ui, st, g: i32| {
        grade_card(&ui, st, g);
    });
    handler!(on_choose_mode, |ui, st, i: i32| {
        st.mode = (i.max(0) as usize).min(MODES.len() - 1);
        if let Err(e) = st.store.set_setting(style::MODE_KEY, MODES[st.mode].key) {
            log::error!("no se pudo guardar el fondo: {e}");
        }
        restyle(&ui, st);
    });
    handler!(on_choose_pen, |ui, st, i: i32| {
        st.pen = (i.max(0) as usize).min(PENS.len() - 1);
        if let Err(e) = st.store.set_setting(style::PEN_KEY, PENS[st.pen].key) {
            log::error!("no se pudo guardar el color: {e}");
        }
        restyle(&ui, st);
    });
    handler!(on_choose_subject, |ui, st, i: i32| {
        let all = subject::subjects();
        let next = all[(i.max(0) as usize).min(all.len() - 1)];
        if next.key == st.subject.key {
            return;
        }
        st.subject = next;
        st.page_topic = next.topics[0].n;
        st.reader = None;
        if let Err(e) = st.store.set_setting(SUBJECT_KEY, next.key) {
            log::error!("no se pudo guardar la asignatura: {e}");
        }
        let s = ui.global::<Study>();
        s.set_page_open(false);
        s.set_reader_open(false);
        if let Some(room) = &st.classes {
            classes::view::choose_subject(&ui, &mut room.borrow_mut(), next.key);
        }
        refresh_home(&ui, st);
    });
}

fn restyle(ui: &AppWindow, st: &mut State) {
    st.ts.clear();
    apply_style(ui, st);
    if st.session.is_some() {
        paint_session(ui, st);
    }
    if st.reader.is_some() {
        paint_reader(ui, st);
    }
}

fn block_view(st: &State, b: &Block, chosen: i32) -> BlockView {
    let w = st.reader_w;
    let boxed = w - 32.0;
    let empty = || Rich { img: Image::default(), h: 0.0 };
    let (kind, title, body, options, correct) = match b {
        Block::H(t) => (0, st.rich_with(t, st.look(w, 26.0).face(Face::Serif)), empty(), Vec::new(), -1),
        Block::P(t) => (1, empty(), st.rich(t, w, 16.5), Vec::new(), -1),
        Block::Def(a, t) => (2, st.rich(&format!("*{a}*"), boxed - 4.0, 16.0), st.rich(t, boxed - 4.0, 16.0), Vec::new(), -1),
        Block::Math(t) => (3, empty(), st.rich(t, boxed, 16.0), Vec::new(), -1),
        Block::Ex(a, t) => (4, st.rich(&format!("*{a}*"), boxed, 16.0), st.rich(t, boxed, 15.5), Vec::new(), -1),
        Block::Tip(t) => (5, empty(), st.rich(t, boxed, 16.0), Vec::new(), -1),
        Block::Check(q, o, ok, why) => (
            6,
            st.rich(&format!("*{q}*"), boxed, 16.0),
            st.rich(why, boxed, 15.5),
            o.iter().map(|x| st.rich(x, boxed - 56.0, 15.5)).collect(),
            *ok as i32,
        ),
    };
    BlockView { kind, title, body, options: model(options), correct, chosen }
}

fn open_lesson(ui: &AppWindow, st: &mut State, key: &str) {
    let Some(l) = st.subject.lesson(key) else { return };
    st.reader = Some(Reader { key: l.key, chosen: vec![-1; l.blocks.len()] });
    paint_reader(ui, st);
    let s = ui.global::<Study>();
    s.set_reader_scroll_reset(s.get_reader_scroll_reset() + 1);
    s.set_reader_open(true);
}

fn paint_reader(ui: &AppWindow, st: &State) {
    let Some(r) = st.reader.as_ref() else { return };
    let Some(l) = st.subject.lesson(r.key) else { return };
    let read = st.read();
    let s = ui.global::<Study>();
    s.set_reader_code(format!("Tema {}", st.code(l.topic).trim_start_matches('T')).into());
    s.set_reader_title(plain(l.title).into());
    s.set_reader_summary(st.rich_with(&format!("_{}_", l.summary), st.look(st.reader_w, 20.0).face(Face::Serif)));
    s.set_reader_minutes(l.minutes() as i32);
    s.set_reader_blocks(model(l.blocks.iter().zip(&r.chosen).map(|(b, c)| block_view(st, b, *c)).collect()));
    s.set_reader_read(read.contains(l.key));
    let next = st.subject.next_lesson(l.key);
    s.set_reader_has_next(next.is_some());
    s.set_reader_next(next.map(|n| plain(n.title)).unwrap_or_default().into());
}

fn synced_at() -> String {
    let now = Local::now();
    format!("Sincronizado a las {:02}:{:02}", now.hour(), now.minute())
}

fn cloud_sync(ui: &AppWindow, st: &mut State) {
    if st.cloud_busy || st.cloud_user.is_none() {
        return;
    }
    let Some(db) = st.db.clone() else { return };
    st.cloud_busy = true;
    st.cloud_dirty.set(false);
    ui.global::<Study>().set_cloud_busy(true);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = Store::open(&db).map_err(cloud::Error::from).and_then(|store| cloud::sync(&store));
        let (ok, expired, msg, received) = match result {
            Ok(m) => (true, false, String::new(), m.received as i32),
            Err(e) => (false, e == cloud::Error::Expired, e.message(), 0),
        };
        let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Study>().invoke_cloud_done(ok, expired, msg.into(), received));
    });
}

fn cloud_refresh(ui: &AppWindow, st: &State) {
    if st.session.is_some() {
        return;
    }
    refresh_home(ui, st);
    if ui.global::<Study>().get_page_open() {
        fill_page(ui, st);
    }
}

fn start_session(ui: &AppWindow, st: &mut State, kind: Kind, total: usize, summary_topic: u8) {
    let before = if summary_topic == 0 { 0.0 } else { study::topic_mastery(st.subject, summary_topic, &st.history()) };
    st.session = Some(Session::new(kind, total, summary_topic, before));
    open_session(ui, st);
}

fn start_test(ui: &AppWindow, st: &mut State, topic: u8) {
    let (topics, len): (Vec<u8>, usize) = if topic == 0 { (st.seen(), EXAM_LEN) } else { (vec![topic], TEST_LEN) };
    let items = study::build_test(&mut st.rng, st.subject, &topics, len);
    if items.is_empty() {
        return;
    }
    let total = items.len();
    let answers = vec![None; total];
    st.session = Some(Session::new(Kind::Test { topic, items, answers, manual: false }, total, topic, 0.0));
    open_session(ui, st);
}

fn start_manual(ui: &AppWindow, st: &mut State, topic: u8) {
    let items = study::manual_test(st.subject, topic);
    if items.is_empty() {
        return;
    }
    let total = items.len();
    let answers = vec![None; total];
    st.session = Some(Session::new(Kind::Test { topic, items, answers, manual: true }, total, topic, 0.0));
    open_session(ui, st);
}

fn start_cards(ui: &AppWindow, st: &mut State, topic: u8) {
    let states = st.store.card_states().unwrap_or_default();
    let queue: Vec<&'static str> = if topic == 0 {
        let fresh = st.store.new_cards_on(st.today).unwrap_or(0);
        study::due_cards(st.subject, &states, st.today, &st.seen(), fresh)
    } else {
        let mut due: Vec<&'static str> =
            st.subject.cards_of(topic).filter(|c| states.get(c.key).is_none_or(|s| s.due <= st.today)).map(|c| c.key).collect();
        if due.is_empty() {
            due = st.subject.cards_of(topic).map(|c| c.key).collect();
            st.rng.shuffle(&mut due);
        }
        due
    };
    let total = queue.len();
    st.session = Some(Session::new(Kind::Cards { topic, queue, requeued: HashMap::new(), grades: [0; 3] }, total, topic, 0.0));
    open_session(ui, st);
}

fn open_session(ui: &AppWindow, st: &mut State) {
    let s = ui.global::<Study>();
    s.set_reader_open(false);
    let title = match st.session.as_ref().map(|x| &x.kind) {
        Some(Kind::Practice { label, .. }) => label.clone(),
        Some(Kind::Test { topic, manual: true, .. }) => format!("Test del manual · Tema {}", st.code(*topic).trim_start_matches('T')),
        Some(Kind::Test { topic: 0, .. }) => "Simulacro de examen".into(),
        Some(Kind::Test { topic, .. }) => format!("Test del tema {}", st.code(*topic).trim_start_matches('T')),
        Some(Kind::Cards { topic: 0, .. }) => "Tarjetas de hoy".into(),
        Some(Kind::Cards { topic, .. }) => format!("Tarjetas · {}", st.code(*topic)),
        None => String::new(),
    };
    s.set_title(title.into());
    s.set_summary_great(false);
    let empty_cards = matches!(st.session.as_ref().map(|x| &x.kind), Some(Kind::Cards { queue, .. }) if queue.is_empty());
    if empty_cards {
        if let Some(sess) = st.session.as_mut() {
            sess.phase = 2;
            sess.shown = Shown { summary: "Vuelve mañana o repasa un tema desde el temario.".into(), ..Shown::default() };
        }
        s.set_mode(2);
        s.set_phase(2);
        s.set_index(0);
        s.set_total(0);
        s.set_summary_title("No te quedan tarjetas para hoy".into());
        s.set_summary_grade("✓".into());
        paint_session(ui, st);
        s.set_session_open(true);
        return;
    }
    show_current(ui, st);
    s.set_session_open(true);
}

fn concept_exercise(q: &Question, rng: &mut Rng) -> Exercise {
    let mut order: Vec<usize> = (0..4).collect();
    rng.shuffle(&mut order);
    let opts: Vec<&str> = order.iter().map(|i| q.options[*i]).collect();
    let idx = order.iter().position(|i| *i == q.correct).unwrap_or(0);
    Exercise::choice(q.q, &opts, idx).solution(q.why)
}

fn hints_for(subject: &Subject, skill: &str, ex: &Exercise) -> Vec<String> {
    let mut hints = Vec::new();
    if let Some(c) = subject.method_card(skill) {
        hints.push(format!("*{}*\n\n{}", c.front, c.back));
    }
    if matches!(ex.answer, Answer::Values(_) | Answer::Approx(_)) {
        let parts: Vec<&str> = ex.solution.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect();
        if parts.len() >= 3 {
            hints.push(format!("*Primer paso:* {}", parts[0]));
        }
    }
    hints
}

fn next_practice_item(st: &mut State) -> Option<Item> {
    let history = st.history();
    let seed = st.rng.next_u64();
    let subject = st.subject;
    let sess = st.session.as_mut()?;
    let Kind::Practice { topics, focus, skills, .. } = &sess.kind else { return None };
    let remaining = sess.total - sess.index;
    if !sess.retry.is_empty() && remaining <= sess.retry.len() {
        let key = sess.retry.remove(0);
        if let Some(s) = subject.skill(&key) {
            let ex = (s.generate)(&mut Rng::new(seed));
            let hints = hints_for(subject, &key, &ex);
            return Some(Item { key, name: s.name.into(), topic: s.topic, seed, ex, hints, hints_used: 0 });
        }
    }
    let (topics, focus, skills, last) = (topics.clone(), *focus, skills.clone(), sess.last_skill.clone());
    let no_skills = !topics.iter().any(|t| subject.skills_of(*t).next().is_some());
    if skills.is_empty() && (no_skills || st.rng.chance(0.2)) {
        let pool: Vec<&Question> = subject.questions.iter().filter(|q| topics.contains(&q.topic)).collect();
        if !pool.is_empty() {
            let q = pool[st.rng.below(pool.len())];
            let ex = concept_exercise(q, &mut st.rng);
            return Some(Item { key: subject.concept_key(q.topic), name: "Teoría".into(), topic: q.topic, seed, ex, hints: Vec::new(), hints_used: 0 });
        }
    }
    let s = if skills.is_empty() {
        study::pick_skill(&mut st.rng, subject, &topics, focus, &history, last.as_deref())?
    } else {
        let pool: Vec<&'static str> = skills.iter().copied().filter(|k| Some(*k) != last.as_deref() || skills.len() == 1).collect();
        subject.skill(pool[st.rng.below(pool.len())])?
    };
    let ex = (s.generate)(&mut Rng::new(seed));
    let hints = hints_for(subject, s.key, &ex);
    Some(Item { key: s.key.into(), name: s.name.into(), topic: s.topic, seed, ex, hints, hints_used: 0 })
}

fn paint_session(ui: &AppWindow, st: &State) {
    let Some(sess) = st.session.as_ref() else { return };
    let s = ui.global::<Study>();
    let w = st.session_w;
    let sh = &sess.shown;
    s.set_statement(st.rich(&sh.statement, w, 18.0));
    s.set_options(model(sh.options.iter().map(|o| st.rich(o, w - 76.0, 16.0)).collect()));
    s.set_hint(st.rich(&sh.hint, w - 58.0, 14.5));
    s.set_solution(st.rich(&sh.solution, w - 32.0, 15.0));
    s.set_summary_body(st.rich(&sh.summary, w - 32.0, 15.0));
    let (_, line, accent, on_accent) = st.palette();
    s.set_card_front(st.rich_with(&sh.front, Look::new(w - 48.0, 27.0, on_accent, line).accent(accent).face(Face::Serif).center()));
    s.set_card_back(st.rich(&sh.back, w - 48.0, 17.0));
}

fn show_current(ui: &AppWindow, st: &mut State) {
    let s = ui.global::<Study>();
    if matches!(st.session.as_ref().map(|x| &x.kind), Some(Kind::Practice { .. })) {
        let item = next_practice_item(st);
        let Some(sess) = st.session.as_mut() else { return };
        sess.item = item;
    }
    let subject = st.subject;
    let codes = |t: u8| subject.topic(t).code.to_string();
    let Some(sess) = st.session.as_mut() else { return };
    sess.phase = 0;
    sess.selected = None;
    sess.shown = Shown::default();
    s.set_index(sess.index as i32);
    s.set_total(sess.total as i32);
    s.set_phase(0);
    s.set_selected(-1);
    s.set_answer_index(-1);
    s.set_hints_used(0);
    s.set_hints_total(0);
    s.set_retry_note(false);
    s.set_card_revealed(false);
    s.set_sci(false);
    s.set_ai_state(0);

    match &sess.kind {
        Kind::Practice { .. } => {
            let Some(item) = &sess.item else { return };
            let ex = &item.ex;
            s.set_mode(0);
            s.set_ex_topic(codes(item.topic).into());
            s.set_ex_skill(item.name.to_uppercase().into());
            sess.shown.statement = ex.statement();
            sess.shown.options = ex.options.clone();
            s.set_hints_total(item.hints.len() as i32);
            let n = ex.slots();
            let typed = matches!(ex.answer, Answer::Values(_) | Answer::Approx(_));
            sess.inputs = vec![String::new(); if typed { n } else { 0 }];
            sess.bits = vec![false; if matches!(ex.answer, Answer::Bits(_)) { n } else { 0 }];
            sess.active = 0;
            s.set_kind(match ex.answer {
                Answer::Values(_) | Answer::Approx(_) => 0,
                Answer::Choice(_) => 1,
                Answer::Bits(_) => 2,
            });
            s.set_sci(matches!(ex.answer, Answer::Approx(_)));
            let cols = if !ex.labels.is_empty() {
                n
            } else if ex.cols < n {
                ex.cols
            } else {
                n.min(4)
            };
            s.set_slot_cols(cols.max(1) as i32);
            s.set_slot_labels(strings(&ex.labels.iter().map(|l| label_text(l)).collect::<Vec<_>>()));
            s.set_slot_units(strings(&ex.units));
            s.set_bits(model(sess.bits.clone()));
            push_inputs(ui, sess);
        }
        Kind::Test { items, .. } => {
            let Some(it) = items.get(sess.index) else { return };
            s.set_mode(1);
            s.set_ex_topic(codes(it.topic).into());
            let name = if subject.concept_topic(&it.skill).is_some() {
                "TEORÍA".to_string()
            } else {
                subject.skill(&it.skill).map(|x| x.name.to_uppercase()).unwrap_or_default()
            };
            s.set_ex_skill(name.into());
            sess.shown.statement = it.prompt.clone();
            sess.shown.options = it.options.clone();
            s.set_kind(1);
        }
        Kind::Cards { queue, .. } => {
            let Some(card) = queue.get(sess.index).and_then(|k| subject.card(k)) else { return };
            s.set_mode(2);
            s.set_total(queue.len() as i32);
            s.set_ex_topic(codes(card.topic).into());
            s.set_ex_skill(subject.topic(card.topic).name.to_uppercase().into());
            sess.shown.front = card.front.to_string();
            sess.shown.back = card.back.to_string();
            s.set_kind(1);
        }
    }
    paint_session(ui, st);
}

fn push_inputs(ui: &AppWindow, sess: &Session) {
    let s = ui.global::<Study>();
    s.set_slots(strings(&sess.inputs.iter().map(|v| pretty_input(v)).collect::<Vec<_>>()));
    s.set_active_slot(sess.active as i32);
}

fn check(ui: &AppWindow, st: &mut State, gave_up: bool) {
    let Some(sess) = st.session.as_mut() else { return };
    if sess.phase != 0 {
        return;
    }
    let s = ui.global::<Study>();
    if let Kind::Test { items, answers, .. } = &mut sess.kind {
        let Some(sel) = sess.selected else { return };
        let Some(it) = items.get(sess.index) else { return };
        answers[sess.index] = Some(sel);
        let ok = sel == it.correct;
        let (key, seed) = (it.skill.clone(), it.seed);
        sess.results.push((key.clone(), ok));
        let last = sess.index + 1 >= sess.total;
        if !last {
            sess.index += 1;
        }
        st.record(&key, seed, ok, false, Mode::Test);
        if last {
            finish(ui, st);
        } else {
            show_current(ui, st);
        }
        return;
    }
    let Some(item) = &sess.item else { return };
    let ex = &item.ex;
    let ok = !gave_up
        && match ex.answer {
            Answer::Values(_) | Answer::Approx(_) => ex.check_inputs(&sess.inputs),
            Answer::Bits(_) => ex.check_bits(&sess.bits),
            Answer::Choice(_) => sess.selected.is_some_and(|i| ex.check_choice(i)),
        };
    if !gave_up && !ok {
        let incomplete = match ex.answer {
            Answer::Values(_) | Answer::Approx(_) => sess.inputs.iter().any(|v| v.trim().is_empty() || v.ends_with('^')),
            Answer::Choice(_) => sess.selected.is_none(),
            Answer::Bits(_) => false,
        };
        if incomplete {
            return;
        }
    }
    let expected = ex.answer_text();
    let verdict = if ok {
        format!("*Respuesta:* {expected}")
    } else if gave_up {
        format!("*Respuesta correcta:* {expected}")
    } else {
        let yours = match ex.answer {
            Answer::Values(_) | Answer::Approx(_) => ex.input_text(&sess.inputs),
            Answer::Choice(_) => sess.selected.and_then(|i| ex.options.get(i).cloned()).unwrap_or_default(),
            Answer::Bits(_) => crate::exercise::values_text(
                &sess.bits.iter().map(|b| crate::frac::Frac::int(i64::from(*b))).collect::<Vec<_>>(),
                &[],
                ex.cols,
            ),
        };
        format!("*Tu respuesta:* {yours}\\\n*Respuesta correcta:* {expected}")
    };
    let hinted = item.hints_used > 0;
    let (key, seed, name) = (item.key.clone(), item.seed, item.name.clone());
    let answer_index = if let Answer::Choice(c) = ex.answer { c as i32 } else { -1 };
    sess.shown.solution = format!("{verdict}\n\n{SOLUTION_RULE}\n\n{}", ex.solution);
    if !ok {
        let topic = st.subject.topic(item.topic);
        sess.shown.ai = tutor::prompt(
            st.subject.name,
            &format!("{} {}", topic.code, topic.name),
            &item.name,
            &sess.shown.statement,
            &sess.shown.options,
            &sess.shown.solution.replace(SOLUTION_RULE, ""),
        );
    }
    sess.shown.hint = String::new();
    let retry = !ok && st.subject.concept_topic(&key).is_none() && sess.retries < MAX_RETRIES;
    if retry {
        sess.retry.push(key.clone());
        sess.retries += 1;
        sess.total += 1;
    }
    sess.phase = 1;
    sess.results.push((name, ok));
    sess.last_skill = Some(key.clone());
    let total = sess.total;
    let feedback = if ok && hinted {
        "¡Bien, con ayuda!".to_string()
    } else if ok {
        PRAISE[st.rng.below(PRAISE.len())].to_string()
    } else if gave_up {
        "Míralo con calma".to_string()
    } else {
        NUDGE[st.rng.below(NUDGE.len())].to_string()
    };
    st.record(&key, seed, ok, hinted, Mode::Practice);
    if !ok {
        st.shakes += 1;
        s.set_shake(st.shakes);
    }
    s.set_total(total as i32);
    s.set_correct(ok);
    s.set_feedback(feedback.into());
    s.set_retry_note(retry);
    s.set_answer_index(answer_index);
    s.set_ai_prompt(sess_ai(st).into());
    paint_session(ui, st);
    s.set_phase(1);
}

fn sess_ai(st: &State) -> String {
    st.session.as_ref().map(|s| s.shown.ai.clone()).unwrap_or_default()
}

fn next(ui: &AppWindow, st: &mut State) {
    let Some(sess) = st.session.as_mut() else { return };
    match sess.phase {
        1 => {
            if sess.index + 1 >= sess.total {
                finish(ui, st);
            } else {
                sess.index += 1;
                show_current(ui, st);
            }
        }
        2 => {
            let summary = sess.summary_topic;
            let restart = match &sess.kind {
                Kind::Practice { topics, focus, skills, label } => {
                    let total = if skills.len() == 1 { SKILL_LEN } else { PRACTICE_LEN };
                    Some((Kind::Practice { topics: topics.clone(), focus: *focus, skills: skills.clone(), label: label.clone() }, total))
                }
                Kind::Test { topic, manual, .. } => {
                    let (t, m) = (*topic, *manual);
                    if m { start_manual(ui, st, t) } else { start_test(ui, st, t) }
                    None
                }
                Kind::Cards { topic, .. } => {
                    let t = *topic;
                    start_cards(ui, st, t);
                    None
                }
            };
            if let Some((kind, total)) = restart {
                start_session(ui, st, kind, total, summary);
            }
        }
        _ => {}
    }
}

fn grade_card(ui: &AppWindow, st: &mut State, g: i32) {
    let today = st.today;
    let states = st.store.card_states().unwrap_or_default();
    let Some(sess) = st.session.as_mut() else { return };
    let Kind::Cards { queue, requeued, grades, .. } = &mut sess.kind else { return };
    let Some(key) = queue.get(sess.index).copied() else { return };
    let grade = match g {
        0 => Grade::Again,
        2 => Grade::Easy,
        _ => Grade::Good,
    };
    grades[g.clamp(0, 2) as usize] += 1;
    let prev = states.get(key);
    let fresh = prev.is_none();
    let next_state = study::review(prev, grade, today);
    if grade == Grade::Again {
        let n = requeued.entry(key).or_insert(0);
        if *n < 2 {
            *n += 1;
            queue.push(key);
        }
    }
    sess.total = queue.len();
    let done = sess.index + 1 >= queue.len();
    if !done {
        sess.index += 1;
    }
    if let Err(e) = st.store.save_review(today, key, g.clamp(0, 2) as u8, fresh, &next_state) {
        log::error!("no se pudo guardar el repaso: {e}");
    }
    st.saved();
    if done {
        finish(ui, st);
    } else {
        show_current(ui, st);
    }
}

fn finish(ui: &AppWindow, st: &mut State) {
    let s = ui.global::<Study>();
    let today = st.today;
    let history = st.history();
    let subject = st.subject;
    let Some(sess) = st.session.as_mut() else { return };
    sess.phase = 2;
    let great;
    let (title, grade, text) = match &sess.kind {
        Kind::Practice { .. } => {
            let ok = sess.results.iter().filter(|(_, c)| *c).count();
            let n = sess.results.len();
            let g = study::grade_10(ok, n);
            great = g >= 8.0;
            let lines: Vec<String> = sess.results.iter().map(|(name, c)| format!("{} {}", if *c { "✓" } else { "✗" }, esc(name))).collect();
            let mut fails: Vec<&str> = sess.results.iter().filter(|(_, c)| !c).map(|(n, _)| n.as_str()).collect();
            fails.sort();
            fails.dedup();
            let tip = if fails.is_empty() {
                "Todo bien. El dominio de estas habilidades ha subido.".to_string()
            } else {
                format!("*Para repasar:* {}. Abre su lección con el libro de arriba.", esc(&fails.join(", ")))
            };
            let title = match g {
                g if g >= 9.0 => "¡Sesión redonda!",
                g if g >= 7.0 => "¡Muy buen trabajo!",
                g if g >= 5.0 => "Vas por buen camino",
                _ => "Cada fallo te dice qué repasar",
            };
            (format!("{title} · {ok} de {n} bien"), decimal(g), format!("{}\n\n{tip}", lines.join("\\\n")))
        }
        Kind::Test { topic, items, answers, .. } => {
            let ok = items.iter().zip(answers).filter(|(it, a)| **a == Some(it.correct)).count();
            let n = items.len();
            let g = study::grade_10(ok, n);
            great = g >= 8.0;
            let exam = Exam { subject: subject.key.into(), day: today, topic: *topic, correct: ok as u32, total: n as u32 };
            if let Err(e) = st.store.add_exam(&exam) {
                log::error!("no se pudo guardar el simulacro: {e}");
            }
            st.cloud_dirty.set(true);
            if let Some(Role::Phone(dir)) = &st.role {
                sync::publish(&st.store, dir);
            }
            let mut out = Vec::new();
            for (i, (it, a)) in items.iter().zip(answers).enumerate() {
                if *a == Some(it.correct) {
                    continue;
                }
                let yours = a.and_then(|x| it.options.get(x).cloned()).unwrap_or_else(|| "—".into());
                out.push(format!(
                    "*Pregunta {}.* {}\n\n✗ *Tu respuesta:* {yours}\\\n✓ *Correcta:* {}\n\n{}",
                    i + 1,
                    it.prompt,
                    it.options.get(it.correct).cloned().unwrap_or_default(),
                    it.explanation
                ));
            }
            let text = if out.is_empty() {
                "Sin fallos. ¡Así se llega al examen!".to_string()
            } else {
                format!("*Fallos ({})*\n\n{}", out.len(), out.join("\n\n#line(length: 100%, stroke: 0.6pt + rule)\n\n"))
            };
            let title = if g >= 5.0 { "Aprobado" } else { "Todavía no" };
            (format!("{title} · {ok} de {n} bien"), decimal(g), text)
        }
        Kind::Cards { grades, queue, .. } => {
            let unique: HashSet<_> = queue.iter().collect();
            great = true;
            (
                format!("Has repasado {} tarjetas", unique.len()),
                unique.len().to_string(),
                format!(
                    "Otra vez: {} · Bien: {} · Fácil: {}\n\nLas que marcaste bien volverán dentro de unos días; las de «otra vez», mañana.",
                    grades[0], grades[1], grades[2]
                ),
            )
        }
    };
    let topic = sess.summary_topic;
    let after = if topic == 0 { 0.0 } else { study::topic_mastery(subject, topic, &history) };
    sess.shown = Shown { summary: text, ..Shown::default() };
    s.set_summary_topic(if topic == 0 { "".into() } else { format!("TEMA {}", subject.topic(topic).code.trim_start_matches('T')).into() });
    s.set_mastery_before(sess.mastery_before as f32);
    s.set_mastery_after(after as f32);
    s.set_summary_title(title.into());
    s.set_summary_grade(grade.into());
    s.set_summary_great(great);
    s.set_index(sess.total.saturating_sub(1) as i32);
    paint_session(ui, st);
    s.set_phase(2);
    if great {
        st.bursts += 1;
        s.set_burst(st.bursts);
    }
}

fn fill_page(ui: &AppWindow, st: &State) {
    let s = ui.global::<Study>();
    let subject = st.subject;
    let n = st.page_topic;
    let history = st.history();
    let read = st.read();
    let empty = Vec::new();
    let t = subject.topic(n);
    let mut rows: Vec<SkillRow> = subject
        .skills_of(n)
        .map(|sk| {
            let h = history.get(sk.key).unwrap_or(&empty);
            let m = study::mastery(h);
            SkillRow {
                key: sk.key.into(),
                name: sk.name.into(),
                detail: if h.is_empty() { "nuevo".into() } else { format!("{} intentos", h.len()).into() },
                percent: percent(m),
                progress: m as f32,
            }
        })
        .collect();
    if subject.questions_of(n).next().is_some() {
        let ck = subject.concept_key(n);
        let h = history.get(&ck).unwrap_or(&empty);
        let m = study::mastery(h);
        rows.push(SkillRow {
            key: ck.into(),
            name: "Teoría (tipo test)".into(),
            detail: if h.is_empty() { "nuevo".into() } else { format!("{} intentos", h.len()).into() },
            percent: percent(m),
            progress: m as f32,
        });
    }
    let lessons: Vec<LessonRow> = subject.lessons_of(n).map(|l| lesson_row(st, l, &read)).collect();
    let exams: Vec<Exam> = st.store.exams(subject.key).unwrap_or_default().into_iter().filter(|e| e.topic == n).collect();
    let best = exams.iter().map(|e| study::grade_10(e.correct as usize, e.total as usize)).fold(None, |a: Option<f64>, g| Some(a.map_or(g, |a| a.max(g))));
    let best_text = match (best, exams.first()) {
        (Some(b), Some(last)) => {
            format!("Mejor test: {} · último: {}", decimal(b), decimal(study::grade_10(last.correct as usize, last.total as usize)))
        }
        _ if !subject.has_content(n) => "Aún no hay material de este tema".to_string(),
        _ => String::new(),
    };
    let tm = study::topic_mastery(subject, n, &history);
    s.set_page_topic(n as i32);
    s.set_page_code(t.code.into());
    s.set_page_title(t.name.into());
    s.set_page_block(t.block.to_uppercase().into());
    s.set_page_number(t.code.trim_start_matches('T').into());
    s.set_page_percent(percent(tm));
    s.set_page_progress(tm as f32);
    s.set_page_best(best_text.into());
    s.set_page_cards(subject.cards_of(n).count() as i32);
    s.set_page_manual(subject.manual_of(n).count() as i32);
    s.set_page_lessons(model(lessons));
    s.set_page_skills(model(rows));
}

fn lesson_row(st: &State, l: &Lesson, read: &HashSet<String>) -> LessonRow {
    LessonRow {
        key: l.key.into(),
        title: plain(l.title).into(),
        summary: plain(l.summary).into(),
        code: st.code(l.topic).into(),
        minutes: l.minutes() as i32,
        read: read.contains(l.key),
    }
}

fn refresh_home(ui: &AppWindow, st: &State) {
    let s = ui.global::<Study>();
    let subject = st.subject;
    let d = st.today;
    ui.set_date_label(style::short_date(d.weekday().num_days_from_monday(), d.day(), d.month()).into());
    let history = st.history();
    let read = st.read();
    let seen = st.seen();
    let focus = subject.current_topic(d);
    let all = subject::subjects();

    s.set_subjects(model(all.iter().map(|x| SharedString::from(x.name)).collect()));
    s.set_subject_index(all.iter().position(|x| x.key == subject.key).unwrap_or(0) as i32);
    s.set_subject_short(subject.short.into());
    s.set_subject_name(subject.name.to_uppercase().into());
    s.set_greeting(style::greeting(Local::now().hour()).into());
    s.set_week_label(format!("{} · {}", subject.week_label(d), subject.name.to_uppercase()).into());
    s.set_focus(focus as i32);
    if focus == 0 {
        let topics: Vec<u8> = subject.topic_numbers().collect();
        let m = study::subject_mastery(subject, &topics, &history);
        s.set_focus_code("Examen".into());
        s.set_focus_name("Repaso de todo el temario".into());
        s.set_focus_percent(percent(m));
        s.set_focus_progress(m as f32);
    } else {
        let m = study::topic_mastery(subject, focus, &history);
        s.set_focus_code(st.code(focus).into());
        s.set_focus_name(subject.topic(focus).name.into());
        s.set_focus_percent(percent(m));
        s.set_focus_progress(m as f32);
    }

    let topics: Vec<TopicRow> = subject
        .topics
        .iter()
        .map(|t| {
            let m = study::topic_mastery(subject, t.n, &history);
            let ls: Vec<&Lesson> = subject.lessons_of(t.n).collect();
            TopicRow {
                n: t.n as i32,
                code: t.code.into(),
                number: t.code.trim_start_matches('T').into(),
                name: t.name.into(),
                block: t.block.into(),
                percent: percent(m),
                progress: m as f32,
                current: t.n == focus,
                seen: seen.contains(&t.n),
                lessons_done: ls.iter().filter(|l| read.contains(l.key)).count() as i32,
                lessons_total: ls.len() as i32,
            }
        })
        .collect();
    s.set_topics(model(topics));

    let order: Vec<u8> = std::iter::once(focus).filter(|f| *f > 0).chain(seen.iter().copied()).collect();
    let next = order.iter().flat_map(|t| subject.lessons_of(*t)).find(|l| !read.contains(l.key));
    s.set_has_next_lesson(next.is_some());
    if let Some(l) = next {
        s.set_next_lesson(lesson_row(st, l, &read));
    }

    let mut weak: Vec<(f64, WeakRow)> = subject
        .skills
        .iter()
        .filter(|sk| seen.contains(&sk.topic))
        .filter_map(|sk| {
            let h = history.get(sk.key)?;
            let m = study::mastery(h);
            (m < 0.8).then(|| (m, WeakRow { key: sk.key.into(), name: sk.name.into(), code: st.code(sk.topic).into(), percent: percent(m) }))
        })
        .collect();
    weak.sort_by(|a, b| a.0.total_cmp(&b.0));
    s.set_weak(model(weak.into_iter().take(3).map(|(_, w)| w).collect()));

    let (done, ok) = st.store.day_totals(d).unwrap_or((0, 0));
    s.set_today_done(done as i32);
    s.set_today_correct(ok as i32);
    s.set_goal(DAILY_GOAL);
    let days = st.store.active_days().unwrap_or_default();
    s.set_streak(crate::store::streak(&days, d) as i32);

    let states = st.store.card_states().unwrap_or_default();
    let fresh = st.store.new_cards_on(d).unwrap_or(0);
    s.set_cards_due(study::due_cards(subject, &states, d, &seen, fresh).len() as i32);

    let last = st.store.exams(subject.key).unwrap_or_default().into_iter().next();
    s.set_last_exam(
        last.map(|e| {
            format!(
                "ÚLTIMO: {} · {} · {}",
                if e.topic == 0 { "EXAMEN".to_string() } else { format!("TEST {}", st.code(e.topic)) },
                decimal(study::grade_10(e.correct as usize, e.total as usize)),
                style::short_date(e.day.weekday().num_days_from_monday(), e.day.day(), e.day.month()).to_uppercase()
            )
        })
        .unwrap_or_default()
        .into(),
    );

    let deadlines: Vec<DeadlineRow> = subject
        .upcoming(d)
        .into_iter()
        .take(4)
        .map(|(dl, n)| {
            let date = subject::date(dl.date);
            DeadlineRow {
                title: dl.title.into(),
                detail: dl.detail.into(),
                date: style::short_date(date.weekday().num_days_from_monday(), date.day(), date.month()).to_uppercase().into(),
                days: match n {
                    0 => "Hoy".into(),
                    1 => "Mañana".into(),
                    n => format!("en {n} días").into(),
                },
                soon: n <= 7,
            }
        })
        .collect();
    s.set_deadlines(model(deadlines));
}

fn start_motion_after_first_frame(ui: &AppWindow) {
    let start = {
        let ui = ui.as_weak();
        move || {
            let ui = ui.clone();
            Timer::single_shot(Duration::from_millis(80), move || {
                if let Some(ui) = ui.upgrade() {
                    ui.global::<Anim>().set_ready(true);
                }
            });
        }
    };
    let mut pending = Some(start.clone());
    let notifier = ui.window().set_rendering_notifier(move |state, _| {
        if matches!(state, slint::RenderingState::AfterRendering)
            && let Some(start) = pending.take()
        {
            start();
        }
    });
    if notifier.is_err() {
        Timer::single_shot(Duration::from_millis(300), start);
    }
}

fn apply_style(ui: &AppWindow, st: &State) {
    let m = &MODES[st.mode.min(MODES.len() - 1)];
    let p = &PENS[st.pen.min(PENS.len() - 1)];
    let ink = ui.global::<Ink>();
    ink.set_dark(m.dark);
    ink.set_paper(rgba(m.paper));
    ink.set_grid(rgba(m.grid));
    ink.set_surface(rgba(m.surface));
    ink.set_raised(rgba(m.raised));
    ink.set_line(rgba(m.line));
    ink.set_text(rgba(m.text));
    ink.set_soft(rgba(m.soft));
    ink.set_faint(rgba(m.faint));
    ink.set_good(rgba(m.good));
    ink.set_bad(rgba(m.bad));
    ink.set_marker(rgba(m.marker));
    ink.set_shadow(rgba(m.shadow));
    ink.set_scrim(rgba(m.scrim));
    ink.set_on_accent(rgba(m.on_accent));
    ink.set_accent(rgba(if m.dark { p.dark } else { p.light }));
    let s = ui.global::<Study>();
    s.set_modes(model(MODES.iter().map(|m| Swatch { name: m.name.into(), color: rgba(m.paper) }).collect()));
    s.set_mode_index(st.mode as i32);
    s.set_pens(model(PENS.iter().map(|p| Swatch { name: p.name.into(), color: rgba(if m.dark { p.dark } else { p.light }) }).collect()));
    s.set_pen_index(st.pen as i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_display_and_plain_text() {
        assert_eq!(pretty_input("1,5·10^−3"), "1,5·10⁻³");
        assert_eq!(pretty_input("2·10^"), "2·10ⁿ");
        assert_eq!(pretty_input("42"), "42");
        assert_eq!(plain("Sarrus, inversa $2 times 2$"), "Sarrus, inversa 2 × 2");
        assert_eq!(label_text("R_\"eq\""), "Req");
        assert_eq!(label_text("epsilon"), "ε");
        assert_eq!(label_text("Phi"), "Φ");
    }
}
