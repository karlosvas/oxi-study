//! Drives the «Mis clases» page: `Classes` in `ui/clases.slint`.

// The section is only on the desktop, where there is a video player.
#![cfg_attr(target_os = "android", allow(dead_code, unused))]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use slint::{Color, ComponentHandle, Image, ModelRc, SharedString, Timer, TimerMode, VecModel};

use super::playhead::{Move, Playhead, Rules, end_of};
use super::subs::Cue;
use super::{Outline, fold, library, markup, mmss, prompt, subs};
use crate::rng::Rng;
use crate::store::{ClassRow, Store};
use crate::tutor;
use crate::typeset::{Face, Look, Typesetter};
use crate::ui::*;

#[cfg(not(target_os = "android"))]
use super::player::{Frames, Player};

const SPEEDS: [f64; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];
/// How often the time is looked at. Frames come on their own.
const TICK: Duration = Duration::from_millis(40);
const SAVE_EVERY: Duration = Duration::from_secs(5);
const MAX_FOUND: usize = 40;

struct Class {
    row: ClassRow,
    outline: Option<Outline>,
    cues: Vec<Cue>,
}

/// A question on screen, with its options shuffled.
#[derive(Clone)]
struct Asked {
    class: usize,
    chapter: usize,
    order: Vec<usize>,
    chosen: Option<usize>,
}

struct Review {
    queue: Vec<(usize, usize)>,
    next: usize,
    right: usize,
    now: Option<Asked>,
}

pub struct Room {
    store: Store,
    folder: PathBuf,
    ts: Typesetter,
    rng: Rng,
    /// Only its classes are shown.
    subject: &'static str,
    #[cfg(not(target_os = "android"))]
    player: Option<Player>,
    list: Vec<Class>,
    answers: HashMap<(String, String), bool>,
    asked: HashSet<(String, usize)>,
    now: usize,
    head: Playhead,
    question: Option<Asked>,
    review: Option<Review>,
    playing: bool,
    at: f64,
    speed: usize,
    skip: bool,
    ask: bool,
    captions: bool,
    volume: f64,
    widths: (f32, f32, f32),
    remaking: bool,
    saved: Instant,
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue())
}

fn rgba(c: Color) -> [u8; 4] {
    [c.red(), c.green(), c.blue(), c.alpha()]
}

impl Room {
    fn new(store: Store, folder: PathBuf, seed: u64, subject: &'static str) -> Room {
        let get = |k: &str| store.setting(&format!("classes.{k}")).ok().flatten();
        let speed = get("speed").and_then(|s| s.parse().ok()).filter(|s| *s < SPEEDS.len()).unwrap_or(2);
        let volume = get("volume").and_then(|s| s.parse().ok()).unwrap_or(100.0);
        let (skip, ask, captions) = (get("skip").as_deref() != Some("0"), get("ask").as_deref() != Some("0"), get("captions").as_deref() == Some("1"));
        let mut room = Room {
            folder,
            ts: Typesetter::new(),
            rng: Rng::new(seed),
            subject,
            #[cfg(not(target_os = "android"))]
            player: None,
            list: Vec::new(),
            answers: HashMap::new(),
            asked: HashSet::new(),
            now: 0,
            head: Playhead::new(&Outline::default(), 0.0),
            question: None,
            review: None,
            playing: false,
            at: 0.0,
            speed,
            skip,
            ask,
            captions,
            volume,
            widths: (900.0, 560.0, 440.0),
            remaking: false,
            saved: Instant::now(),
            store,
        };
        room.reload();
        room.find_last();
        room
    }

    /// Goes to the class of the subject that was open last.
    fn find_last(&mut self) {
        let get = |k: &str| self.store.setting(k).ok().flatten();
        let last = get(&format!("classes.last.{}", self.subject)).or_else(|| get("classes.last"));
        self.now = self.list.iter().position(|c| Some(&c.row.id) == last.as_ref()).unwrap_or(0);
        // Closing the app without opening the page saves this second again.
        self.at = self.class().map_or(0.0, |c| c.row.position);
    }

    fn reload(&mut self) {
        let rows = self.store.classes().unwrap_or_else(|e| {
            log::error!("no se pudieron leer las clases: {e}");
            Vec::new()
        });
        self.list = rows
            .into_iter()
            .filter(|row| row.subject == self.subject)
            .map(|row| Class {
                outline: (!row.outline.is_empty()).then(|| super::parse(&row.outline).inspect_err(|e| log::error!("{}: {e}", row.id)).ok()).flatten(),
                cues: if row.cues.is_empty() { Vec::new() } else { subs::parse(&row.cues).unwrap_or_default() },
                row,
            })
            .collect();
        self.answers = self.store.class_answers().unwrap_or_default();
        self.now = self.now.min(self.list.len().saturating_sub(1));
        self.review = None;
    }

    fn remember(&self, key: &str, value: &str) {
        if let Err(e) = self.store.set_setting(&format!("classes.{key}"), value) {
            log::error!("no se pudo guardar {key}: {e}");
        }
    }

