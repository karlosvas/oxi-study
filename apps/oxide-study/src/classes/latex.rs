//! LaTeX math (the KaTeX subset used in the class files) to Typst math.

const SYMBOLS: &[(&str, &str)] = &[
    ("cdot", "⋅"), ("times", "×"), ("div", "÷"), ("pm", "±"), ("mp", "∓"), ("ast", "∗"), ("star", "⋆"), ("circ", "∘"), ("bullet", "∙"),
    ("oplus", "⊕"), ("otimes", "⊗"), ("odot", "⊙"), ("imath", "𝚤"), ("jmath", "𝚥"), ("ominus", "⊖"), ("le", "≤"), ("leq", "≤"), ("leqslant", "⩽"), ("ge", "≥"), ("geq", "≥"),
    ("geqslant", "⩾"), ("ne", "≠"), ("neq", "≠"), ("ll", "≪"), ("gg", "≫"), ("approx", "≈"), ("sim", "∼"), ("simeq", "≃"), ("cong", "≅"),
    ("equiv", "≡"), ("propto", "∝"), ("mid", "∣"), ("nmid", "∤"), ("parallel", "∥"), ("perp", "⟂"), ("lt", "<"), ("gt", ">"),
    ("to", "→"), ("rightarrow", "→"), ("leftarrow", "←"), ("gets", "←"), ("leftrightarrow", "↔"), ("Rightarrow", "⇒"), ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"), ("implies", "⟹"), ("impliedby", "⟸"), ("iff", "⟺"), ("mapsto", "↦"), ("longrightarrow", "⟶"),
    ("longleftarrow", "⟵"), ("Longrightarrow", "⟹"), ("uparrow", "↑"), ("downarrow", "↓"), ("hookrightarrow", "↪"),
    ("rightleftharpoons", "⇌"), ("lnot", "¬"), ("neg", "¬"), ("land", "∧"), ("wedge", "∧"), ("lor", "∨"), ("vee", "∨"), ("veebar", "⊻"),
    ("forall", "∀"), ("exists", "∃"), ("nexists", "∄"), ("top", "⊤"), ("bot", "⊥"), ("vdash", "⊢"), ("models", "⊨"), ("therefore", "∴"),
    ("because", "∵"), ("in", "∈"), ("notin", "∉"), ("ni", "∋"), ("subset", "⊂"), ("subseteq", "⊆"), ("subsetneq", "⊊"), ("nsubseteq", "⊈"),
    ("supset", "⊃"), ("supseteq", "⊇"), ("cup", "∪"), ("cap", "∩"), ("setminus", "∖"), ("emptyset", "∅"), ("varnothing", "∅"),
    ("infty", "∞"), ("partial", "∂"), ("nabla", "∇"), ("sum", "∑"), ("prod", "∏"), ("coprod", "∐"), ("int", "∫"), ("iint", "∬"),
    ("oint", "∮"), ("bigcup", "⋃"), ("bigcap", "⋂"), ("bigvee", "⋁"), ("bigwedge", "⋀"), ("dots", "…"), ("ldots", "…"), ("cdots", "⋯"),
    ("vdots", "⋮"), ("ddots", "⋱"), ("prime", "′"), ("ell", "ℓ"), ("hbar", "ℏ"), ("Re", "ℜ"), ("Im", "ℑ"), ("aleph", "ℵ"), ("angle", "∠"),
    ("triangle", "△"), ("square", "□"), ("blacksquare", "■"), ("checkmark", "✓"), ("degree", "°"), ("langle", "⟨"), ("rangle", "⟩"),
    ("lfloor", "⌊"), ("rfloor", "⌋"), ("lceil", "⌈"), ("rceil", "⌉"), ("lvert", "|"), ("rvert", "|"), ("vert", "|"), ("lVert", "‖"),
    ("rVert", "‖"), ("Vert", "‖"), ("|", "‖"), ("lbrace", "\\{"), ("rbrace", "\\}"), ("{", "\\{"), ("}", "\\}"), ("lbrack", "\\["),
    ("rbrack", "\\]"), ("%", "%"), ("#", "\\#"), ("$", "\\$"), ("&", "\\&"), ("_", "\\_"), ("backslash", "\\\\"), ("colon", ":"),
    ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ϵ"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"),
    ("theta", "θ"), ("vartheta", "ϑ"), ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("pi", "π"),
    ("rho", "ρ"), ("varrho", "ϱ"), ("sigma", "σ"), ("varsigma", "ς"), ("tau", "τ"), ("upsilon", "υ"), ("phi", "ϕ"), ("varphi", "φ"),
    ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Gamma", "Γ"), ("Delta", "Δ"), ("Theta", "Θ"), ("Lambda", "Λ"), ("Xi", "Ξ"), ("Pi", "Π"),
    ("Sigma", "Σ"), ("Upsilon", "Υ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Omega", "Ω"),
    (" ", "space"), ("~", "space"), (",", "thin"), (":", "med"), (">", "med"), (";", "thick"), ("quad", "quad"), ("qquad", "wide"), ("!", ""),
    ("limits", ""), ("nolimits", ""), ("displaystyle", ""), ("textstyle", ""), ("big", ""), ("Big", ""), ("bigg", ""), ("Bigg", ""),
    ("bigl", ""), ("bigr", ""), ("Bigl", ""), ("Bigr", ""), ("bmod", "op(\"mod\")"),
];

