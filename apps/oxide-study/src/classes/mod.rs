//! «Mis clases»: the user's own recorded lectures, with chapters and questions.

pub mod latex;
pub mod library;
pub mod markup;
pub mod playhead;
pub mod prompt;
pub mod subs;

#[cfg(not(target_os = "android"))]
pub mod player;
pub mod view;

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub text: String,
    /// The right one goes first.
    pub options: Vec<String>,
    pub why: String,
    /// Why each wrong option is wrong, in the order of `options[1..]`.
    pub wrong: Vec<String>,
    pub explanation: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chapter {
    pub start: f64,
    /// Answers are saved under the title.
    pub title: String,
    pub title_tex: Option<String>,
    /// Without notes, the chapter is filler.
    pub html: String,
    pub warning: String,
    pub question: Option<Question>,
}

impl Chapter {
    pub fn filler(&self) -> bool {
        self.html.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub id: String,
    pub name: String,
    pub video: String,
    /// Key of the subject. Empty if the file does not say.
    pub subject: String,
    pub end: f64,
    pub chapters: Vec<Chapter>,
}

fn text(v: &Value, key: &str) -> String {
    match &v[key] {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn seconds(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64().filter(|n| *n >= 0.0),
        Value::String(s) => subs::clock(s),
        _ => None,
    }
}

fn texts(v: &Value) -> Vec<String> {
    let one = |x: &Value| match x {
        Value::String(s) => s.trim().to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    v.as_array().map(|a| a.iter().map(one).collect()).unwrap_or_default()
}

/// What an AI answers may bring a sentence or a ``` fence around the JSON.
fn only_json(src: &str) -> &str {
    match (src.find('{'), src.rfind('}')) {
        (Some(a), Some(b)) if a < b => &src[a..=b],
        _ => src,
    }
}

/// Reads the class file. The errors are meant to be read by the user, or to be pasted back to the AI.
pub fn parse(src: &str) -> Result<Outline, String> {
    let src = only_json(src.trim_start_matches('\u{feff}').trim());
    if !src.starts_with('{') {
        return Err("Aquí no hay ningún JSON. Copia la respuesta entera de Claude, desde la primera llave hasta la última.".into());
    }
    let v: Value = serde_json::from_str(src).map_err(|e| {
        if e.is_eof() {
            "El JSON está cortado. Pídele a Claude que lo termine y copia la respuesta entera.".to_string()
        } else {
            format!("El JSON tiene un error en la línea {}, columna {}. Pídele a Claude que lo corrija.", e.line(), e.column())
        }
    })?;
    let list = v["capitulos"].as_array().filter(|l| !l.is_empty()).ok_or("El JSON no tiene «capitulos».")?;
    let mut chapters: Vec<Chapter> = Vec::with_capacity(list.len());
    for (i, c) in list.iter().enumerate() {
        let n = i + 1;
        let title = text(c, "titulo");
        if title.is_empty() {
            return Err(format!("Al capítulo {n} le falta el «titulo»."));
        }
        let start = seconds(&c["inicio"]).ok_or_else(|| format!("El capítulo {n} («{title}») no dice en qué segundo empieza («inicio»)."))?;
        let question = match &c["pregunta"] {
            Value::Object(_) => Some(question(&c["pregunta"]).map_err(|e| format!("La pregunta del capítulo {n} («{title}») {e}."))?),
            _ => None,
        };
        let html = text(c, "html");
        chapters.push(Chapter {
            start,
            title,
            title_tex: Some(text(c, "tituloTex")).filter(|t| !t.is_empty()),
            question: question.filter(|_| !html.is_empty()),
            html,
            warning: text(c, "ojo"),
        });
    }
    chapters.sort_by(|a, b| a.start.total_cmp(&b.start));
    if chapters.windows(2).any(|w| w[0].start == w[1].start) {
        return Err("Hay dos capítulos que empiezan en el mismo segundo.".into());
    }
    for i in 1..chapters.len() {
        let base = chapters[i].title.clone();
        let mut n = 2;
        while chapters[..i].iter().any(|c| c.title == chapters[i].title) {
            chapters[i].title = format!("{base} ({n})");
            n += 1;
        }
    }
    chapters[0].start = 0.0;
    let last = chapters[chapters.len() - 1].start;
    let end = seconds(&v["fin"]).filter(|e| *e > last).unwrap_or(last + 60.0);
    Ok(Outline { id: text(&v, "id"), name: text(&v, "nombre"), video: text(&v, "video"), subject: text(&v, "asignatura"), end, chapters })
}

fn question(q: &Value) -> Result<Question, String> {
    let options = texts(&q["opciones"]);
    if text(q, "texto").is_empty() {
        return Err("no tiene «texto»".into());
    }
    if options.len() < 2 || options.iter().any(String::is_empty) {
        return Err("necesita al menos dos «opciones»".into());
    }
    let mut wrong = texts(&q["fallos"]);
    wrong.resize(options.len() - 1, String::new());
    Ok(Question { text: text(q, "texto"), options, why: text(q, "porque"), wrong, explanation: text(q, "explicacion") })
}

pub fn mmss(s: f64) -> String {
    let s = s.max(0.0) as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// For searching: no accents, no case.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const SAMPLE: &str = r#"{"id":"c","nombre":"Clase","fin":300,"capitulos":[
        {"inicio":0,"titulo":"Saludo"},
        {"inicio":"1:40","titulo":"Tema","html":"<p>$x$</p>","pregunta":{"texto":"¿?","opciones":["a","b"],"porque":"p","fallos":["f"],"explicacion":"e"}},
        {"inicio":200,"titulo":"Tema","html":"<p>y</p>"}]}"#;

    #[test]
    fn reads_a_class_even_inside_a_chat_answer() {
        let c = parse(&format!("Aquí tienes:\n```json\n{SAMPLE}\n```\nEspero que te sirva.")).unwrap();
        assert_eq!((c.name.as_str(), c.end, c.chapters.len()), ("Clase", 300.0, 3));
        assert!(c.chapters[0].filler());
        assert_eq!(c.chapters[1].start, 100.0);
        assert_eq!(c.chapters[2].title, "Tema (2)");
        assert_eq!(c.chapters[1].question.as_ref().unwrap().wrong, ["f"]);
    }

    #[test]
    fn errors_say_what_is_wrong() {
        for (src, want) in [
            ("hola", "ningún JSON"),
            (r#"{"capitulos":[{"inicio":0,"titulo":"a"}"#, "JSON"),
            (r#"{"nombre":"x"}"#, "capitulos"),
            (r#"{"capitulos":[{"titulo":"a"}]}"#, "inicio"),
            (r#"{"capitulos":[{"inicio":0}]}"#, "titulo"),
            (r#"{"capitulos":[{"inicio":0,"titulo":"a","html":"b","pregunta":{"texto":"q","opciones":["1"]}}]}"#, "dos «opciones»"),
        ] {
            let e = parse(src).unwrap_err();
            assert!(e.contains(want), "{src}: {e}");
        }
    }

    #[test]
    fn small_helpers() {
        assert_eq!(mmss(5606.0), "1:33:26");
        assert_eq!(mmss(65.9), "1:05");
        assert_eq!(fold("Inducción Ñ"), "induccion n");
    }
}
