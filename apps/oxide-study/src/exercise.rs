use crate::frac::Frac;
use crate::rng::Rng;

pub const TOLERANCE: f64 = 0.02;

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Choice(usize),
    Values(Vec<Frac>),
    Bits(Vec<bool>),
    Approx(Vec<f64>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

impl Grid {
    pub fn matrix(name: &str, rows: Vec<Vec<String>>) -> Grid {
        Grid { name: name.into(), rows }
    }

    pub fn of_ints(name: &str, m: &[Vec<i64>]) -> Grid {
        Grid::matrix(name, m.iter().map(|r| r.iter().map(|v| v.to_string()).collect()).collect())
    }

    pub fn of_bits(name: &str, m: &[Vec<bool>]) -> Grid {
        Grid::matrix(name, m.iter().map(|r| r.iter().map(|b| if *b { "1" } else { "0" }.to_string()).collect()).collect())
    }

    pub fn typst(&self) -> String {
        let body = mat_body(&self.rows);
        if self.name.is_empty() { format!("mat({body})") } else { format!("{} = mat({body})", self.name) }
    }
}

pub fn mat_body(rows: &[Vec<String>]) -> String {
    rows.iter().map(|r| r.join(", ")).collect::<Vec<_>>().join("; ")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exercise {
    pub prompt: String,
    pub math: String,
    pub grids: Vec<Grid>,
    pub answer: Answer,
    pub options: Vec<String>,
    pub labels: Vec<String>,
    pub units: Vec<String>,
    pub cols: usize,
    pub solution: String,
    pub distractors: Vec<String>,
}

impl Exercise {
    pub fn new(prompt: impl Into<String>, answer: Answer) -> Exercise {
        let cols = match &answer {
            Answer::Values(v) => v.len().max(1),
            Answer::Bits(b) => b.len().max(1),
            Answer::Approx(v) => v.len().max(1),
            Answer::Choice(_) => 1,
        };
        Exercise {
            prompt: prompt.into(),
            math: String::new(),
            grids: Vec::new(),
            answer,
            options: Vec::new(),
            labels: Vec::new(),
            units: Vec::new(),
            cols,
            solution: String::new(),
            distractors: Vec::new(),
        }
    }

    pub fn choice(prompt: impl Into<String>, options: &[&str], correct: usize) -> Exercise {
        let mut e = Exercise::new(prompt, Answer::Choice(correct));
        e.options = options.iter().map(|s| s.to_string()).collect();
        e
    }

    pub fn choice_owned(prompt: impl Into<String>, options: Vec<String>, correct: usize) -> Exercise {
        let mut e = Exercise::new(prompt, Answer::Choice(correct));
        e.options = options;
        e
    }

    pub fn value(prompt: impl Into<String>, v: impl Into<Frac>) -> Exercise {
        Exercise::new(prompt, Answer::Values(vec![v.into()]))
    }

    pub fn approx(prompt: impl Into<String>, v: f64, label: &str, unit: &str) -> Exercise {
        Exercise::new(prompt, Answer::Approx(vec![v])).labels(&[label]).units(&[unit])
    }

    pub fn math(mut self, m: impl Into<String>) -> Exercise {
        self.math = m.into();
        self
    }

    pub fn grid(mut self, g: Grid) -> Exercise {
        self.grids.push(g);
        self
    }

    pub fn labels(mut self, l: &[&str]) -> Exercise {
        self.labels = l.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn units(mut self, u: &[&str]) -> Exercise {
        self.units = u.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn cols(mut self, c: usize) -> Exercise {
        self.cols = c.max(1);
        self
    }

    pub fn solution(mut self, s: impl Into<String>) -> Exercise {
        self.solution = s.into();
        self
    }

    pub fn distractors(mut self, d: Vec<String>) -> Exercise {
        self.distractors = d;
        self
    }

    pub fn statement(&self) -> String {
        let mut out = self.prompt.clone();
        if !self.math.is_empty() {
            let parts = top_level_split(&self.math, ", quad ");
            if parts.len() > 1 {
                let inline: Vec<String> = parts.iter().map(|p| format!("#box[${p}$]")).collect();
                out.push_str(&format!("\n\n#align(center)[{}]", inline.join(" #h(1.3em, weak: true) ")));
            } else {
                out.push_str(&format!("\n\n$ {} $", self.math));
            }
        }
        if !self.grids.is_empty() {
            let g: Vec<String> = self.grids.iter().map(Grid::typst).collect();
            out.push_str(&format!("\n\n$ {} $", g.join(" quad ")));
        }
        out
    }

    pub fn slots(&self) -> usize {
        match &self.answer {
            Answer::Values(v) => v.len(),
            Answer::Bits(b) => b.len(),
            Answer::Approx(v) => v.len(),
            Answer::Choice(_) => 0,
        }
    }

    pub fn check_values(&self, inputs: &[String]) -> bool {
        let Answer::Values(expected) = &self.answer else { return false };
        inputs.len() == expected.len() && inputs.iter().zip(expected).all(|(s, e)| Frac::parse(s).is_some_and(|v| v == *e))
    }

    pub fn check_approx(&self, inputs: &[String]) -> bool {
        let Answer::Approx(expected) = &self.answer else { return false };
        inputs.len() == expected.len()
            && inputs.iter().zip(expected).all(|(s, e)| parse_sci(s).is_some_and(|v| close(v, *e)))
    }

    pub fn check_bits(&self, bits: &[bool]) -> bool {
        matches!(&self.answer, Answer::Bits(b) if b.as_slice() == bits)
    }

    pub fn check_choice(&self, i: usize) -> bool {
        matches!(self.answer, Answer::Choice(c) if c == i)
    }

    pub fn check_inputs(&self, inputs: &[String]) -> bool {
        match self.answer {
            Answer::Approx(_) => self.check_approx(inputs),
            _ => self.check_values(inputs),
        }
    }

    pub fn answer_text(&self) -> String {
        match &self.answer {
            Answer::Choice(i) => self.options.get(*i).cloned().unwrap_or_default(),
            Answer::Values(v) => values_text(v, &self.labels, self.cols),
            Answer::Bits(b) => {
                let v: Vec<Frac> = b.iter().map(|x| Frac::int(i64::from(*x))).collect();
                values_text(&v, &[], self.cols)
            }
            Answer::Approx(v) => approx_text(v, &self.labels, &self.units),
        }
    }

    pub fn input_text(&self, inputs: &[String]) -> String {
        match &self.answer {
            Answer::Approx(_) => {
                let v: Vec<f64> = inputs.iter().map(|s| parse_sci(s).unwrap_or(f64::NAN)).collect();
                if v.iter().any(|x| x.is_nan()) { "—".into() } else { approx_text(&v, &self.labels, &self.units) }
            }
            _ => values_text(&inputs.iter().map(|s| Frac::parse(s).unwrap_or(Frac::ZERO)).collect::<Vec<_>>(), &self.labels, self.cols),
        }
    }

    pub fn as_multiple_choice(&self, rng: &mut Rng) -> (Vec<String>, usize) {
        if let Answer::Choice(c) = self.answer {
            return (self.options.clone(), c);
        }
        let correct = self.answer_text();
        let mut wrong: Vec<String> = Vec::new();
        for d in &self.distractors {
            if *d != correct && !wrong.contains(d) {
                wrong.push(d.clone());
            }
        }
        rng.shuffle(&mut wrong);
        wrong.truncate(3);
        let mut options = wrong;
        options.push(correct.clone());
        rng.shuffle(&mut options);
        let idx = options.iter().position(|o| *o == correct).unwrap_or(0);
        (options, idx)
    }
}

fn top_level_split<'a>(s: &'a str, sep: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let (mut depth, mut quoted, mut start) = (0i32, false, 0);
    let mut i = 0;
    while i < s.len() {
        let c = s.as_bytes()[i];
        match c {
            b'"' => quoted = !quoted,
            b'(' | b'[' | b'{' if !quoted => depth += 1,
            b')' | b']' | b'}' if !quoted => depth -= 1,
            _ => {}
        }
        if depth == 0 && !quoted && s.as_bytes()[i..].starts_with(sep.as_bytes()) {
            parts.push(&s[start..i]);
            i += sep.len();
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(&s[start..]);
    parts
}

pub fn close(v: f64, e: f64) -> bool {
    if e == 0.0 { v.abs() < 1e-9 } else { ((v - e) / e).abs() <= TOLERANCE }
}

pub fn parse_sci(s: &str) -> Option<f64> {
    let t: String = s
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '−' => '-',
            ',' => '.',
            other => other,
        })
        .collect();
    let t = t.replace("·10^", "e").replace("×10^", "e").replace("x10^", "e").replace('E', "e");
    if t.is_empty() || t.ends_with('e') {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

pub fn sci_input(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let exp = v.abs().log10().floor() as i32;
    if (-2..=4).contains(&exp) {
        return format!("{v:.4}").replace('.', ",");
    }
    let m = v / 10f64.powi(exp);
    format!("{m:.4}·10^{exp}").replace('.', ",")
}

pub fn sci(v: f64) -> String {
    sci_digits(v, 3)
}

pub fn sci_digits(v: f64, digits: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v < 0.0 {
        return format!("-{}", sci_digits(-v, digits));
    }
    let exp = v.abs().log10().floor() as i32;
    if (-2..=4).contains(&exp) {
        let decimals = (digits as i32 - 1 - exp).clamp(0, 6) as usize;
        let s = format!("{v:.decimals$}");
        let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
        return if s.contains('.') { format!("\"{}\"", s.replace('.', ",")) } else { s };
    }
    let mut m = v / 10f64.powi(exp);
    let mut exp = exp;
    let decimals = digits.saturating_sub(1);
    if format!("{:.decimals$}", m.abs()).starts_with("10") {
        m /= 10.0;
        exp += 1;
    }
    let ms = format!("{m:.decimals$}");
    let ms = if ms.contains('.') { ms.trim_end_matches('0').trim_end_matches('.').to_string() } else { ms };
    let ms = if ms.contains('.') { format!("\"{}\"", ms.replace('.', ",")) } else { ms };
    if ms == "1" { format!("10^({exp})") } else { format!("{ms} dot 10^({exp})") }
}

pub fn unit(u: &str) -> String {
    if u.is_empty() { String::new() } else { format!(" upright(\"{u}\")") }
}

pub fn approx_text(v: &[f64], labels: &[String], units: &[String]) -> String {
    let parts: Vec<String> = v
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let u = units.get(i).map(|u| unit(u)).unwrap_or_default();
            match labels.get(i) {
                Some(l) if !l.is_empty() => format!("{l} = {}{u}", sci(*x)),
                _ => format!("{}{u}", sci(*x)),
            }
        })
        .collect();
    format!("${}$", parts.join(", quad "))
}

pub fn values_text(v: &[Frac], labels: &[String], cols: usize) -> String {
    if !labels.is_empty() && labels.len() == v.len() {
        let parts: Vec<String> = labels.iter().zip(v).map(|(l, x)| format!("{l} = {}", x.typst())).collect();
        return format!("${}$", parts.join(", quad "));
    }
    if v.len() > 1 && cols > 1 && cols < v.len() {
        let rows: Vec<Vec<String>> = v.chunks(cols).map(|r| r.iter().map(|x| x.typst()).collect()).collect();
        return format!("$mat({})$", mat_body(&rows));
    }
    format!("${}$", v.iter().map(|x| x.typst()).collect::<Vec<_>>().join(", "))
}

pub fn int_distractors(v: i64, rng: &mut Rng, extra: &[i64]) -> Vec<String> {
    let mut c: Vec<i64> = extra.to_vec();
    c.extend([v + 1, v - 1, v + 2, v - 2, -v, v * 2, v + rng.range(3, 6), v - rng.range(3, 6)]);
    let mut out: Vec<String> = Vec::new();
    for x in c {
        let s = format!("${x}$");
        if x != v && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

pub fn bits_distractors(b: &[bool], cols: usize, rng: &mut Rng) -> Vec<String> {
    (0..4)
        .map(|k| {
            let mut w = b.to_vec();
            let i = rng.below(w.len());
            w[i] = !w[i];
            if k % 2 == 1 {
                let j = rng.below(w.len());
                if j != i {
                    w[j] = !w[j];
                }
            }
            let v: Vec<Frac> = w.iter().map(|x| Frac::int(i64::from(*x))).collect();
            values_text(&v, &[], cols)
        })
        .collect()
}

pub fn frac_distractors(v: Frac, extra: &[Frac]) -> Vec<String> {
    let mut c: Vec<Frac> = extra.to_vec();
    c.extend([v + Frac::ONE, v - Frac::ONE, -v, v * Frac::int(2)]);
    if !v.is_zero() {
        c.push(v.recip());
    }
    let mut out: Vec<String> = Vec::new();
    for x in c {
        let s = format!("${}$", x.typst());
        if x != v && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

pub fn approx_distractors(v: f64, label: &str, unit: &str, factors: &[f64]) -> Vec<String> {
    let l = [label.to_string()];
    let u = [unit.to_string()];
    let mut out: Vec<String> = Vec::new();
    for f in factors {
        let s = approx_text(&[v * f], &l, &u);
        if s != approx_text(&[v], &l, &u) && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_values_with_equivalent_input() {
        let e = Exercise::new("x", Answer::Values(vec![Frac::new(1, 2), Frac::int(-3)]));
        assert!(e.check_values(&["2/4".into(), "−3".into()]));
        assert!(e.check_values(&["0,5".into(), "-3".into()]));
        assert!(!e.check_values(&["1/2".into()]));
        assert!(!e.check_values(&["1/2".into(), "3".into()]));
    }

    #[test]
    fn approximate_answers_and_scientific_notation() {
        let e = Exercise::approx("x", 8.99e9, "F", "N");
        assert!(e.check_approx(&["8,99·10^9".into()]));
        assert!(e.check_approx(&["9e9".into()]));
        assert!(!e.check_approx(&["8,5·10^9".into()]));
        assert_eq!(parse_sci("−1,5·10^−3"), Some(-1.5e-3));
        assert_eq!(parse_sci("2,5"), Some(2.5));
        assert_eq!(parse_sci("3·10^"), None);
        for v in [1.234e-7, 5.0, 0.0421, 12345.0, -3.3e6] {
            assert!(close(parse_sci(&sci_input(v)).unwrap(), v), "{v}");
        }
        assert_eq!(sci(1.234e-7), "\"1,23\" dot 10^(-7)");
        assert_eq!(sci(0.5), "\"0,5\"");
        assert_eq!(sci(1500.0), "1500");
        assert_eq!(sci(9.999e5), "10^(6)");
    }

    #[test]
    fn multiple_choice_contains_answer_once() {
        let mut rng = Rng::new(3);
        let e = Exercise::value("x", 7).distractors(int_distractors(7, &mut rng, &[]));
        let (opts, i) = e.as_multiple_choice(&mut rng);
        assert_eq!(opts.len(), 4);
        assert_eq!(opts[i], "$7$");
        assert_eq!(opts.iter().filter(|o| *o == "$7$").count(), 1);
    }

    #[test]
    fn matrix_answer_text() {
        let v: Vec<Frac> = [1, 2, 3, 4].into_iter().map(Frac::int).collect();
        let e = Exercise::new("x", Answer::Values(v)).cols(2);
        assert_eq!(e.answer_text(), "$mat(1, 2; 3, 4)$");
    }
}