const OPERATORS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "log", "ln", "lg", "exp", "det", "dim",
    "ker", "gcd", "deg", "arg", "hom", "Pr",
];
const LIMIT_OPERATORS: &[&str] = &["lim", "max", "min", "sup", "inf", "limsup", "liminf"];

const WRAPS: &[(&str, &str)] = &[
    ("boldsymbol", "bold"), ("mathbf", "bold"), ("bm", "bold"), ("textbf", "bold"), ("mathbb", "bb"), ("mathcal", "cal"), ("mathfrak", "frak"),
    ("mathsf", "sans"), ("mathtt", "mono"), ("mathit", "italic"), ("mathrm", "upright"), ("overline", "overline"), ("underline", "underline"),
    ("bar", "macron"), ("hat", "hat"), ("widehat", "hat"), ("tilde", "tilde"), ("widetilde", "tilde"), ("vec", "arrow"),
    ("overrightarrow", "arrow"), ("dot", "dot"), ("ddot", "dot.double"), ("cancel", "cancel"), ("boxed", "boxed"), ("overbrace", "overbrace"),
    ("underbrace", "underbrace"),
];

const DEPTH: usize = 40;

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Cmd(String),
    Char(char),
    Space,
}

fn lex(src: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut it = src.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            let mut name = String::new();
            while let Some(a) = it.next_if(char::is_ascii_alphabetic) {
                name.push(a);
            }
            if name.is_empty() {
                let Some(next) = it.next() else { break };
                name.push(if next.is_whitespace() { ' ' } else { next });
            }
            out.push(Tok::Cmd(name));
        } else if c.is_whitespace() {
            if out.last() != Some(&Tok::Space) {
                out.push(Tok::Space);
            }
        } else {
            out.push(Tok::Char(c));
        }
    }
    out
}

pub fn to_typst(src: &str) -> Result<String, String> {
    let mut p = Parser { toks: lex(src), at: 0, depth: 0 };
    let out = p.sequence(Stop::End, true)?;
    if p.at < p.toks.len() {
        return Err("sobra un cierre".into());
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq)]
enum Stop {
    End,
    Brace,
    Bracket,
    Right,
    Cell,
}

struct Parser {
    toks: Vec<Tok>,
    at: usize,
    depth: usize,
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn or_empty(s: String) -> String {
    if s.trim().is_empty() { "\"\"".into() } else { s }
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }

