//! The HTML + LaTeX of the class files to Typst markup.

use super::latex;

#[derive(Debug)]
enum Node {
    Text(String),
    Math(String, bool),
    El(String, bool, Vec<Node>),
}

const VOID: &[&str] = &["br", "hr", "img", "input", "wbr"];
const INLINE: &[&str] = &["b", "strong", "i", "em", "u", "s", "del", "code", "span", "sub", "sup", "small", "a", "br"];

fn entity(name: &str) -> Option<String> {
    Some(match name {
        "amp" => "&".into(),
        "lt" => "<".into(),
        "gt" => ">".into(),
        "quot" => "\"".into(),
        "apos" => "'".into(),
        "nbsp" => "\u{a0}".into(),
        _ => {
            let n = name.strip_prefix('#')?;
            let code = match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok()?,
                None => n.parse().ok()?,
            };
            char::from_u32(code)?.to_string()
        }
    })
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        match rest.find(';').filter(|j| *j < 10).and_then(|j| entity(&rest[1..j]).map(|e| (j, e))) {
            Some((j, e)) => {
                out.push_str(&e);
                rest = &rest[j + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

fn parse(src: &str) -> Vec<Node> {
    let mut stack: Vec<(String, bool, Vec<Node>)> = vec![(String::new(), false, Vec::new())];
    fn push(stack: &mut [(String, bool, Vec<Node>)], n: Node) {
        if let Some(top) = stack.last_mut() {
            top.2.push(n);
        }
    }
    fn close(stack: &mut Vec<(String, bool, Vec<Node>)>) {
        if stack.len() > 1
            && let Some((tag, muted, kids)) = stack.pop()
        {
            push(stack, Node::El(tag, muted, kids));
        }
    }
    let mut rest = src;
    let mut text = String::new();
    while let Some(c) = rest.chars().next() {
        if c == '$' {
            let block = rest.starts_with("$$");
            let mark = if block { "$$" } else { "$" };
            let body = &rest[mark.len()..];
            if let Some(end) = body.find(mark).filter(|e| *e > 0) {
                push(&mut stack, Node::Text(unescape(&std::mem::take(&mut text))));
                push(&mut stack, Node::Math(unescape(&body[..end]), block));
                rest = &body[end + mark.len()..];
                continue;
            }
        }
        let tag_like = c == '<' && rest[1..].starts_with(|n: char| n.is_ascii_alphabetic() || n == '/' || n == '!');
        if let Some(end) = rest.find('>').filter(|_| tag_like) {
            push(&mut stack, Node::Text(unescape(&std::mem::take(&mut text))));
            let inner = &rest[1..end];
            rest = &rest[end + 1..];
            let closing = inner.starts_with('/');
            let name: String = inner.trim_start_matches('/').chars().take_while(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
            if closing {
                if stack.iter().skip(1).any(|s| s.0 == name) {
                    while stack.last().is_some_and(|s| s.0 != name) {
                        close(&mut stack);
                    }
                    close(&mut stack);
                }
            } else if VOID.contains(&name.as_str()) {
                push(&mut stack, Node::El(name, false, Vec::new()));
            } else if !name.is_empty() && stack.len() < 40 {
                let same = |s: &(String, bool, Vec<Node>)| match name.as_str() {
                    "td" | "th" => matches!(s.0.as_str(), "td" | "th"),
                    "li" | "p" | "tr" => s.0 == name,
                    _ => false,
                };
                if stack.last().is_some_and(same) {
                    close(&mut stack);
                }
                stack.push((name, inner.contains("mut"), Vec::new()));
            }
            continue;
        }
        text.push(c);
        rest = &rest[c.len_utf8()..];
    }
    push(&mut stack, Node::Text(unescape(&text)));
    while stack.len() > 1 {
        close(&mut stack);
    }
    stack.pop().map(|s| s.2).unwrap_or_default()
}

fn literal(s: &str) -> String {
    let mut flat = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_whitespace() && c != '\u{a0}' {
            if !flat.ends_with(' ') {
                flat.push(' ');
            }
        } else {
            flat.push(c);
        }
    }
    if flat.is_empty() { flat } else { format!("#\"{}\";", flat.replace('\\', "\\\\").replace('"', "\\\"")) }
}

struct Writer<'a> {
    soft: &'a str,
    valid: &'a dyn Fn(&str) -> bool,
}

impl Writer<'_> {
    fn math(&self, tex: &str, block: bool) -> String {
        let done = latex::to_typst(tex).map(|t| if block { format!("$ {t} $") } else { format!("${t}$") });
        match done {
            Ok(t) if (self.valid)(&t) => t,
            _ => format!("#raw({});", quoted(tex)),
        }
    }

    fn all(&self, nodes: &[Node]) -> String {
        nodes.iter().map(|n| self.one(n)).collect()
    }

    fn one(&self, node: &Node) -> String {
        let (tag, muted, kids) = match node {
            Node::Text(s) => return literal(s),
            Node::Math(tex, block) => return self.math(tex, *block),
            Node::El(tag, muted, kids) => (tag.as_str(), *muted, kids),
        };
        let items = |names: &[&str]| -> String {
            kids.iter()
                .filter_map(|k| match k {
                    Node::El(t, _, inner) if names.contains(&t.as_str()) => Some(format!("[{}],", self.all(inner))),
                    _ => None,
                })
                .collect()
        };
        let body = || self.all(kids);
        let out = match tag {
            "script" | "style" | "img" | "input" => return String::new(),
            "br" => return "#linebreak();".into(),
            "hr" => return "\n\n#line(length: 100%, stroke: 0.6pt + rule)\n\n".into(),
            "b" | "strong" | "summary" => format!("#strong[{}];", body()),
            "i" | "em" => format!("#emph[{}];", body()),
            "u" => format!("#underline[{}];", body()),
            "s" | "del" => format!("#strike[{}];", body()),
            "sub" => format!("#sub[{}];", body()),
            "sup" => format!("#super[{}];", body()),
            "code" => format!("#box(fill: rule, radius: 2.5pt, inset: (x: 3pt), outset: (y: 1pt), text(font: (\"DejaVu Sans Mono\", \"DejaVu Sans\"), size: 0.88em)[{}]);", body()),
            "ul" => format!("\n\n#list(tight: false, {})\n\n", items(&["li"])),
            "ol" => format!("\n\n#enum(tight: false, {})\n\n", items(&["li"])),
            "table" => self.table(kids),
            t if INLINE.contains(&t) => body(),
            _ => format!("\n\n{}\n\n", body()),
        };
        if muted { format!("\n#[#set text(fill: rgb(\"{}\"));{out}];", self.soft) } else { out }
    }

    fn table(&self, kids: &[Node]) -> String {
        fn rows<'n>(nodes: &'n [Node], out: &mut Vec<&'n [Node]>) {
            for n in nodes {
                if let Node::El(t, _, inner) = n {
                    if t == "tr" { out.push(inner) } else { rows(inner, out) }
                }
            }
        }
        let mut found = Vec::new();
        rows(kids, &mut found);
        let table: Vec<Vec<String>> = found
            .iter()
            .map(|r| {
                r.iter()
                    .filter_map(|c| match c {
                        Node::El(t, _, inner) if t == "th" => Some(format!("[#strong[{}]]", self.all(inner))),
                        Node::El(t, _, inner) if t == "td" => Some(format!("[{}]", self.all(inner))),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        let columns = table.iter().map(Vec::len).max().unwrap_or(0);
        if columns == 0 {
            return String::new();
        }
        let cells: Vec<String> = table.into_iter().flat_map(|mut r| {
            r.resize(columns, "[]".into());
            r
        }).collect();
        format!("\n\n#fit(table(columns: {columns}, {}))\n\n", cells.join(", "))
    }
}

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

const SETUP: &str = r##"#set par(leading: 0.3em, spacing: 0.98em)
#set list(marker: text(fill: accent)[•], spacing: 0.6em, body-indent: 7pt)
#set enum(numbering: n => text(fill: accent)[#n.], spacing: 0.6em, body-indent: 6pt)
#set table(stroke: none, inset: (x: 6.5pt, y: 3.4pt))
#show table: set text(size: 0.87em)
#show math.equation: set text(size: 1.06em)
#show math.equation.where(block: true): set align(left)
#let fit(it) = layout(size => { let w = measure(it).width; if w > size.width { scale(size.width / w * 100%, reflow: true, it) } else { it } })
"##;

/// `before` is Typst that goes in the first line. `soft` is the color of muted text (`#rrggbb`). `valid` says whether a formula compiles; the ones that do not are shown as written.
pub fn to_typst(before: &str, html: &str, soft: &str, valid: &dyn Fn(&str) -> bool) -> String {
    let nodes = parse(html);
    let w = Writer { soft, valid };
    let body = w.all(&nodes);
    if body.trim().is_empty() { String::new() } else { format!("{SETUP}{before}{body}") }
}

/// Plain text, for labels and for the prompts.
pub fn plain(html: &str) -> String {
    fn walk(nodes: &[Node], out: &mut String) {
        for n in nodes {
            match n {
                Node::Text(s) => out.push_str(s),
                Node::Math(t, _) => out.push_str(&format!("${t}$")),
                Node::El(t, _, kids) => {
                    walk(kids, out);
                    if !INLINE.contains(&t.as_str()) {
                        out.push(' ');
                    }
                }
            }
        }
    }
    let mut out = String::new();
    walk(&parse(html), &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typeset::Typesetter;

    #[test]
    fn html_compiles_and_keeps_the_text() {
        let ts = Typesetter::new();
        for h in [
            "<p>Todo pasa en los <b>enteros</b>, $\\mathbb{Z}$.</p><p>$$d \\mid a$$</p>",
            "<ul><li>uno (1)</li><li><b>dos</b>(b) [c] #x _y_ *z*</li></ul>",
            "<table><tr><th>p</th><th>q</th></tr><tr><td>V</td></tr></table>",
            "si $a < b$ y $c > d$: <code>a[0] \"x\"</code><br>1. no es lista",
            "<p class=\"mut\">suave <s>tachado</s> &amp; <u>raya</u></p><script>alert(1)</script>",
            "<b>sin cerrar <li>x</p> 3 < 4 & 5 $ suelto",
        ] {
            let t = to_typst("", h, "#9db5b5", &|_| true);
            ts.check(&t).unwrap_or_else(|e| panic!("{h}\n{t}\n{e}"));
        }
        assert_eq!(plain("<p>a <b>b</b></p><p>$x$ &lt; 2</p>"), "a b $x$ < 2");
    }

    #[test]
    fn unknown_formula_is_shown_as_written() {
        let t = to_typst("", "<p>antes $\\rara{x}$ después</p>", "#000000", &|_| true);
        assert!(t.contains(r#"#raw("\\rara{x}");"#));
        Typesetter::new().check(&t).unwrap();
    }

    /// `CLASSES=folder cargo test --lib real_classes -- --ignored --nocapture` tries all the class files of a folder.
    #[test]
    #[ignore = "needs a folder with class files"]
    fn real_classes() {
        let ts = Typesetter::new();
        let mut bad = Vec::new();
        for f in std::fs::read_dir(std::env::var("CLASSES").unwrap()).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")) {
            let o = crate::classes::parse(&std::fs::read_to_string(&f).unwrap()).unwrap();
            let mut pieces = Vec::new();
            for c in &o.chapters {
                pieces.extend([c.html.clone(), c.warning.clone(), c.title_tex.clone().unwrap_or_default()]);
                if let Some(q) = &c.question {
                    assert!(q.wrong.iter().all(|w| !w.is_empty()), "{}", c.title);
                    pieces.extend([q.text.clone(), q.why.clone(), q.explanation.clone()]);
                    pieces.extend(q.options.iter().chain(&q.wrong).cloned());
                }
            }
            for p in &pieces {
                let t = to_typst("", p, "#9db5b5", &|_| true);
                if t.contains("#raw(") || ts.check(&t).is_err() {
                    bad.push(format!("{}: {p}\n   {:?}", o.name, ts.check(&t)));
                }
            }
            println!("{}: {} capítulos, {} textos", o.name, o.chapters.len(), pieces.len());
        }
        assert!(bad.is_empty(), "{}\n{} mal", bad.join("\n"), bad.len());
    }
}
