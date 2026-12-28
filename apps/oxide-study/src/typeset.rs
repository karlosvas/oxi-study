use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

const FONTS: &[&[u8]] = &[
    include_bytes!("../fonts/NewCMMath-Regular.otf"),
    include_bytes!("../fonts/NewCM10-Regular.otf"),
    include_bytes!("../fonts/NewCM10-Italic.otf"),
    include_bytes!("../fonts/NewCM10-Bold.otf"),
    include_bytes!("../ui/fonts/NotoSans-Regular.ttf"),
    include_bytes!("../ui/fonts/NotoSans-Bold.ttf"),
    include_bytes!("../ui/fonts/DejaVuSans.ttf"),
    include_bytes!("../ui/fonts/DejaVuSansMono.ttf"),
    include_bytes!("../ui/fonts/InstrumentSerif-Regular.ttf"),
    include_bytes!("../ui/fonts/InstrumentSerif-Italic.ttf"),
    include_bytes!("../ui/fonts/IBMPlexSans-Regular.ttf"),
    include_bytes!("../ui/fonts/IBMPlexSans-Medium.ttf"),
    include_bytes!("../ui/fonts/IBMPlexSans-Bold.ttf"),
    include_bytes!("../ui/fonts/BricolageGrotesque-SemiBold.ttf"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Sans,
    Serif,
    Mono,
    Plex,
    Bricolage,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub width: f32,
    pub size: f32,
    pub color: [u8; 4],
    pub line: [u8; 4],
    pub accent: [u8; 4],
    pub face: Face,
    pub center: bool,
}

impl Look {
    pub fn new(width: f32, size: f32, color: [u8; 4], line: [u8; 4]) -> Look {
        Look { width, size, color, line, accent: color, face: Face::Sans, center: false }
    }

    pub fn accent(mut self, accent: [u8; 4]) -> Look {
        self.accent = accent;
        self
    }

    pub fn face(mut self, face: Face) -> Look {
        self.face = face;
        self
    }

    pub fn center(mut self) -> Look {
        self.center = true;
        self
    }

    fn key(&self, h: &mut DefaultHasher) {
        self.width.to_bits().hash(h);
        self.size.to_bits().hash(h);
        self.color.hash(h);
        self.line.hash(h);
        self.accent.hash(h);
        self.face.hash(h);
        self.center.hash(h);
    }
}

#[derive(Clone, Debug)]
pub struct Rendered {
    pub svg: String,
    pub width: f32,
    pub height: f32,
}

struct Doc {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    id: FileId,
    source: RefCell<Source>,
}

unsafe impl Sync for Doc {}

impl World for Doc {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.id
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.id { Ok(self.source.borrow().clone()) } else { Err(FileError::AccessDenied) }
    }
    fn file(&self, _id: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

pub struct Typesetter {
    doc: Doc,
    cache: RefCell<HashMap<u64, Result<Rendered, String>>>,
}

fn hex(c: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])
}

pub fn preamble(look: &Look) -> String {
    let font = match look.face {
        Face::Sans => r#"("Noto Sans", "DejaVu Sans", "New Computer Modern Math")"#,
        Face::Serif => r#"("Instrument Serif", "Noto Sans", "DejaVu Sans", "New Computer Modern Math")"#,
        Face::Mono => r#"("DejaVu Sans Mono", "DejaVu Sans", "New Computer Modern Math")"#,
        Face::Plex => r#"("IBM Plex Sans", "Noto Sans", "DejaVu Sans", "New Computer Modern Math")"#,
        Face::Bricolage => r#"("Bricolage Grotesque", "IBM Plex Sans", "Noto Sans", "DejaVu Sans", "New Computer Modern Math")"#,
    };
    let width = if look.width > 0.0 { format!("{:.2}pt", look.width * 0.75) } else { "auto".into() };
    format!(
        r#"#set page(width: {width}, height: auto, margin: (x: 0pt, top: 0.5pt, bottom: 1pt), fill: none)
#set text(font: {font}, size: {size:.2}pt, fill: rgb("{fill}"), lang: "es", hyphenate: false, top-edge: "ascender", bottom-edge: "descender")
#set par(leading: 0.02em, spacing: 0.34em, justify: false)
#show math.equation: set text(font: ("New Computer Modern Math", "DejaVu Sans"))
#show math.equation.where(block: true): it => layout(size => {{
  let w = measure(it).width
  if w > size.width {{ scale(size.width / w * 100%, reflow: true, it) }} else {{ it }}
}})
#show raw: set text(font: ("DejaVu Sans Mono", "DejaVu Sans"), size: 0.92em)
#set table(stroke: 0.6pt + rgb("{line}"), inset: (x: 6pt, y: 4pt), align: center + horizon)
#set list(indent: 2pt, body-indent: 6pt)
#set enum(indent: 2pt, body-indent: 6pt)
#let ink = rgb("{fill}")
#let rule = rgb("{line}")
#let accent = rgb("{accent}")
{net}
{align}
"#,
        size = look.size * 0.75,
        fill = hex(look.color),
        line = hex(look.line),
        accent = hex(look.accent),
        align = if look.center { "#set align(center)" } else { "" },
        net = NETPIC,
    )
}