    fn skip_space(&mut self) {
        while self.peek() == Some(&Tok::Space) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(&Tok::Char(c));
        self.at += usize::from(hit);
        hit
    }

    fn stops(&self, stop: Stop) -> bool {
        match (stop, self.peek()) {
            (_, None) => true,
            (_, Some(Tok::Char('}'))) => true,
            (Stop::Bracket, Some(Tok::Char(']'))) => true,
            (Stop::Right | Stop::Cell, Some(Tok::Cmd(c))) if c == "right" || c == "end" => true,
            (Stop::Cell, Some(Tok::Char('&'))) => true,
            (Stop::Cell, Some(Tok::Cmd(c))) => c == "\\" || c == "cr",
            _ => false,
        }
    }

    fn sequence(&mut self, stop: Stop, top: bool) -> Result<String, String> {
        self.depth += 1;
        if self.depth > DEPTH {
            return Err("demasiados niveles".into());
        }
        let mut parts: Vec<String> = Vec::new();
        while !self.stops(stop) {
            if self.peek() == Some(&Tok::Space) {
                self.at += 1;
                continue;
            }
            let alone = top && parts.is_empty();
            let atom = self.atom(alone)?;
            let atom = self.scripts(atom)?;
            if !atom.is_empty() {
                parts.push(atom);
            }
        }
        self.depth -= 1;
        // A space next to a quoted text would be drawn, besides the ones that the text already has.
        let mut out = String::new();
        for p in parts {
            if !out.is_empty() && !out.ends_with('"') && !p.starts_with('"') {
                out.push(' ');
            }
            out.push_str(&p);
        }
        Ok(out)
    }

    fn scripts(&mut self, base: String) -> Result<String, String> {
        let (mut sub, mut sup, mut primes) = (None, None, 0);
        loop {
            let mark = self.at;
            self.skip_space();
            if self.eat('_') {
                sub = Some(self.argument()?);
            } else if self.eat('^') {
                sup = Some(self.argument()?);
            } else if self.eat('\'') {
                primes += 1;
            } else {
                if sub.is_none() && sup.is_none() && primes == 0 {
                    self.at = mark;
                }
                break;
            }
        }
        if sub.is_none() && sup.is_none() && primes == 0 {
            return Ok(base);
        }
        let mut out = or_empty(base);
        if let Some(s) = sub {
            out.push_str(&format!("_({})", or_empty(s)));
        }
        let sup = match (sup, "′".repeat(primes)) {
            (None, p) if p.is_empty() => None,
            (None, p) => Some(p),
            (Some(s), p) => Some(format!("{p} {s}")),
        };
        if let Some(s) = sup {
            out.push_str(&format!("^({})", or_empty(s)));
        }
        Ok(out)
    }

    fn argument(&mut self) -> Result<String, String> {
        self.skip_space();
        match self.peek() {
            None | Some(Tok::Char('}')) => Err("falta un argumento".into()),
            Some(Tok::Char(c)) if c.is_ascii_digit() => {
                let c = *c;
                self.at += 1;
                Ok(c.to_string())
            }
            _ => self.atom(false),
        }
    }

    fn raw_group(&mut self) -> Result<String, String> {
        self.skip_space();
        if !self.eat('{') {
            return Err("falta una llave".into());
        }
        let (mut out, mut open) = (String::new(), 1);
        while let Some(t) = self.toks.get(self.at).cloned() {
            self.at += 1;
            match t {
                Tok::Char('{') => open += 1,
                Tok::Char('}') => {
                    open -= 1;
                    if open == 0 {
                        return Ok(out);
                    }
                }
                Tok::Char('~') | Tok::Space => out.push(' '),
                Tok::Char('$') => {}
                Tok::Char(c) => out.push(c),
                Tok::Cmd(c) => match SYMBOLS.iter().find(|(k, _)| *k == c) {
                    Some((_, "space" | "thin" | "med" | "thick" | "quad" | "wide")) => out.push(' '),
                    Some((_, s)) => out.push_str(s.trim_start_matches('\\')),
                    None => {}
                },
            }
        }
        Err("falta cerrar una llave".into())
    }

