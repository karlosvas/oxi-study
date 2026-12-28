mod t1;
mod t2;
mod t3;
mod t4;
mod t5;
mod t6;
mod t7;
mod t8;
mod t9;

use std::sync::OnceLock;

use crate::subject::Lesson;

pub fn all() -> &'static [Lesson] {
    static ALL: OnceLock<Vec<Lesson>> = OnceLock::new();
    ALL.get_or_init(|| [t1::LESSONS, t2::LESSONS, t3::LESSONS, t4::LESSONS, t5::LESSONS, t6::LESSONS, t7::LESSONS, t8::LESSONS, t9::LESSONS].concat())
}