const NETPIC: &str = r#"#let netpic(w, h, nodes, edges, r: 9, arrows: false, hl: ()) = box(width: w * 1pt, height: h * 1pt, {
  for (i, j) in edges {
    let (_, x1, y1) = nodes.at(i)
    let (_, x2, y2) = nodes.at(j)
    let d = calc.sqrt((x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1))
    let (ux, uy) = ((x2 - x1) / d, (y2 - y1) / d)
    let (ex, ey) = (x2 - ux * r, y2 - uy * r)
    place(line(start: ((x1 + ux * r) * 1pt, (y1 + uy * r) * 1pt), end: (ex * 1pt, ey * 1pt), stroke: 0.9pt + ink))
    if arrows {
      let (bx, by) = (ex - ux * 6, ey - uy * 6)
      place(polygon(fill: ink, stroke: none, (ex * 1pt, ey * 1pt), ((bx - uy * 3) * 1pt, (by + ux * 3) * 1pt), ((bx + uy * 3) * 1pt, (by - ux * 3) * 1pt)))
    }
  }
  for (k, (label, x, y)) in nodes.enumerate() {
    let c = if hl.contains(k) { accent } else { ink }
    place(dx: (x - r) * 1pt, dy: (y - r) * 1pt, circle(radius: r * 1pt, stroke: 0.9pt + c, inset: 0pt, align(center + horizon, text(size: 0.85em, fill: c, label))))
  }
})"#;

impl Typesetter {
    pub fn new() -> Typesetter {
        let fonts: Vec<Font> = FONTS.iter().flat_map(|d| Font::iter(Bytes::new(*d))).collect();
        let book = FontBook::from_fonts(&fonts);
        let id = RootedPath::new(VirtualRoot::Project, VirtualPath::new("main.typ").expect("ruta válida")).intern();
        Typesetter {
            doc: Doc {
                library: LazyHash::new(Library::builder().build()),
                book: LazyHash::new(book),
                fonts,
                id,
                source: RefCell::new(Source::new(id, String::new())),
            },
            cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn render(&self, markup: &str, look: &Look) -> Result<Rendered, String> {
        let mut h = DefaultHasher::new();
        markup.hash(&mut h);
        look.key(&mut h);
        let key = h.finish();
        if let Some(r) = self.cache.borrow().get(&key) {
            return r.clone();
        }
        let result = self.compile(markup, look);
        if let Err(e) = &result {
            log::warn!("typst: {e}\n{markup}");
        }
        let mut cache = self.cache.borrow_mut();
        if cache.len() > 600 {
            cache.clear();
        }
        cache.insert(key, result.clone());
        result
    }

    pub fn check(&self, markup: &str) -> Result<(), String> {
        let look = Look::new(360.0, 16.0, [0, 0, 0, 255], [0, 0, 0, 255]);
        self.compile(markup, &look).map(|_| ())
    }

    fn compile(&self, markup: &str, look: &Look) -> Result<Rendered, String> {
        let text = format!("{}{markup}", preamble(look));
        self.doc.source.borrow_mut().replace(&text);
        let warned = typst::compile::<PagedDocument>(&self.doc);
        let doc = warned.output.map_err(|errs| errs.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("; "))?;
        let page = doc.pages().first().ok_or("documento vacío")?;
        let size = page.frame.size();
        let svg = typst_svg::svg(page, &Default::default());
        Ok(Rendered { svg, width: (size.x.to_pt() / 0.75) as f32, height: (size.y.to_pt() / 0.75) as f32 })
    }

    pub fn clear(&self) {
        self.cache.borrow_mut().clear();
    }
}

impl Default for Typesetter {
    fn default() -> Self {
        Typesetter::new()
    }
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        if matches!(c, '\\' | '#' | '$' | '*' | '_' | '@' | '<' | '>' | '`' | '~' | '[' | ']' | '/' | '=' | '-' | '+' | '"' | '\'') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_math_and_reports_errors() {
        let t = Typesetter::new();
        let look = Look::new(300.0, 16.0, [30, 34, 48, 255], [200, 200, 200, 255]);
        let r = t.render("Calcula $ sum_(i=1)^n i = (n(n+1))/2 $ y $A^(-1)$.", &look).unwrap();
        assert!(r.svg.starts_with("<svg"));
        assert!((r.width - 300.0).abs() < 1.0);
        assert!(r.height > 20.0);
        assert!(t.render("$ frac(1 $", &look).is_err());
        assert!(t.check("#table(columns: 2, [$p$], [$not p$], [V], [F])").is_ok());
    }

    #[test]
    fn escaping_keeps_text_literal() {
        let t = Typesetter::new();
        for s in ["a_b * c # $5 @x <y> = - + 1/2 [z] \"q\" it's", "= título", "- lista", "1. uno"] {
            assert!(t.check(&esc(s)).is_ok(), "{s}");
        }
    }
}