    fn number(&mut self, first: char) -> String {
        let mut out = String::from(first);
        loop {
            let ahead = |i: usize| match self.toks.get(self.at + i) {
                Some(Tok::Char(c)) => *c,
                _ => ' ',
            };
            if ahead(0).is_ascii_digit() {
                out.push(ahead(0));
                self.at += 1;
            } else if ahead(0) == '.' && ahead(1).is_ascii_digit() {
                out.push('.');
                self.at += 1;
            } else if ahead(0) == '{' && ahead(1) == ',' && ahead(2) == '}' && ahead(3).is_ascii_digit() {
                out.push(',');
                self.at += 3;
            } else {
                break;
            }
        }
        if out.contains(',') { quote(&out) } else { out }
    }

    fn delimiter(&mut self) -> Result<String, String> {
        self.skip_space();
        let t = self.peek().cloned().ok_or("falta un delimitador")?;
        self.at += 1;
        Ok(match t {
            Tok::Char('.') => String::new(),
            Tok::Char(c @ ('(' | ')' | '[' | ']' | '/')) => format!("\\{c}"),
            Tok::Char('<') => "⟨".into(),
            Tok::Char('>') => "⟩".into(),
            Tok::Char(c) => c.to_string(),
            Tok::Cmd(c) => symbol(&c).ok_or_else(|| format!("no conozco \\{c}"))?.to_string(),
            Tok::Space => String::new(),
        })
    }

    fn atom(&mut self, alone: bool) -> Result<String, String> {
        let Some(t) = self.peek().cloned() else { return Err("falta algo al final".into()) };
        self.at += 1;
        let c = match t {
            Tok::Space => return Ok(String::new()),
            Tok::Cmd(name) => return self.command(&name, alone),
            Tok::Char(c) => c,
        };
        Ok(match c {
            '{' => {
                let inner = self.sequence(Stop::Brace, false)?;
                if !self.eat('}') {
                    return Err("falta cerrar una llave".into());
                }
                inner
            }
            '0'..='9' => self.number(c),
            '(' | '[' => format!("class(\"opening\", \\{c})"),
            ')' | ']' => format!("class(\"closing\", \\{c})"),
            '/' | ',' | ';' | '#' | '"' | '$' | '`' => format!("\\{c}"),
            '_' | '^' | '\'' => {
                self.at -= 1;
                String::new()
            }
            '&' => return Err("hay un & fuera de una tabla".into()),
            '~' => "space".into(),
            '-' => "−".into(),
            '*' => "∗".into(),
            c => c.to_string(),
        })
    }