    fn class(&self) -> Option<&Class> {
        self.list.get(self.now)
    }

    fn outline(&self) -> Option<&Outline> {
        self.class()?.outline.as_ref()
    }

    fn answer(&self, class: usize, chapter: usize) -> Option<bool> {
        let c = &self.list[class];
        let title = &c.outline.as_ref()?.chapters.get(chapter)?.title;
        self.answers.get(&(c.row.id.clone(), title.clone())).copied()
    }

    fn save_answer(&mut self, class: usize, chapter: usize, right: bool) {
        let c = &self.list[class];
        let Some(ch) = c.outline.as_ref().and_then(|o| o.chapters.get(chapter)) else { return };
        if let Err(e) = self.store.answer_class(&c.row.id, &ch.title, right) {
            log::error!("no se pudo guardar la respuesta: {e}");
        }
        self.answers.insert((c.row.id.clone(), ch.title.clone()), right);
    }

    pub fn save_position(&mut self) {
        self.saved = Instant::now();
        let at = self.at;
        let Some(c) = self.list.get_mut(self.now) else { return };
        if (c.row.position - at).abs() < 0.01 {
            return;
        }
        c.row.position = at;
        if let Err(e) = self.store.set_class_position(&c.row.id, at) {
            log::error!("no se pudo guardar el minuto: {e}");
        }
    }

    fn shuffled(&mut self, class: usize, chapter: usize) -> Option<Asked> {
        let n = self.list.get(class)?.outline.as_ref()?.chapters.get(chapter)?.question.as_ref()?.options.len();
        let mut order: Vec<usize> = (0..n).collect();
        self.rng.shuffle(&mut order);
        Some(Asked { class, chapter, order, chosen: None })
    }

    fn duration(&self) -> f64 {
        if let Some(o) = self.outline() {
            return o.end;
        }
        #[cfg(not(target_os = "android"))]
        if let Some(d) = self.player.as_ref().and_then(Player::duration) {
            return d;
        }
        self.class().and_then(|c| c.cues.last()).map_or(1.0, |c| c.end)
    }
}

/// Colors of the page, read from the interface.
struct Paint<'a> {
    room: &'a Room,
    chalk: Color,
    high: Color,
    soft: Color,
    orange: Color,
    ink: Color,
    back: Color,
    good: Color,
}

