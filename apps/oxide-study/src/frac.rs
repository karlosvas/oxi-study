use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frac {
    n: i64,
    d: i64,
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Frac {
    pub const ZERO: Frac = Frac { n: 0, d: 1 };
    pub const ONE: Frac = Frac { n: 1, d: 1 };

    pub fn new(n: i64, d: i64) -> Frac {
        assert!(d != 0, "denominador cero");
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Frac { n: s * n / g, d: s * d / g }
    }

    pub fn int(n: i64) -> Frac {
        Frac { n, d: 1 }
    }

    pub fn numer(self) -> i64 {
        self.n
    }

    pub fn denom(self) -> i64 {
        self.d
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }

    pub fn is_int(self) -> bool {
        self.d == 1
    }

    pub fn recip(self) -> Frac {
        Frac::new(self.d, self.n)
    }

    pub fn abs(self) -> Frac {
        Frac { n: self.n.abs(), d: self.d }
    }

    pub fn typst(self) -> String {
        if self.d == 1 { self.n.to_string() } else { format!("{}/{}", self.n, self.d) }
    }

    pub fn parse(s: &str) -> Option<Frac> {
        let s: String = s.chars().filter(|c| !c.is_whitespace()).map(|c| if c == '−' { '-' } else { c }).collect();
        if s.is_empty() {
            return None;
        }
        if let Some((a, b)) = s.split_once('/') {
            let d: i64 = b.parse().ok()?;
            if d == 0 {
                return None;
            }
            return Some(Frac::new(a.parse().ok()?, d));
        }
        if let Some((a, b)) = s.split_once([',', '.']) {
            if b.is_empty() || b.len() > 9 || !b.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let neg = a.starts_with('-');
            let whole: i64 = if a == "-" || a.is_empty() { 0 } else { a.parse().ok()? };
            let scale = 10i64.pow(b.len() as u32);
            let frac: i64 = b.parse().ok()?;
            let n = whole.abs() * scale + frac;
            return Some(Frac::new(if neg { -n } else { n }, scale));
        }
        Some(Frac::int(s.parse().ok()?))
    }
}

impl From<i64> for Frac {
    fn from(n: i64) -> Frac {
        Frac::int(n)
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.n < 0 {
            write!(f, "−")?;
        }
        if self.d == 1 { write!(f, "{}", self.n.abs()) } else { write!(f, "{}/{}", self.n.abs(), self.d) }
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.n * o.n, self.d * o.d)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d, self.d * o.n)
    }
}

impl Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        Frac { n: -self.n, d: self.d }
    }
}

impl PartialOrd for Frac {
    fn partial_cmp(&self, o: &Frac) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Frac {
    fn cmp(&self, o: &Frac) -> Ordering {
        (i128::from(self.n) * i128::from(o.d)).cmp(&(i128::from(o.n) * i128::from(self.d)))
    }
}

pub fn signed(v: i64) -> String {
    if v < 0 { format!("−{}", -v) } else { v.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_formats() {
        assert_eq!(Frac::new(4, -6), Frac::new(-2, 3));
        assert_eq!(Frac::new(4, -6).to_string(), "−2/3");
        assert_eq!(Frac::new(6, 3).to_string(), "2");
        assert_eq!((Frac::new(1, 2) + Frac::new(1, 3)).to_string(), "5/6");
        assert_eq!((Frac::new(1, 2) / Frac::new(-1, 4)).to_string(), "−2");
        assert!(Frac::new(1, 3) < Frac::new(1, 2));
    }

    #[test]
    fn parses_user_input() {
        assert_eq!(Frac::parse("−3/4"), Some(Frac::new(-3, 4)));
        assert_eq!(Frac::parse(" 6/8 "), Some(Frac::new(3, 4)));
        assert_eq!(Frac::parse("-2"), Some(Frac::int(-2)));
        assert_eq!(Frac::parse("1,5"), Some(Frac::new(3, 2)));
        assert_eq!(Frac::parse("-0,25"), Some(Frac::new(-1, 4)));
        assert_eq!(Frac::parse("1/0"), None);
        assert_eq!(Frac::parse(""), None);
        assert_eq!(Frac::parse("abc"), None);
    }
}