    fn command(&mut self, name: &str, alone: bool) -> Result<String, String> {
        if let Some(s) = symbol(name) {
            return Ok(s.to_string());
        }
        if OPERATORS.contains(&name) {
            return Ok(format!("op(\"{name}\")"));
        }
        if LIMIT_OPERATORS.contains(&name) {
            return Ok(format!("op(\"{name}\", limits: #true)"));
        }
        if let Some((_, f)) = WRAPS.iter().find(|(k, _)| *k == name) {
            let arg = or_empty(self.argument()?);
            return Ok(match *f {
                "macron" => format!("overline({arg})"),
                "boxed" => format!("#box(stroke: 0.6pt + ink, inset: 3pt)[$ {arg} $]"),
                f => format!("{f}({arg})"),
            });
        }
        match name {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let (a, b) = (or_empty(self.argument()?), or_empty(self.argument()?));
                Ok(format!("frac({a}, {b})"))
            }
            "binom" | "dbinom" | "tbinom" => {
                let (a, b) = (or_empty(self.argument()?), or_empty(self.argument()?));
                Ok(format!("binom({a}, {b})"))
            }
            "sqrt" => {
                self.skip_space();
                if self.eat('[') {
                    let n = or_empty(self.sequence(Stop::Bracket, false)?);
                    if !self.eat(']') {
                        return Err("falta cerrar el índice de la raíz".into());
                    }
                    return Ok(format!("root({n}, {})", or_empty(self.argument()?)));
                }
                Ok(format!("sqrt({})", or_empty(self.argument()?)))
            }
            "text" | "textrm" | "textit" | "mbox" | "textnormal" => Ok(quote(&self.raw_group()?)),
            "operatorname" => {
                self.eat('*');
                Ok(format!("op({})", quote(&self.raw_group()?)))
            }
            "pmod" => Ok(format!("quad \\( op(\"mod\") {} \\)", self.argument()?)),
            "overset" | "stackrel" => {
                let (a, b) = (or_empty(self.argument()?), or_empty(self.argument()?));
                Ok(format!("limits({b})^({a})"))
            }
            "underset" => {
                let (a, b) = (or_empty(self.argument()?), or_empty(self.argument()?));
                Ok(format!("limits({b})_({a})"))
            }
            "xrightarrow" => Ok(format!("limits(⟶)^({})", or_empty(self.argument()?))),
            "not" => Ok(format!("cancel({})", or_empty(self.argument()?))),
            "color" | "textcolor" => {
                self.raw_group()?;
                if name == "color" { Ok(String::new()) } else { self.argument() }
            }
            "phantom" => Ok(format!("#hide[$ {} $]", self.argument()?)),
            "left" => {
                let open = self.delimiter()?;
                let inner = self.sequence(Stop::Right, false)?;
                if self.peek() != Some(&Tok::Cmd("right".into())) {
                    return Err("falta \\right".into());
                }
                self.at += 1;
                let close = self.delimiter()?;
                Ok(format!("lr({open} {inner} {close})"))
            }
            "middle" => Ok(format!("mid({})", self.delimiter()?)),
            "begin" => self.environment(alone),
            "hline" => Ok(String::new()),
            other => Err(format!("no conozco \\{other}")),
        }
    }

    fn environment(&mut self, alone: bool) -> Result<String, String> {
        let env = self.raw_group()?;
        let env = env.trim_end_matches('*').to_string();
        let spec = if env == "array" { self.raw_group()? } else { String::new() };
        let mut rows: Vec<Vec<String>> = vec![Vec::new()];
        let mut lines: Vec<usize> = Vec::new();
        loop {
            self.skip_space();
            if self.peek() == Some(&Tok::Cmd("hline".into())) {
                self.at += 1;
                lines.push(rows.len() - 1);
                continue;
            }
            let cell = self.sequence(Stop::Cell, false)?;
            if let Some(row) = rows.last_mut() {
                row.push(cell);
            }
            match self.peek().cloned() {
                Some(Tok::Char('&')) => self.at += 1,
                Some(Tok::Cmd(c)) if c == "\\" || c == "cr" => {
                    self.at += 1;
                    rows.push(Vec::new());
                }
                Some(Tok::Cmd(c)) if c == "end" => {
                    self.at += 1;
                    self.raw_group()?;
                    break;
                }
                _ => return Err(format!("{env} no se cierra")),
            }
        }
        if rows.last().is_some_and(|r| r.iter().all(String::is_empty)) {
            rows.pop();
        }
        let cells = |sep: &str| rows.iter().map(|r| r.iter().map(|c| or_empty(c.clone())).collect::<Vec<_>>().join(sep)).collect::<Vec<_>>();
        let delim = match env.as_str() {
            "aligned" | "align" | "gathered" | "gather" | "split" | "alignedat" | "eqnarray" => {
                let raw: Vec<String> = rows.iter().map(|r| r.join(" & ")).collect();
                self.skip_space();
                if alone && self.at == self.toks.len() {
                    return Ok(raw.join(" \\ "));
                }
                let raw: Vec<String> = raw.iter().map(|r| format!("display({r})")).collect();
                let raw = if raw.iter().any(|r| r.contains('&')) { rows.iter().map(|r| r.join(" & ")).collect() } else { raw };
                return Ok(format!("mat(delim: #none, row-gap: #0.5em, {})", raw.join("; ")));
            }
            "cases" => return Ok(format!("cases({})", cells(" & quad ").join(", "))),
            "pmatrix" => "\"(\"",
            "bmatrix" => "\"[\"",
            "Bmatrix" => "\"{\"",
            "vmatrix" => "\"|\"",
            "Vmatrix" => "\"‖\"",
            "matrix" | "array" | "smallmatrix" => "#none",
            other => return Err(format!("no conozco el entorno {other}")),
        };
        let mut options = format!("delim: {delim}");
        let columns: Vec<char> = spec.chars().filter(|c| matches!(c, 'l' | 'c' | 'r')).collect();
        if !columns.is_empty() && columns.iter().all(|c| *c == columns[0]) && columns[0] != 'c' {
            options.push_str(if columns[0] == 'r' { ", align: #right" } else { ", align: #left" });
        }
        let vline = spec.split('|').next().map(|s| s.chars().filter(|c| c.is_alphabetic()).count()).filter(|n| spec.contains('|') && *n > 0 && *n < columns.len());
        let hline = lines.into_iter().find(|n| *n > 0 && *n < rows.len());
        match (hline, vline) {
            (None, None) => {}
            (h, v) => {
                let h = h.map(|n| format!("hline: {n}, ")).unwrap_or_default();
                let v = v.map(|n| format!("vline: {n}, ")).unwrap_or_default();
                options.push_str(&format!(", augment: #({h}{v}stroke: 0.6pt + ink)"));
            }
        }
        Ok(format!("mat({options}, {})", cells(", ").join("; ")))
    }
}