impl<'a> Paint<'a> {
    fn new(ui: &AppWindow, room: &'a Room) -> Paint<'a> {
        let s = ui.global::<Slate>();
        Paint { room, chalk: s.get_chalk(), high: s.get_high(), soft: s.get_soft(), orange: s.get_orange(), ink: s.get_ink(), back: s.get_back(), good: s.get_good() }
    }

    fn look(&self, width: f32, size: f32, color: Color) -> Look {
        Look::new(width, size, rgba(color), rgba(self.high)).accent(rgba(self.orange)).face(Face::Plex)
    }

    /// `before` is Typst that goes first; the rest is the HTML of the class.
    fn html(&self, before: &str, html: &str, look: Look) -> Rich {
        let none = Rich { img: Image::default(), h: 0.0 };
        if html.trim().is_empty() || look.width <= 1.0 {
            return none;
        }
        let soft = hex(self.soft);
        let ts = &self.room.ts;
        let render = |valid: &dyn Fn(&str) -> bool| ts.render(&markup::to_typst(before, html, &soft, valid), &look);
        let done = render(&|_| true).or_else(|_| render(&|f| ts.check(f).is_ok())).or_else(|_| ts.render(&crate::typeset::esc(&markup::plain(html)), &look));
        match done {
            Ok(r) => Rich { img: Image::load_from_svg_data(r.svg.as_bytes()).unwrap_or_default(), h: r.height },
            Err(e) => {
                log::error!("typst: {e}");
                none
            }
        }
    }

    fn question(&self, asked: Option<&Asked>, width: f32) -> QuestionView {
        let q = asked.and_then(|a| {
            let q = self.room.list.get(a.class)?.outline.as_ref()?.chapters.get(a.chapter)?.question.as_ref()?;
            Some((a, q))
        });
        let Some((a, q)) = q else { return QuestionView::default() };
        let options = a.order.iter().map(|n| {
            let mark = match a.chosen {
                Some(_) if *n == 0 => 1,
                Some(c) if c == *n => 2,
                _ => 0,
            };
            let look = self.look(width - 32.0, 17.0, if mark == 0 { self.chalk } else { self.back });
            OptionRow { text: self.html("", &q.options[*n], look), mark }
        });
        let options = model(options.collect());
        let look = self.look(width, 17.0, self.chalk);
        let result = match a.chosen {
            None => Rich::default(),
            Some(0) => {
                let before = format!("#text(fill: rgb(\"{}\"), weight: \"bold\")[Correcto.] ", hex(self.good));
                self.html(&before, if q.why.is_empty() { "&nbsp;" } else { &q.why }, look)
            }
            Some(n) => {
                let why = if q.explanation.is_empty() { format!("<p>{}</p>", q.why) } else { q.explanation.clone() };
                let html = format!("<p><b>Por qué no es «{}»</b><br>{}</p><p><b>Por qué es «{}»</b></p>{why}", q.options[n], q.wrong[n - 1], q.options[0]);
                self.html("", &html, self.look(width - 40.0, 17.0, self.chalk))
            }
        };
        let heading = self.look(width, 20.0, self.chalk).face(Face::Bricolage);
        QuestionView { shown: true, text: self.html("#set text(weight: 600);", &q.text, heading), options, done: a.chosen.is_some(), right: a.chosen == Some(0), result }
    }
}

fn paint_tabs(ui: &AppWindow, room: &Room) {
    let c = ui.global::<Classes>();
    let (mut done, mut all) = (0, 0);
    let tabs = room.list.iter().enumerate().map(|(i, class)| {
        let questions: Vec<usize> = class.outline.iter().flat_map(|o| o.chapters.iter().enumerate()).filter(|(_, ch)| ch.question.is_some()).map(|(n, _)| n).collect();
        let right = questions.iter().filter(|n| room.answer(i, **n) == Some(true)).count();
        done += right;
        all += questions.len();
        let score = if questions.is_empty() { String::new() } else { format!("{right}/{}", questions.len()) };
        ClassTab { name: class.row.name.as_str().into(), score: score.into(), active: i == room.now }
    });
    let tabs: Vec<ClassTab> = tabs.collect();
    c.set_summary(match (tabs.len(), all) {
        (0, _) => "Sube tus clases grabadas y estúdialas por temas".into(),
        (n, 0) => format!("{n} {}", if n == 1 { "clase" } else { "clases" }).into(),
        (n, _) => format!("{n} {} · {done} de {all} preguntas bien", if n == 1 { "clase" } else { "clases" }).into(),
    });
    c.set_tabs(model(tabs));
}

/// The timeline and the list of chapters.
fn paint_index(ui: &AppWindow, room: &Room) {
    paint_tabs(ui, room);
    let c = ui.global::<Classes>();
    let Some(o) = room.outline() else {
        c.set_ready(false);
        return;
    };
    let p = Paint::new(ui, room);
    let here = room.head.chapter;
    let mut rows = Vec::with_capacity(o.chapters.len());
    let mut stretches = Vec::with_capacity(o.chapters.len());
    for (i, ch) in o.chapters.iter().enumerate() {
        let mark = match room.answer(room.now, i) {
            Some(true) => 1,
            Some(false) => 2,
            None => 0,
        };
        let state = match mark {
            _ if ch.filler() => "relleno".to_string(),
            1 => "✓".into(),
            2 => "✗".into(),
            _ => format!("{} min", ((end_of(o, i) - ch.start) / 60.0).round().max(1.0)),
        };
        let color = if i == here { p.ink } else { p.chalk };
        let tex = ch.title_tex.as_ref().map(|t| p.html("", t, p.look(room.widths.2 - 62.0 - 24.0 - 16.0 - 52.0, 17.0, color)));
        rows.push(ChapterRow {
            index: i as i32,
            time: mmss(ch.start).into(),
            title: ch.title.as_str().into(),
            tex: tex.unwrap_or_default(),
            state: state.into(),
            mark: if ch.filler() { 0 } else { mark },
            filler: ch.filler(),
            here: i == here,
        });
        stretches.push(Stretch { from: ch.start as f32, to: end_of(o, i) as f32, mark, filler: ch.filler(), here: i == here });
    }
    let second = rows.split_off(rows.len().div_ceil(2));
    c.set_chapters_a(model(rows));
    c.set_chapters_b(model(second));
    c.set_here(here as i32);
    c.set_stretches(model(stretches));
    c.set_now_title(o.chapters[here].title.as_str().into());
    c.set_now_range(format!(", de {} a {}", mmss(o.chapters[here].start), mmss(end_of(o, here))).into());
    paint_total(ui, room);
    c.set_ready(true);
}

fn paint_total(ui: &AppWindow, room: &Room) {
    let Some(o) = room.outline() else { return };
    let secs: f64 = o.chapters.iter().enumerate().filter(|(_, c)| !room.skip || !c.filler()).map(|(i, c)| end_of(o, i) - c.start).sum();
    ui.global::<Classes>().set_total(format!("{} min a esta velocidad", (secs / 60.0 / SPEEDS[room.speed]).round()).into());
}

/// The notes and the question of the chapter.
fn paint_panel(ui: &AppWindow, room: &Room) {
    let c = ui.global::<Classes>();
    let Some(ch) = room.outline().and_then(|o| o.chapters.get(room.head.chapter)) else { return };
    let p = Paint::new(ui, room);
    let w = room.widths.1;
    c.set_title(p.html("#set text(weight: 600);", ch.title_tex.as_ref().unwrap_or(&ch.title), p.look(w, 30.0, p.chalk).face(Face::Bricolage)));
    c.set_filler(ch.filler());
    c.set_notes(p.html("", &ch.html, p.look(w, 17.0, p.chalk)));
    let warning = format!("#text(fill: rgb(\"{}\"), weight: \"bold\")[Ojo:] ", hex(p.orange));
    c.set_warning(p.html(&warning, &ch.warning, p.look(w - 32.0, 17.0, p.chalk)));
    paint_question(ui, room);
}

fn paint_question(ui: &AppWindow, room: &Room) {
    let p = Paint::new(ui, room);
    ui.global::<Classes>().set_question(p.question(room.question.as_ref(), room.widths.1));
}

fn paint_review(ui: &AppWindow, room: &Room) {
    let c = ui.global::<Classes>();
    let p = Paint::new(ui, room);
    let now = room.review.as_ref().and_then(|r| r.now.as_ref());
    c.set_review(p.question(now, room.widths.1));
    c.set_review_note(match &room.review {
        None => "".into(),
        Some(Review { queue, .. }) if queue.is_empty() => "No tienes ninguna fallada.".into(),
        Some(Review { now: None, queue, right, .. }) => format!("{right} de {} bien.", queue.len()).into(),
        Some(Review { now: Some(a), next, queue, .. }) => format!("{next} de {}, {}", queue.len(), room.list[a.class].row.name).into(),
    });
}

fn paint_setup(ui: &AppWindow, room: &Room) {
    let c = ui.global::<Classes>();
    let cues = room.class().map_or(0, |c| c.cues.len());
    c.set_has_cues(cues > 0);
    c.set_cues_status(if cues > 0 { format!("Listos: {cues} frases con su minuto.").into() } else { "Hacen falta para saber qué se dice en cada minuto. Son el archivo .vtt o .srt que se descarga con la grabación.".into() });
    c.set_remaking(room.remaking);
}

fn paint_all(ui: &AppWindow, room: &Room) {
    paint_index(ui, room);
    paint_panel(ui, room);
    paint_setup(ui, room);
    paint_review(ui, room);
}

fn paint_time(ui: &AppWindow, room: &Room) {
    let c = ui.global::<Classes>();
    let length = room.duration();
    // Any change paints the whole window again, and the line moves less than a pixel per second.
    c.set_at(((room.at * 4.0).floor() / 4.0) as f32);
    c.set_length(length as f32);
    c.set_clock(format!("{} / {}", mmss(room.at), mmss(length)).into());
    let caption = room.class().filter(|_| room.captions).map_or("", |c| subs::at(&c.cues, room.at));
    if c.get_caption() != caption {
        c.set_caption(caption.into());
    }
}

fn enter_chapter(ui: &AppWindow, room: &mut Room) {
    room.question = room.shuffled(room.now, room.head.chapter);
    ui.global::<Classes>().set_called(false);
    paint_index(ui, room);
    paint_panel(ui, room);
}

fn set_playing(ui: &AppWindow, room: &mut Room, on: bool) {
    #[cfg(not(target_os = "android"))]
    {
        room.playing = on && room.player.is_some();
        if let Some(p) = &room.player {
            p.pause(!room.playing);
        }
    }
    ui.global::<Classes>().set_playing(room.playing);
    if !on {
        room.save_position();
    }
}

fn seek(ui: &AppWindow, room: &mut Room, t: f64) {
    let t = t.clamp(0.0, (room.duration() - 0.5).max(0.0));
    room.at = t;
    #[cfg(not(target_os = "android"))]
    if let Some(p) = &mut room.player {
        p.seek(t);
    }
    let before = room.head.chapter;
    if let Some(o) = room.list.get(room.now).and_then(|c| c.outline.as_ref()) {
        room.head.seek(o, t);
    }
    if room.head.chapter != before {
        enter_chapter(ui, room);
    }
    paint_time(ui, room);
}

fn go(ui: &AppWindow, room: &mut Room, chapter: usize) {
    if let Some(start) = room.outline().and_then(|o| o.chapters.get(chapter)).map(|c| c.start) {
        seek(ui, room, start);
    }
}

/// Opens the class where it was left.
fn load(ui: &AppWindow, room: &mut Room) {
    let c = ui.global::<Classes>();
    room.playing = false;
    room.remaking = false;
    c.set_playing(false);
    c.set_asked_claude(false);
    c.set_frame(Image::default());
    c.set_top(c.get_top() + 1);
    let Some(class) = room.class() else {
        #[cfg(not(target_os = "android"))]
        if let Some(p) = &room.player {
            p.stop();
        }
        paint_all(ui, room);
        return;
    };
    let mut at = class.row.position;
    if let Some(o) = &class.outline {
        let first = o.chapters.iter().find(|c| !c.filler()).map_or(0.0, |c| c.start);
        if at == 0.0 && room.skip {
            at = first;
        }
        room.head = Playhead::new(o, at.min(o.end - 1.0).max(0.0));
    }
    #[cfg(not(target_os = "android"))]
    {
        if room.player.is_none() {
            let weak = ui.as_weak();
            let ready = move |frames| {
                let _ = weak.upgrade_in_event_loop(move |ui| show(&ui, &frames));
            };
            match Player::new(ready) {
                Ok(p) => {
                    p.speed(SPEEDS[room.speed]);
                    p.volume(room.volume);
                    room.player = Some(p);
                    c.set_player_error("".into());
                }
                Err(e) => c.set_player_error(e.into()),
            }
        }
        let path = room.list[room.now].row.video.clone();
        if let Some(p) = &mut room.player {
            p.open(&path, at);
        }
    }
    room.at = at;
    room.remember(&format!("last.{}", room.subject), &room.list[room.now].row.id);
    enter_chapter(ui, room);
    paint_setup(ui, room);
    paint_review(ui, room);
    paint_time(ui, room);
}

#[cfg(not(target_os = "android"))]
fn show(ui: &AppWindow, frames: &Frames) {
    if let Some(buffer) = frames.take() {
        ui.global::<Classes>().set_frame(Image::from_rgba8(buffer));
    }
}

#[cfg(not(target_os = "android"))]
fn tick(ui: &AppWindow, room: &mut Room) {
    let c = ui.global::<Classes>();
    let scale = ui.window().scale_factor();
    let size = if c.get_full() {
        let s = ui.window().size();
        (s.width, s.height)
    } else {
        ((room.widths.0 * scale) as u32, (room.widths.0 * scale * 9.0 / 16.0) as u32)
    };
    let Some(p) = room.player.as_mut() else { return };
    if let Some(e) = p.poll() {
        c.set_player_error(format!("No se puede ver el vídeo: {e}").into());
    }
    p.resize(size.0, size.1);
    show(ui, &p.frames());
    let Some(t) = p.time() else { return };
    let ended = p.ended();
    if (t - room.at).abs() < 0.001 && !ended {
        return;
    }
    room.at = t;
    let rules = Rules { skip: room.skip, ask: room.ask };
    let id = room.list.get(room.now).map(|c| c.row.id.clone()).unwrap_or_default();
    let step = match room.list.get(room.now).and_then(|c| c.outline.as_ref()) {
        Some(o) if room.playing => {
            let (answers, asked) = (&room.answers, &room.asked);
            room.head.tick(o, t, rules, |i| {
                o.chapters[i].question.is_some() && !answers.contains_key(&(id.clone(), o.chapters[i].title.clone())) && !asked.contains(&(id.clone(), i))
            })
        }
        _ => Move::Stay,
    };
    match step {
        Move::Stay => {}
        Move::Enter(_) => enter_chapter(ui, room),
        Move::Finish(_) => {
            enter_chapter(ui, room);
            set_playing(ui, room, false);
        }
        Move::Ask(stop) => {
            room.asked.insert((id, room.head.chapter));
            room.at = stop;
            set_playing(ui, room, false);
            if let Some(p) = &mut room.player {
                p.seek(stop);
            }
            if c.get_full() {
                c.set_full(false);
                ui.window().set_fullscreen(false);
            }
            c.set_called(true);
            c.set_call(c.get_call() + 1);
        }
        Move::Skip(n) => {
            go(ui, room, n);
            enter_chapter(ui, room);
        }
    }
    if ended && room.playing {
        set_playing(ui, room, false);
    }
    paint_time(ui, room);
    if room.playing && room.saved.elapsed() > SAVE_EVERY {
        room.save_position();
    }
}

fn say(ui: &AppWindow, error: &str, note: &str) {
    let c = ui.global::<Classes>();
    c.set_busy("".into());
    c.set_error(error.into());
    c.set_note(note.into());
}

fn change_class(ui: &AppWindow, room: &mut Room, change: impl FnOnce(&mut ClassRow)) {
    let Some(class) = room.list.get(room.now) else { return };
    let mut row = class.row.clone();
    change(&mut row);
    if let Err(e) = room.store.save_class(&row) {
        say(ui, &format!("No se pudo guardar la clase: {e}"), "");
        return;
    }
    set_playing(ui, room, false);
    room.reload();
    load(ui, room);
}

fn use_outline(ui: &AppWindow, room: &mut Room, text: &str) {
    if text.trim().is_empty() {
        say(ui, "El portapapeles está vacío. Copia antes la respuesta de Claude.", "");
        return;
    }
    match super::parse(text) {
        Err(e) => say(ui, &e, ""),
        Ok(o) => {
            let questions = o.chapters.iter().filter(|c| c.question.is_some()).count();
            say(ui, "", &format!("Listo: {} capítulos y {questions} preguntas.", o.chapters.len()));
            change_class(ui, room, |row| {
                row.outline = text.to_string();
                if !o.name.is_empty() {
                    row.name = o.name;
                }
            });
        }
    }
}

#[cfg(not(target_os = "android"))]
fn pick_file(title: &str, kind: &str, extensions: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(title).add_filter(kind, extensions).pick_file()
}

#[cfg(not(target_os = "android"))]
fn upload(ui: &AppWindow, room: &Room) {
    let (Some(db), folder, weak, subject) = (room.store.path(), room.folder.clone(), ui.as_weak(), room.subject) else { return };
    ui.global::<Classes>().set_busy("Elige el vídeo y sus subtítulos…".into());
    std::thread::spawn(move || {
        let kinds: Vec<&str> = library::VIDEOS.iter().chain(library::SUBTITLES).chain(&["json"]).copied().collect();
        let files = rfd::FileDialog::new().set_title("Subir clase").add_filter("Vídeo, subtítulos y JSON", &kinds).pick_files().unwrap_or_default();
        let result = if files.is_empty() {
            Ok(library::Imported::default())
        } else {
            let _ = weak.upgrade_in_event_loop(|ui| ui.global::<Classes>().set_busy("Copiando la clase…".into()));
            Store::open(&db).map_err(|e| e.to_string()).and_then(|store| library::import(&store, &folder, &files, subject))
        };
        let (ok, text, id) = match result {
            Ok(i) => (true, String::new(), i.ids.first().cloned().unwrap_or_default()),
            Err(e) => (false, e, String::new()),
        };
        let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Classes>().invoke_imported(ok, text.into(), id.into()));
    });
}

