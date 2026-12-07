mod t1;
mod t2;
mod t3;
mod t4;
mod t5;
mod t6;
mod t7;
mod t8;
mod t9;
mod t10;

use std::sync::OnceLock;

use crate::subject::Lesson;

pub fn all() -> &'static [Lesson] {
    static ALL: OnceLock<Vec<Lesson>> = OnceLock::new();
    ALL.get_or_init(|| [t1::LESSONS, t2::LESSONS, t3::LESSONS, t4::LESSONS, t5::LESSONS, t6::LESSONS, t7::LESSONS, t8::LESSONS, t9::LESSONS, t10::LESSONS].concat())
}


#[cfg(test)]
mod tests {
    use crate::amd::skills::numbers::{euclid_steps, inverse_mod, pow_mod};

    #[test]
    fn worked_numbers_are_right() {
        assert_eq!(pow_mod(3, 200, 13), 9);
        assert_eq!(pow_mod(5, 4, 23), 4);
        assert_eq!(pow_mod(5, 3, 23), 10);
        assert_eq!(pow_mod(10, 4, 23), 18);
        assert_eq!(pow_mod(4, 3, 23), 18);
        assert_eq!(euclid_steps(252, 198).0, 18);
        assert_eq!(inverse_mod(3, 11), Some(4));
        assert_eq!((4 * 5) % 11, 9);
        assert_eq!(38 % 15, 8);
        assert_eq!(pow_mod(3, 13, 17), 12);
        assert_eq!(inverse_mod(7, 26), Some(15));
        assert_eq!(inverse_mod(5, 7), Some(3));
        assert_eq!(233 % 105, 23);
        assert_eq!((23 % 3, 23 % 5, 23 % 7), (2, 3, 2));
        assert_eq!(4 * 252 - 5 * 198, 18);
        assert_eq!(euclid_steps(360, 84).0, 12);
    }
}