fn symbol(name: &str) -> Option<&'static str> {
    SYMBOLS.iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typeset::Typesetter;

    #[test]
    fn everything_converted_compiles() {
        let ts = Typesetter::new();
        for f in [
            r"d \mid a \iff a = d \cdot q \text{ para algún entero } q",
            r"3 \nmid 8, \ \boldsymbol{\sqrt{n}}",
            r"10 = 4 \cdot 2{,}5",
            r"a \equiv b \pmod{n}",
            r"\frac{f(a, b)}{[0, 1)}",
            r"\left(\begin{array}{ccc|c} 1&1&1&6\\ 0&1&-1&-1\\ 0&0&3&9 \end{array}\right)",
            r"\left\{\begin{aligned} x + y &= 1\\ x - y &= 2 \end{aligned}\right.",
            r"\begin{aligned} x + y &= 1\\ x - y &= 2 \end{aligned}",
            r"\begin{array}{rr} 9&1\\ \hline 5&\frac{5}{2} \end{array}",
            r"\operatorname{rg}(A \mid b) < x_1'^2 + \sum_{i=1}^{n} i",
            r"\sqrt[3]{x} \begin{cases} 1 & x > 0 \\ 0 & \text{si no} \end{cases}",
            r"\vec{v} \not= \overline{AB}, \lim_{x \to 0} \binom{n}{k}",
        ] {
            let t = to_typst(f).unwrap_or_else(|e| panic!("{f}: {e}"));
            for s in [format!("${t}$"), format!("$ {t} $")] {
                ts.check(&s).unwrap_or_else(|e| panic!("{f}\n{s}\n{e}"));
            }
        }
    }

    #[test]
    fn bad_latex_is_an_error() {
        for f in [r"\frac{1}", r"{a", r"a}", r"\loquesea{x}", r"\left( a", r"\begin{aligned} a", "a & b"] {
            assert!(to_typst(f).is_err(), "{f}");
        }
        assert!(to_typst(&"{".repeat(5000)).is_err());
    }
}
