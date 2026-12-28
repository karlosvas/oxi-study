//! Subtitles: WebVTT, SubRip or the `[start, end, text]` lists of the old web.

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

pub fn clock(s: &str) -> Option<f64> {
    let mut total = 0.0;
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    for p in &parts {
        let n: f64 = p.trim().replace(',', ".").parse().ok()?;
        if !n.is_finite() || n < 0.0 {
            return None;
        }
        total = total * 60.0 + n;
    }
    Some(total)
}

fn without_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ")
}

/// Recordings put the name of whoever speaks before the sentence: «Ana Pérez Gil: hola».
fn without_speaker(s: &str) -> &str {
    let Some((name, rest)) = s.split_once(':') else { return s };
    let words: Vec<&str> = name.split_whitespace().collect();
    let is_name = (2..=6).contains(&words.len())
        && words.iter().all(|w| w.chars().all(|c| c.is_alphabetic() || matches!(c, '-' | '.' | '\'')))
        && words.iter().all(|w| w.starts_with(char::is_uppercase) || matches!(*w, "de" | "del" | "la" | "las" | "los" | "y" | "i"));
    if is_name { rest.trim_start() } else { s }
}

pub fn parse(src: &str) -> Result<Vec<Cue>, String> {
    let src = src.trim_start_matches('\u{feff}');
    let mut out = Vec::new();
    if src.trim_start().starts_with('[') && !src.contains("-->") {
        let list: Vec<(f64, f64, String)> = serde_json::from_str(src).map_err(|e| format!("Los subtítulos no se entienden: {e}"))?;
        out = list.into_iter().map(|(start, end, text)| Cue { start, end, text }).collect();
    } else {
        let mut lines = src.lines().peekable();
        while let Some(line) = lines.next() {
            let Some((a, b)) = line.split_once("-->") else { continue };
            let (Some(start), Some(end)) = (clock(a), b.split_whitespace().next().and_then(clock)) else { continue };
            let mut text = String::new();
            while let Some(l) = lines.next_if(|l| !l.trim().is_empty() && !l.contains("-->")) {
                let clean = without_tags(l);
                let clean = without_speaker(clean.trim());
                if !clean.is_empty() {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(clean);
                }
            }
            out.push(Cue { start, end, text });
        }
    }
    out.retain(|c| !c.text.trim().is_empty() && c.end >= c.start);
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    if out.is_empty() { Err("El archivo no tiene subtítulos con minutos. Vale el .vtt o el .srt, no el .txt.".into()) } else { Ok(out) }
}

pub fn to_json(cues: &[Cue]) -> String {
    serde_json::Value::from(cues.iter().map(|c| serde_json::json!([c.start, c.end, c.text])).collect::<Vec<_>>()).to_string()
}

pub fn at(cues: &[Cue], t: f64) -> &str {
    let i = cues.partition_point(|c| c.start <= t);
    match i.checked_sub(1).map(|i| &cues[i]) {
        Some(c) if t < c.end => &c.text,
        _ => "",
    }
}

const JOIN_SECONDS: f64 = 15.0;

/// `[seconds] text`, joining short cues so that the transcript takes less.
pub fn transcript(cues: &[Cue]) -> String {
    let mut out = String::new();
    let mut from = f64::NEG_INFINITY;
    for c in cues {
        if c.start - from >= JOIN_SECONDS {
            from = c.start;
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&format!("[{}]", c.start.round() as i64));
        }
        out.push(' ');
        out.push_str(c.text.trim());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_three_formats() {
        let vtt = "\u{feff}WEBVTT\n\n1\n00:00:01.920 --> 00:00:04.060 align:start\n<v Ana Pérez>La veremos</v>\nal final\n\n00:06.030 --> 00:13.400\nLuis de la Fuente: del tema\n";
        let a = parse(vtt).unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(a[0], Cue { start: 1.92, end: 4.06, text: "La veremos al final".into() });
        assert_eq!(a[1].text, "del tema");
        let srt = "1\r\n00:00:01,500 --> 00:00:02,000\r\nEjemplo: hola\r\n\r\n";
        assert_eq!(parse(srt).unwrap()[0], Cue { start: 1.5, end: 2.0, text: "Ejemplo: hola".into() });
        assert_eq!(parse(&to_json(&a)).unwrap(), a);
        assert!(parse("hola").is_err());
        assert_eq!(at(&a, 2.0), "La veremos al final");
        assert_eq!(at(&a, 5.0), "");
    }

    #[test]
    fn transcript_joins_short_cues() {
        let cue = |start: f64, text: &str| Cue { start, end: start + 1.0, text: text.into() };
        assert_eq!(transcript(&[cue(0.4, "a"), cue(5.0, "b"), cue(20.0, "c")]), "[0] a b\n[20] c");
    }
}
