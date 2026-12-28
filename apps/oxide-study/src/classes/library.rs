//! Bringing files into the app: the video is copied to the data folder and the rest goes to the database.

use std::path::{Path, PathBuf};

use super::{Outline, subs};
use crate::store::{ClassRow, Store};
use crate::subject;

/// Inside the data folder of the app.
pub const FOLDER: &str = "clases";
pub const VIDEOS: &[&str] = &["mp4", "mkv", "webm", "mov", "m4v", "avi", "m4a", "mp3"];
pub const SUBTITLES: &[&str] = &["vtt", "srt"];
const MAX_TEXT: u64 = 20 * 1024 * 1024;

fn extension(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn read_text(p: &Path) -> Result<String, String> {
    let fail = |e: std::io::Error| format!("No se pudo leer {}: {e}", name_of(p));
    if std::fs::metadata(p).map_err(fail)?.len() > MAX_TEXT {
        return Err(format!("{} es demasiado grande.", name_of(p)));
    }
    let bytes = std::fs::read(p).map_err(fail)?;
    Ok(match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|b| *b as char).collect(),
    })
}

/// «clase_08-final» → «Clase 08 final»
pub fn pretty(stem: &str) -> String {
    let mut spaced = String::new();
    for c in stem.chars() {
        if c.is_ascii_digit() && spaced.ends_with(char::is_alphabetic) {
            spaced.push(' ');
        }
        spaced.push(if matches!(c, '_' | '-') { ' ' } else { c });
    }
    let s = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => "Clase".into(),
    }
}

/// Also the name of the folder, so it only has letters, digits and dashes.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in super::fold(s).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.truncate(60);
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "clase".into() } else { out }
}

#[derive(Default)]
struct Picked {
    videos: Vec<PathBuf>,
    outlines: Vec<(PathBuf, String, Outline)>,
    cues: Vec<(PathBuf, Vec<subs::Cue>)>,
    progress: Vec<serde_json::Value>,
}

fn sort_files(files: &[PathBuf]) -> Result<Picked, String> {
    let mut out = Picked::default();
    for f in files {
        let ext = extension(f);
        if VIDEOS.contains(&ext.as_str()) {
            out.videos.push(f.clone());
        } else if SUBTITLES.contains(&ext.as_str()) {
            out.cues.push((f.clone(), subs::parse(&read_text(f)?)?));
        } else if ext == "json" {
            let src = read_text(f)?;
            if src.trim_start().starts_with('[') {
                out.cues.push((f.clone(), subs::parse(&src)?));
            } else if let Some(v) = serde_json::from_str::<serde_json::Value>(&src).ok().filter(|v| v["ans"].is_object()) {
                out.progress.push(v);
            } else {
                let o = super::parse(&src).map_err(|e| format!("{}: {e}", name_of(f)))?;
                out.outlines.push((f.clone(), src, o));
            }
        } else {
            return Err(format!("{} no es un vídeo, unos subtítulos .vtt o .srt, ni un JSON.", name_of(f)));
        }
    }
    Ok(out)
}

#[derive(Debug, Default, PartialEq)]
pub struct Imported {
    pub ids: Vec<String>,
    pub answers: usize,
}

/// `files` can hold several classes. Each video takes the subtitles and the JSON that go with it.
/// The classes go to the subject in their JSON; if it says none, to the one they were in or to `subject`.
pub fn import(store: &Store, folder: &Path, files: &[PathBuf], subject: &str) -> Result<Imported, String> {
    let db = |e: rusqlite::Error| format!("No se pudo guardar la clase: {e}");
    let mut picked = sort_files(files)?;
    let mut done = Imported::default();
    if picked.videos.is_empty() && picked.progress.is_empty() {
        return Err("Falta el vídeo de la clase.".into());
    }
    let single = picked.videos.len() == 1;
    for video in &picked.videos {
        let (file, base) = (name_of(video), stem(video));
        let found = picked.outlines.iter().position(|(p, _, o)| o.video == file || stem(p) == base).or((single && picked.outlines.len() == 1).then_some(0));
        let outline = found.map(|i| picked.outlines.remove(i));
        let own_id = outline.as_ref().map(|(_, _, o)| o.id.clone()).filter(|i| !i.is_empty());
        let cues = picked.cues.iter().position(|(p, _)| stem(p) == base || Some(stem(p)) == own_id).or((single && picked.cues.len() == 1).then_some(0));
        let cues = match cues {
            Some(i) => picked.cues.remove(i).1,
            None => SUBTITLES.iter().map(|e| video.with_extension(e)).find(|p| p.is_file()).and_then(|p| subs::parse(&read_text(&p).ok()?).ok()).unwrap_or_default(),
        };

        let taken: Vec<ClassRow> = store.classes().map_err(db)?;
        let id = match &own_id {
            Some(id) => slug(id),
            None => {
                let base = slug(&base);
                (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|id| taken.iter().all(|c| c.id != *id)).unwrap_or(base)
            }
        };
        let before = taken.into_iter().find(|c| c.id == id);
        let own_subject = outline.as_ref().map(|(_, _, o)| o.subject.clone()).filter(|k| subject::subjects().iter().any(|s| s.key == k));
        let subject = own_subject.or_else(|| before.as_ref().map(|b| b.subject.clone())).unwrap_or_else(|| subject.to_string());
        let (json, name) = match outline {
            Some((_, src, o)) => (src, Some(o.name).filter(|n| !n.is_empty())),
            None => (String::new(), None),
        };
        let row = ClassRow {
            name: name.unwrap_or_else(|| pretty(&base)),
            video: copy(video, folder, &id)?.to_string_lossy().into_owned(),
            outline: json,
            cues: if cues.is_empty() { before.map(|b| b.cues).unwrap_or_default() } else { subs::to_json(&cues) },
            position: 0.0,
            subject,
            id: id.clone(),
        };
        store.save_class(&row).map_err(db)?;
        done.ids.push(id);
    }
    for v in &picked.progress {
        done.answers += apply_progress(store, v).map_err(db)?;
    }
    Ok(done)
}

