pub type Rgb = [u8; 4];

pub struct Mode {
    pub key: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub paper: Rgb,
    pub grid: Rgb,
    pub surface: Rgb,
    pub raised: Rgb,
    pub line: Rgb,
    pub text: Rgb,
    pub soft: Rgb,
    pub faint: Rgb,
    pub good: Rgb,
    pub bad: Rgb,
    pub marker: Rgb,
    pub shadow: Rgb,
    pub scrim: Rgb,
    pub on_accent: Rgb,
}

pub struct Pen {
    pub key: &'static str,
    pub name: &'static str,
    pub light: Rgb,
    pub dark: Rgb,
}

pub const MODES: &[Mode] = &[
    Mode {
        key: "paper",
        name: "Papel",
        dark: false,
        paper: [0xF4, 0xEF, 0xE4, 0xFF],
        grid: [0xE9, 0xE1, 0xD1, 0xFF],
        surface: [0xFF, 0xFC, 0xF6, 0xFF],
        raised: [0xEE, 0xE7, 0xD8, 0xFF],
        line: [0xE0, 0xD6, 0xC2, 0xFF],
        text: [0x1E, 0x22, 0x30, 0xFF],
        soft: [0x5D, 0x62, 0x71, 0xFF],
        faint: [0x9A, 0x92, 0x7F, 0xFF],
        good: [0x2E, 0x8B, 0x57, 0xFF],
        bad: [0xD1, 0x45, 0x3B, 0xFF],
        marker: [0xFF, 0xD5, 0x4A, 0xFF],
        shadow: [0x3B, 0x2F, 0x1A, 0x2E],
        scrim: [0x1E, 0x22, 0x30, 0x66],
        on_accent: [0xFF, 0xFF, 0xFF, 0xFF],
    },
    Mode {
        key: "board",
        name: "Pizarra",
        dark: true,
        paper: [0x1B, 0x25, 0x21, 0xFF],
        grid: [0x23, 0x2E, 0x2A, 0xFF],
        surface: [0x22, 0x2E, 0x29, 0xFF],
        raised: [0x2C, 0x3A, 0x34, 0xFF],
        line: [0x35, 0x45, 0x3E, 0xFF],
        text: [0xEC, 0xEB, 0xE2, 0xFF],
        soft: [0xA9, 0xB3, 0xAC, 0xFF],
        faint: [0x76, 0x83, 0x7C, 0xFF],
        good: [0x5C, 0xC9, 0x8E, 0xFF],
        bad: [0xF0, 0x7A, 0x6E, 0xFF],
        marker: [0xE8, 0xC5, 0x47, 0xFF],
        shadow: [0x00, 0x00, 0x00, 0x66],
        scrim: [0x00, 0x00, 0x00, 0x99],
        on_accent: [0x12, 0x18, 0x15, 0xFF],
    },
];

pub const PENS: &[Pen] = &[
    Pen { key: "blue", name: "Azul", light: [0x3E, 0x54, 0xD3, 0xFF], dark: [0x95, 0xA6, 0xFF, 0xFF] },
    Pen { key: "violet", name: "Violeta", light: [0x7A, 0x3F, 0xD8, 0xFF], dark: [0xC6, 0xA8, 0xFF, 0xFF] },
    Pen { key: "teal", name: "Turquesa", light: [0x0B, 0x7F, 0x80, 0xFF], dark: [0x5E, 0xD6, 0xCF, 0xFF] },
    Pen { key: "orange", name: "Naranja", light: [0xB0, 0x48, 0x0C, 0xFF], dark: [0xFF, 0xAE, 0x6B, 0xFF] },
    Pen { key: "pink", name: "Rosa", light: [0xC2, 0x18, 0x5B, 0xFF], dark: [0xFF, 0x93, 0xBC, 0xFF] },
];

pub const MODE_KEY: &str = "mode";
pub const PEN_KEY: &str = "pen";

pub fn index_of<T>(items: &[T], key: Option<&str>, get: fn(&T) -> &'static str) -> usize {
    key.and_then(|k| items.iter().position(|x| get(x) == k)).unwrap_or(0)
}

pub fn needs_math_font(s: &str) -> bool {
    s.chars().any(|c| {
        let u = c as u32;
        u != 0x2212
            && ((0x2190..=0x23FF).contains(&u)
                || (0x2500..=0x25FF).contains(&u)
                || (0x2700..=0x27BF).contains(&u)
                || (0x2A00..=0x2AFF).contains(&u)
                || (0x2100..=0x214F).contains(&u))
    })
}

const WEEKDAYS: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
const MONTHS: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];

pub fn short_date(weekday: u32, day: u32, month: u32) -> String {
    format!("{} {day} {}", WEEKDAYS[(weekday % 7) as usize], MONTHS[(month.clamp(1, 12) - 1) as usize])
}

pub fn greeting(hour: u32) -> &'static str {
    match hour {
        6..=12 => "Buenos días",
        13..=20 => "Buenas tardes",
        _ => "Buenas noches",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance([r, g, b, _]: Rgb) -> f64 {
        let ch = |c: u8| {
            let c = f64::from(c) / 255.0;
            if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(r) + 0.7152 * ch(g) + 0.0722 * ch(b)
    }

    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn readable_in_every_combination() {
        for m in MODES {
            assert!(contrast(m.text, m.surface) >= 7.0, "{}", m.name);
            assert!(contrast(m.soft, m.surface) >= 4.5, "{}", m.name);
            for p in PENS {
                let accent = if m.dark { p.dark } else { p.light };
                assert!(contrast(accent, m.surface) >= 4.5, "{} {}", m.name, p.name);
                assert!(contrast(m.on_accent, accent) >= 4.5, "{} {} botón", m.name, p.name);
            }
        }
    }

    #[test]
    fn math_detection_and_dates() {
        assert!(needs_math_font("p ∧ q → r"));
        assert!(needs_math_font("n ≥ 1"));
        assert!(!needs_math_font("Calcula a₆ con aₙ = 2·aₙ₋₁ − 1 y x²"));
        assert_eq!(short_date(2, 28, 10), "Mié 28 oct");
        assert_eq!(greeting(17), "Buenas tardes");
    }
}