/// Shows the classes of another subject.
pub fn choose_subject(ui: &AppWindow, room: &mut Room, subject: &'static str) {
    if room.subject == subject {
        return;
    }
    set_playing(ui, room, false);
    room.subject = subject;
    room.reload();
    room.find_last();
    let c = ui.global::<Classes>();
    c.set_found(ModelRc::default());
    c.set_found_note("".into());
    say(ui, "", "");
    if c.get_open() {
        load(ui, room);
    } else {
        paint_tabs(ui, room);
    }
}

pub fn bind(ui: &AppWindow, store: Store, folder: PathBuf, seed: u64, subject: &'static str) -> Rc<RefCell<Room>> {
    let room = Rc::new(RefCell::new(Room::new(store, folder, seed, subject)));
    let c = ui.global::<Classes>();
    {
        let r = room.borrow();
        c.set_available(cfg!(not(target_os = "android")));
        c.set_speeds(model(SPEEDS.iter().map(|s| SharedString::from(format!("{s}×").replace('.', ","))).collect()));
        c.set_speed(r.speed as i32);
        c.set_skip(r.skip);
        c.set_ask(r.ask);
        c.set_captions(r.captions);
        c.set_cinema(r.store.setting("classes.cinema").ok().flatten().as_deref() == Some("1"));
        c.set_volume(r.volume as f32);
        paint_tabs(ui, &r);
    }

    let clock = Rc::new(Timer::default());

    macro_rules! on {
        ($method:ident, |$ui:ident, $room:ident $(, $arg:ident : $t:ty)*| $body:block) => {{
            let weak = ui.as_weak();
            let room = room.clone();
            c.$method(move |$($arg: $t),*| {
                let Some($ui) = weak.upgrade() else { return };
                // Setting a property can call back while a handler is still working.
                let Ok(mut guard) = room.try_borrow_mut() else { return };
                let $room: &mut Room = &mut guard;
                $body
            });
        }};
    }

    c.on_enter({
        let (weak, room, clock) = (ui.as_weak(), room.clone(), clock.clone());
        move || {
            let Some(ui) = weak.upgrade() else { return };
            load(&ui, &mut room.borrow_mut());
            #[cfg(not(target_os = "android"))]
            clock.start(TimerMode::Repeated, TICK, {
                let (weak, room) = (weak.clone(), room.clone());
                move || {
                    let Some(ui) = weak.upgrade() else { return };
                    if let Ok(mut r) = room.try_borrow_mut() {
                        tick(&ui, &mut r);
                    }
                }
            });
            #[cfg(target_os = "android")]
            let _ = (&clock, TICK, TimerMode::Repeated);
        }
    });
    c.on_leave({
        let (weak, room) = (ui.as_weak(), room.clone());
        move || {
            clock.stop();
            let Some(ui) = weak.upgrade() else { return };
            set_playing(&ui, &mut room.borrow_mut(), false);
            say(&ui, "", "");
        }
    });
    on!(on_measure, |ui, room, video: f32, panel: f32, list: f32| {
        if room.widths == (video, panel, list) || video < 1.0 {
            return;
        }
        let text = (room.widths.1, room.widths.2) != (panel, list);
        room.widths = (video, panel, list);
        if text && ui.global::<Classes>().get_open() {
            paint_all(&ui, room);
        }
    });
    on!(on_restyle, |ui, room| {
        if ui.global::<Classes>().get_open() {
            paint_all(&ui, room);
        }
    });
    on!(on_pick, |ui, room, i: i32| {
        if i as usize != room.now && (i as usize) < room.list.len() {
            set_playing(&ui, room, false);
            room.now = i as usize;
            say(&ui, "", "");
            load(&ui, room);
        }
    });
    on!(on_toggle, |ui, room| {
        let on = !room.playing;
        set_playing(&ui, room, on);
    });
    on!(on_go, |ui, room, i: i32| {
        go(&ui, room, i as usize);
        set_playing(&ui, room, true);
    });
    on!(on_seek, |ui, room, t: f32| {
        seek(&ui, room, f64::from(t));
    });
    on!(on_step, |ui, room, d: f32| {
        let t = room.at + f64::from(d);
        seek(&ui, room, t);
    });
    on!(on_set_speed, |ui, room, i: i32| {
        room.speed = (i as usize).min(SPEEDS.len() - 1);
        #[cfg(not(target_os = "android"))]
        if let Some(p) = &room.player {
            p.speed(SPEEDS[room.speed]);
        }
        room.remember("speed", &room.speed.to_string());
        ui.global::<Classes>().set_speed(i);
        paint_total(&ui, room);
    });
    on!(on_set_skip, |ui, room, on: bool| {
        room.skip = on;
        room.remember("skip", if on { "1" } else { "0" });
        ui.global::<Classes>().set_skip(on);
        paint_total(&ui, room);
    });
    on!(on_set_ask, |ui, room, on: bool| {
        room.ask = on;
        room.remember("ask", if on { "1" } else { "0" });
        ui.global::<Classes>().set_ask(on);
    });
    on!(on_set_captions, |ui, room, on: bool| {
        room.captions = on;
        room.remember("captions", if on { "1" } else { "0" });
        ui.global::<Classes>().set_captions(on);
        paint_time(&ui, room);
    });
    on!(on_set_volume, |ui, room, v: f32| {
        room.volume = f64::from(v);
        #[cfg(not(target_os = "android"))]
        if let Some(p) = &room.player {
            p.volume(room.volume);
        }
        room.remember("volume", &format!("{v:.0}"));
        ui.global::<Classes>().set_volume(v);
    });
    on!(on_set_cinema, |ui, room, on: bool| {
        room.remember("cinema", if on { "1" } else { "0" });
        let c = ui.global::<Classes>();
        c.set_cinema(on);
        c.set_top(c.get_top() + 1);
    });
    on!(on_set_full, |ui, _room, on: bool| {
        ui.global::<Classes>().set_full(on);
        ui.window().set_fullscreen(on);
    });
    on!(on_choose, |ui, room, i: i32| {
        let Some(a) = room.question.as_mut() else { return };
        if a.chosen.is_some() {
            return;
        }
        let Some(n) = a.order.get(i as usize).copied() else { return };
        a.chosen = Some(n);
        let (class, chapter) = (a.class, a.chapter);
        room.save_answer(class, chapter, n == 0);
        ui.global::<Classes>().set_called(false);
        paint_question(&ui, room);
        paint_index(&ui, room);
    });
    on!(on_onwards, |ui, room| {
        let next = room.head.chapter + 1;
        let skip = room.skip;
        let next = room.outline().and_then(|o| (next..o.chapters.len()).find(|i| !skip || !o.chapters[*i].filler()));
        if let Some(n) = next {
            go(&ui, room, n);
        }
        set_playing(&ui, room, true);
        let c = ui.global::<Classes>();
        c.set_top(c.get_top() + 1);
    });
    on!(on_doubt, |ui, room| {
        let Some(a) = room.question.as_ref() else { return };
        let class = &room.list[a.class];
        let Some((ch, q)) = class.outline.as_ref().and_then(|o| o.chapters.get(a.chapter)).and_then(|c| Some((c, c.question.as_ref()?))) else { return };
        if let Err(e) = tutor::ask(&prompt::doubt(&class.row.name, &ch.title, q, a.chosen.unwrap_or(0))) {
            say(&ui, &format!("No se pudo abrir Claude: {e}"), "");
        }
    });
    on!(on_search, |ui, room, text: SharedString| {
        let c = ui.global::<Classes>();
        let q = fold(text.trim());
        if q.chars().count() < 3 {
            c.set_found(ModelRc::default());
            c.set_found_note("".into());
            return;
        }
        let hits = room.list.iter().enumerate().flat_map(|(i, class)| class.cues.iter().map(move |cue| (i, class, cue))).filter(|(_, _, cue)| fold(&cue.text).contains(&q));
        let found: Vec<FoundRow> = hits
            .take(MAX_FOUND)
            .map(|(i, class, cue)| FoundRow { class: i as i32, at: cue.start as f32, place: format!("{}, {}", class.row.name, mmss(cue.start)).into(), text: cue.text.as_str().into() })
            .collect();
        c.set_found_note(if found.is_empty() { "No aparece. La transcripción es automática y a veces escribe mal los términos: prueba «simple» en vez de «simplex».".into() } else { "".into() });
        c.set_found(model(found));
    });
    on!(on_visit, |ui, room, class: i32, at: f32| {
        if class as usize >= room.list.len() {
            return;
        }
        if class as usize != room.now {
            set_playing(&ui, room, false);
            room.now = class as usize;
            load(&ui, room);
        }
        seek(&ui, room, f64::from(at));
        set_playing(&ui, room, true);
        let c = ui.global::<Classes>();
        c.set_top(c.get_top() + 1);
    });
    on!(on_start_review, |ui, room, failed: bool| {
        let mut queue: Vec<(usize, usize)> = Vec::new();
        for (i, class) in room.list.iter().enumerate() {
            for (n, ch) in class.outline.iter().flat_map(|o| o.chapters.iter().enumerate()) {
                if ch.question.is_some() && (!failed || room.answer(i, n) == Some(false)) {
                    queue.push((i, n));
                }
            }
        }
        room.rng.shuffle(&mut queue);
        room.review = Some(Review { queue, next: 0, right: 0, now: None });
        next_review(&ui, room);
    });
    on!(on_review_next, |ui, room| {
        next_review(&ui, room);
    });
    on!(on_review_choose, |ui, room, i: i32| {
        let Some(r) = room.review.as_mut() else { return };
        let Some(a) = r.now.as_mut().filter(|a| a.chosen.is_none()) else { return };
        let Some(n) = a.order.get(i as usize).copied() else { return };
        a.chosen = Some(n);
        r.right += usize::from(n == 0);
        let (class, chapter) = (a.class, a.chapter);
        room.save_answer(class, chapter, n == 0);
        paint_review(&ui, room);
        paint_index(&ui, room);
    });
    on!(on_remake, |ui, room, on: bool| {
        room.remaking = on;
        let c = ui.global::<Classes>();
        c.set_asked_claude(false);
        c.set_top(c.get_top() + 1);
        paint_setup(&ui, room);
    });
    on!(on_remove, |ui, room| {
        let Some(id) = room.class().map(|c| c.row.id.clone()) else { return };
        set_playing(&ui, room, false);
        #[cfg(not(target_os = "android"))]
        if let Some(p) = &room.player {
            p.stop();
        }
        let done = library::remove(&room.store, &room.folder, &id);
        room.reload();
        load(&ui, room);
        say(&ui, done.err().as_deref().unwrap_or(""), "");
    });

    c.on_prompt({
        let room = room.clone();
        move || {
            let Ok(r) = room.try_borrow() else { return SharedString::default() };
            let Some(class) = r.class() else { return SharedString::default() };
            #[cfg(not(target_os = "android"))]
            let length = r.player.as_ref().and_then(Player::duration).unwrap_or(0.0);
            #[cfg(target_os = "android")]
            let length = 0.0;
            prompt::full(&class.row.name, length, &class.cues).into()
        }
    });
    on!(on_open_claude, |ui, _room| {
        match tutor::ask(prompt::OPENING) {
            Ok(()) => {
                say(&ui, "", "");
                ui.global::<Classes>().set_asked_claude(true);
            }
            Err(e) => say(&ui, &format!("No se pudo abrir Claude: {e}"), ""),
        }
    });
    on!(on_use_outline, |ui, room, text: SharedString| {
        use_outline(&ui, room, &text);
    });
    on!(on_outline_read, |ui, room, text: SharedString, error: SharedString| {
        match (text.is_empty(), error.is_empty()) {
            (true, true) => say(&ui, "", ""),
            (_, false) => say(&ui, &error, ""),
            _ => use_outline(&ui, room, &text),
        }
    });
    on!(on_cues_read, |ui, room, text: SharedString, error: SharedString| {
        if text.is_empty() {
            say(&ui, &error, "");
            return;
        }
        match subs::parse(&text) {
            Err(e) => say(&ui, &e, ""),
            Ok(cues) => {
                say(&ui, "", "");
                change_class(&ui, room, |row| row.cues = subs::to_json(&cues));
            }
        }
    });
    on!(on_imported, |ui, room, ok: bool, text: SharedString, id: SharedString| {
        say(&ui, if ok { "" } else { &text }, "");
        if !ok || id.is_empty() {
            return;
        }
        set_playing(&ui, room, false);
        room.reload();
        room.now = room.list.iter().position(|c| c.row.id == id.as_str()).unwrap_or(0);
        load(&ui, room);
    });

    #[cfg(not(target_os = "android"))]
    {
        on!(on_upload, |ui, room| {
            upload(&ui, room);
        });
        on!(on_add_cues, |ui, _room| {
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let read = pick_file("Subtítulos de la clase", "Subtítulos", &["vtt", "srt", "json"]).map(|p| library::read_text(&p));
                let (text, error) = split(read);
                let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Classes>().invoke_cues_read(text.into(), error.into()));
            });
        });
        on!(on_add_outline, |ui, _room| {
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let read = pick_file("JSON de la clase", "Respuesta de Claude", &["json", "txt", "md"]).map(|p| library::read_text(&p));
                let (text, error) = split(read);
                let _ = weak.upgrade_in_event_loop(move |ui| ui.global::<Classes>().invoke_outline_read(text.into(), error.into()));
            });
        });
    }
    room
}

#[cfg(not(target_os = "android"))]
fn split(read: Option<Result<String, String>>) -> (String, String) {
    match read {
        None => (String::new(), String::new()),
        Some(Ok(t)) => (t, String::new()),
        Some(Err(e)) => (String::new(), e),
    }
}

fn next_review(ui: &AppWindow, room: &mut Room) {
    let Some(r) = room.review.as_mut() else { return };
    let item = r.queue.get(r.next).copied();
    r.next += usize::from(item.is_some());
    let now = item.and_then(|(class, chapter)| room.shuffled(class, chapter));
    if let Some(r) = room.review.as_mut() {
        r.now = now;
    }
    paint_review(ui, room);
}