/// On Btrfs, XFS and APFS the copy shares the disk blocks with the original.
fn copy(video: &Path, folder: &Path, id: &str) -> Result<PathBuf, String> {
    let fail = |e: std::io::Error| format!("No se pudo copiar {}: {e}", name_of(video));
    let dir = folder.join(id);
    let target = dir.join(format!("video.{}", extension(video)));
    if std::fs::canonicalize(video).ok().zip(std::fs::canonicalize(&target).ok()).is_some_and(|(a, b)| a == b) {
        return Ok(target);
    }
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let partial = dir.join("video.partial");
    if let Err(e) = std::fs::copy(video, &partial).and_then(|_| std::fs::rename(&partial, &target)) {
        let _ = std::fs::remove_file(&partial);
        return Err(fail(e));
    }
    Ok(target)
}

/// The progress of the old web: `ans` goes by class id followed by chapter title.
fn apply_progress(store: &Store, v: &serde_json::Value) -> Result<usize, rusqlite::Error> {
    let mut n = 0;
    for c in store.classes()? {
        let Ok(o) = super::parse(&c.outline) else { continue };
        for ch in &o.chapters {
            if let Some(a) = v["ans"][format!("{}{}", o.id, ch.title)].as_i64() {
                store.answer_class(&c.id, &ch.title, a == 1)?;
                n += 1;
            }
        }
        if let Some(p) = v["pos"][&o.id].as_f64().filter(|p| *p < o.end) {
            store.set_class_position(&c.id, p)?;
        }
    }
    Ok(n)
}

/// Removes the class and the copy of its video. The original file is not touched.
pub fn remove(store: &Store, folder: &Path, id: &str) -> Result<(), String> {
    store.delete_class(id).map_err(|e| format!("No se pudo quitar la clase: {e}"))?;
    let dir = folder.join(slug(id));
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("La clase ya no está, pero no se pudo borrar {}: {e}", dir.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_several_classes_with_their_files() {
        let dir = std::env::temp_dir().join(format!("oxide-study-classes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("subs")).unwrap();
        let put = |name: &str, text: &str| {
            let p = dir.join(name);
            std::fs::write(&p, text).unwrap();
            p
        };
        let vtt = "WEBVTT\n\n00:01.000 --> 00:02.000\nhola\n";
        let one = put("clase5.mp4", "video");
        let two = put("Tema_2.mkv", "video");
        put("Tema_2.vtt", vtt);
        let outline = put("clase.json", r#"{"id":"clase","nombre":"Clase 5","video":"clase5.mp4","fin":90,"capitulos":[{"inicio":0,"titulo":"A","html":"x"}]}"#);
        let cues = put("subs/clase.json", r#"[[1,2,"buenas"]]"#);
        let progress = put("progreso.json", r#"{"ans":{"claseA":1,"claseB":0},"pos":{"clase":30.5}}"#);
        let folder = dir.join("clases");
        let store = Store::open_in_memory().unwrap();

        let all = [one.clone(), two, outline.clone(), cues, progress];
        assert_eq!(import(&store, &folder, &all, "amd").unwrap(), Imported { ids: vec!["clase".into(), "tema-2".into()], answers: 1 });
        let c = store.classes().unwrap();
        assert_eq!((c[0].name.as_str(), c[0].position), ("Clase 5", 30.5));
        assert!(c[0].cues.contains("buenas") && c[1].cues.contains("hola"));
        assert_eq!((c[1].name.as_str(), c[1].outline.as_str()), ("Tema 2", ""));
        assert!(folder.join("clase/video.mp4").is_file());

        import(&store, &folder, &[one.clone(), outline], "ffi").unwrap();
        let physics = put("fisica.json", r#"{"id":"fisica","asignatura":"ffi","video":"fisica.mp4","capitulos":[{"inicio":0,"titulo":"A"}]}"#);
        import(&store, &folder, &[put("fisica.mp4", "video"), physics], "amd").unwrap();
        let subjects: Vec<String> = store.classes().unwrap().into_iter().map(|c| c.subject).collect();
        assert_eq!(subjects, ["amd", "amd", "ffi"]);
        remove(&store, &folder, "fisica").unwrap();
        let c = store.classes().unwrap();
        assert_eq!((c.len(), c[0].position), (2, 30.5));
        assert!(c[0].cues.contains("buenas"));

        remove(&store, &folder, "clase").unwrap();
        assert!(one.is_file() && !folder.join("clase").exists());
        assert!(import(&store, &folder, &[put("nota.txt", "x")], "amd").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ids_are_safe_folder_names() {
        assert_eq!(slug("../../Clase Ñ 8!"), "clase-n-8");
        assert_eq!(slug("…"), "clase");
        assert_eq!(pretty("clase_08-final"), "Clase 08 final");
        assert_eq!(pretty("clase9"), "Clase 9");
    }
}
