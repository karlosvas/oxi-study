use std::collections::HashMap;
use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension, params};

use crate::study::CardState;

pub type Result<T> = rusqlite::Result<T>;

pub const DB_FILE: &str = "study.sqlite3";

const DATE_FMT: &str = "%Y-%m-%d";

const MIGRATIONS: &[&str] = &[
    "CREATE TABLE settings (
        key   TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );",
    "CREATE TABLE attempt (
        id      INTEGER PRIMARY KEY AUTOINCREMENT,
        day     TEXT    NOT NULL,
        skill   TEXT    NOT NULL,
        seed    INTEGER NOT NULL,
        correct INTEGER NOT NULL,
        mode    INTEGER NOT NULL
    );
    CREATE INDEX attempt_by_skill ON attempt(skill, id);
    CREATE INDEX attempt_by_day ON attempt(day);
    CREATE TABLE card_state (
        key      TEXT PRIMARY KEY,
        reps     INTEGER NOT NULL,
        interval INTEGER NOT NULL,
        ease     REAL    NOT NULL,
        due      TEXT    NOT NULL,
        lapses   INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE review (
        id    INTEGER PRIMARY KEY AUTOINCREMENT,
        day   TEXT    NOT NULL,
        key   TEXT    NOT NULL,
        grade INTEGER NOT NULL,
        fresh INTEGER NOT NULL
    );
    CREATE INDEX review_by_day ON review(day);
    CREATE TABLE exam (
        id      INTEGER PRIMARY KEY AUTOINCREMENT,
        day     TEXT    NOT NULL,
        topic   INTEGER NOT NULL,
        correct INTEGER NOT NULL,
        total   INTEGER NOT NULL
    );",
    "ALTER TABLE attempt ADD COLUMN hinted INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE lesson_read (
        key TEXT PRIMARY KEY,
        day TEXT NOT NULL
    );",
    "ALTER TABLE exam ADD COLUMN subject TEXT NOT NULL DEFAULT 'amd';",
    "INSERT OR IGNORE INTO settings (key, value) VALUES ('device', lower(hex(randomblob(6))));
    ALTER TABLE attempt ADD COLUMN uid TEXT;
    ALTER TABLE attempt ADD COLUMN at INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE review ADD COLUMN uid TEXT;
    ALTER TABLE review ADD COLUMN at INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE exam ADD COLUMN uid TEXT;
    ALTER TABLE exam ADD COLUMN at INTEGER NOT NULL DEFAULT 0;
    UPDATE attempt SET uid = (SELECT value FROM settings WHERE key = 'device') || '-a' || id;
    UPDATE review SET uid = (SELECT value FROM settings WHERE key = 'device') || '-r' || id;
    UPDATE exam SET uid = (SELECT value FROM settings WHERE key = 'device') || '-e' || id;
    CREATE UNIQUE INDEX attempt_uid ON attempt(uid);
    CREATE UNIQUE INDEX review_uid ON review(uid);
    CREATE UNIQUE INDEX exam_uid ON exam(uid);",
];

const NEW_UID: &str = "(SELECT value FROM settings WHERE key = 'device') || '-' || lower(hex(randomblob(8)))";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Merged {
    pub received: usize,
    pub sent: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Practice = 0,
    Test = 1,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exam {
    pub subject: String,
    pub day: NaiveDate,
    pub topic: u8,
    pub correct: u32,
    pub total: u32,
}

pub struct Store {
    conn: Connection,
}

fn day_str(d: NaiveDate) -> String {
    d.format(DATE_FMT).to_string()
}

fn parse_day(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, DATE_FMT).unwrap_or_default()
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

const SYNCED: [(&str, &str); 3] = [
    ("attempt", "day, skill, seed, correct, mode, hinted, at, uid"),
    ("review", "day, key, grade, fresh, at, uid"),
    ("exam", "day, topic, correct, total, subject, at, uid"),
];

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Store::init(conn)
    }

    pub fn open_in_memory() -> Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Store> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let store = Store { conn };
        store.migrate()?;
        store.fill_uids()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<()> {
        let version: i64 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let applied = usize::try_from(version).unwrap_or(0);
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(applied) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
            tx.commit()?;
        }
        Ok(())
    }

    fn fill_uids(&self) -> Result<()> {
        for (table, _) in SYNCED {
            self.conn.execute(&format!("UPDATE {table} SET uid = {NEW_UID} WHERE uid IS NULL"), [])?;
        }
        Ok(())
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn add_attempt(&self, day: NaiveDate, skill: &str, seed: u64, correct: bool, hinted: bool, mode: Mode) -> Result<()> {
        self.conn.execute(
            &format!("INSERT INTO attempt (day, skill, seed, correct, mode, hinted, at, uid) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, {NEW_UID})"),
            params![day_str(day), skill, seed as i64, correct, mode as i64, hinted, now_ms()],
        )?;
        Ok(())
    }

    pub fn history(&self) -> Result<HashMap<String, Vec<f64>>> {
        let mut stmt = self.conn.prepare("SELECT skill, correct, hinted FROM attempt ORDER BY day DESC, at DESC, id DESC")?;
        let mut out: HashMap<String, Vec<f64>> = HashMap::new();
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?, r.get::<_, bool>(2)?)))?;
        for row in rows {
            let (skill, ok, hinted) = row?;
            let v = out.entry(skill).or_default();
            if v.len() < crate::study::WINDOW {
                v.push(crate::study::score(ok, hinted));
            }
        }
        Ok(out)
    }

    pub fn mark_read(&self, key: &str, day: NaiveDate) -> Result<()> {
        self.conn.execute("INSERT OR IGNORE INTO lesson_read (key, day) VALUES (?1, ?2)", params![key, day_str(day)])?;
        Ok(())
    }

    pub fn read_lessons(&self) -> Result<std::collections::HashSet<String>> {
        let mut stmt = self.conn.prepare("SELECT key FROM lesson_read")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.collect()
    }

    pub fn day_totals(&self, day: NaiveDate) -> Result<(u32, u32)> {
        self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(correct), 0) FROM attempt WHERE day = ?1",
            [day_str(day)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    }

    pub fn active_days(&self) -> Result<Vec<NaiveDate>> {
        let mut stmt = self.conn.prepare(
            "SELECT day FROM attempt UNION SELECT day FROM review ORDER BY day DESC",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.map(|r| r.map(|s| parse_day(&s))).collect()
    }

    pub fn card_states(&self) -> Result<HashMap<String, CardState>> {
        let mut stmt = self.conn.prepare("SELECT key, reps, interval, ease, due, lapses FROM card_state")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                CardState {
                    reps: r.get(1)?,
                    interval: r.get(2)?,
                    ease: r.get(3)?,
                    due: parse_day(&r.get::<_, String>(4)?),
                    lapses: r.get(5)?,
                },
            ))
        })?;
        rows.collect()
    }

    pub fn save_review(&self, day: NaiveDate, key: &str, grade: u8, fresh: bool, s: &CardState) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO card_state (key, reps, interval, ease, due, lapses) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(key) DO UPDATE SET reps = excluded.reps, interval = excluded.interval,
             ease = excluded.ease, due = excluded.due, lapses = excluded.lapses",
            params![key, s.reps, s.interval, s.ease, day_str(s.due), s.lapses],
        )?;
        tx.execute(
            &format!("INSERT INTO review (day, key, grade, fresh, at, uid) VALUES (?1, ?2, ?3, ?4, ?5, {NEW_UID})"),
            params![day_str(day), key, grade, fresh, now_ms()],
        )?;
        tx.commit()
    }

    pub fn new_cards_on(&self, day: NaiveDate) -> Result<usize> {
        self.conn.query_row(
            "SELECT COUNT(DISTINCT key) FROM review WHERE day = ?1 AND fresh = 1",
            [day_str(day)],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n as usize)
    }

    pub fn reviews_on(&self, day: NaiveDate) -> Result<u32> {
        self.conn.query_row("SELECT COUNT(*) FROM review WHERE day = ?1", [day_str(day)], |r| r.get(0))
    }

    pub fn add_exam(&self, e: &Exam) -> Result<()> {
        self.conn.execute(
            &format!("INSERT INTO exam (day, topic, correct, total, subject, at, uid) VALUES (?1, ?2, ?3, ?4, ?5, ?6, {NEW_UID})"),
            params![day_str(e.day), e.topic, e.correct, e.total, e.subject, now_ms()],
        )?;
        Ok(())
    }

    pub fn snapshot(&self, path: &Path) -> Result<()> {
        let tmp = path.with_extension("tmp");
        let _ = std::fs::remove_file(&tmp);
        self.conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
        std::fs::rename(&tmp, path).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
    }

    pub fn merge(&self, path: &Path) -> Result<Merged> {
        self.conn.execute("ATTACH DATABASE ?1 AS other", [path.to_string_lossy()])?;
        let result = self.merge_attached();
        let detach = self.conn.execute_batch("DETACH DATABASE other");
        let merged = result?;
        detach?;
        Ok(merged)
    }

    fn merge_attached(&self) -> Result<Merged> {
        let version: i64 = self.conn.query_row("PRAGMA other.user_version", [], |r| r.get(0))?;
        if version < MIGRATIONS.len() as i64 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        self.fill_uids()?;
        let tx = self.conn.unchecked_transaction()?;
        let mut m = Merged::default();
        for (table, cols) in SYNCED {
            m.sent += tx.query_row(
                &format!("SELECT COUNT(*) FROM main.{table} WHERE uid NOT IN (SELECT uid FROM other.{table} WHERE uid IS NOT NULL)"),
                [],
                |r| r.get::<_, i64>(0),
            )? as usize;
            m.received += tx.execute(&format!("INSERT OR IGNORE INTO main.{table} ({cols}) SELECT {cols} FROM other.{table} WHERE uid IS NOT NULL"), [])?;
        }
        m.received += tx.execute(
            "INSERT INTO main.lesson_read (key, day) SELECT key, day FROM other.lesson_read WHERE true
             ON CONFLICT(key) DO UPDATE SET day = min(day, excluded.day) WHERE excluded.day < day",
            [],
        )?;
        m.sent += tx.query_row(
            "SELECT COUNT(*) FROM main.lesson_read WHERE key NOT IN (SELECT key FROM other.lesson_read)",
            [],
            |r| r.get::<_, i64>(0),
        )? as usize;
        let mut states: HashMap<String, CardState> = HashMap::new();
        {
            let mut stmt = tx.prepare("SELECT key, grade, day FROM main.review ORDER BY day, at, id")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u8>(1)?, r.get::<_, String>(2)?)))?;
            for row in rows {
                let (key, grade, day) = row?;
                let grade = match grade {
                    0 => crate::study::Grade::Again,
                    1 => crate::study::Grade::Good,
                    _ => crate::study::Grade::Easy,
                };
                let next = crate::study::review(states.get(&key), grade, parse_day(&day));
                states.insert(key, next);
            }
        }
        tx.execute("DELETE FROM main.card_state", [])?;
        for (key, s) in &states {
            tx.execute(
                "INSERT INTO main.card_state (key, reps, interval, ease, due, lapses) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![key, s.reps, s.interval, s.ease, day_str(s.due), s.lapses],
            )?;
        }
        tx.commit()?;
        Ok(m)
    }

    pub fn exams(&self, subject: &str) -> Result<Vec<Exam>> {
        let mut stmt = self.conn.prepare("SELECT day, topic, correct, total, subject FROM exam WHERE subject = ?1 ORDER BY day DESC, at DESC, id DESC")?;
        let rows = stmt.query_map([subject], |r| {
            Ok(Exam {
                day: parse_day(&r.get::<_, String>(0)?),
                topic: r.get(1)?,
                correct: r.get(2)?,
                total: r.get(3)?,
                subject: r.get(4)?,
            })
        })?;
        rows.collect()
    }
}

pub fn streak(days: &[NaiveDate], today: NaiveDate) -> u32 {
    let mut expected = today;
    let mut n = 0;
    for (i, d) in days.iter().enumerate() {
        if i == 0 && *d < today {
            expected = today.pred_opt().unwrap_or(today);
        }
        if *d == expected {
            n += 1;
            expected = expected.pred_opt().unwrap_or(expected);
        } else if *d < expected {
            break;
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::study::{Grade, review};

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, d).unwrap()
    }

    #[test]
    fn migrations_reach_latest_version() {
        let s = Store::open_in_memory().unwrap();
        let v: i64 = s.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v as usize, MIGRATIONS.len());
    }

    #[test]
    fn upgrades_from_placeholder_keeping_settings() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.pragma_update(None, "user_version", 1).unwrap();
        conn.execute("INSERT INTO settings (key, value) VALUES ('theme', 'brass')", []).unwrap();
        let s = Store::init(conn).unwrap();
        assert_eq!(s.setting("theme").unwrap().as_deref(), Some("brass"));
        s.add_attempt(day(28), "num.gcd", 1, true, false, Mode::Practice).unwrap();
    }

    #[test]
    fn hinted_attempts_and_lessons() {
        let s = Store::open_in_memory().unwrap();
        s.add_attempt(day(28), "num.gcd", 1, true, true, Mode::Practice).unwrap();
        assert_eq!(s.history().unwrap()["num.gcd"], vec![0.5]);
        s.mark_read("t1.props", day(28)).unwrap();
        s.mark_read("t1.props", day(29)).unwrap();
        assert!(s.read_lessons().unwrap().contains("t1.props"));
        assert_eq!(s.read_lessons().unwrap().len(), 1);
    }

    #[test]
    fn settings_roundtrip() {
        let s = Store::open_in_memory().unwrap();
        assert_eq!(s.setting("theme").unwrap(), None);
        s.set_setting("theme", "rust").unwrap();
        s.set_setting("theme", "amethyst").unwrap();
        assert_eq!(s.setting("theme").unwrap().as_deref(), Some("amethyst"));
    }

    #[test]
    fn history_newest_first_and_totals() {
        let s = Store::open_in_memory().unwrap();
        s.add_attempt(day(27), "mat.det", 1, false, false, Mode::Practice).unwrap();
        s.add_attempt(day(28), "mat.det", 2, true, false, Mode::Test).unwrap();
        s.add_attempt(day(28), "num.gcd", 3, true, false, Mode::Practice).unwrap();
        let h = s.history().unwrap();
        assert_eq!(h["mat.det"], vec![1.0, 0.0]);
        assert_eq!(s.day_totals(day(28)).unwrap(), (2, 2));
        assert_eq!(s.day_totals(day(26)).unwrap(), (0, 0));
    }

    #[test]
    fn cards_and_reviews() {
        let s = Store::open_in_memory().unwrap();
        let st = review(None, Grade::Good, day(28));
        s.save_review(day(28), "c1.prop", 1, true, &st).unwrap();
        let st2 = review(Some(&st), Grade::Good, day(29));
        s.save_review(day(29), "c1.prop", 1, false, &st2).unwrap();
        assert_eq!(s.card_states().unwrap()["c1.prop"], st2);
        assert_eq!(s.new_cards_on(day(28)).unwrap(), 1);
        assert_eq!(s.new_cards_on(day(29)).unwrap(), 0);
        assert_eq!(s.reviews_on(day(29)).unwrap(), 1);
    }

    #[test]
    fn merge_both_ways_without_duplicates() {
        let dir = std::env::temp_dir().join(format!("oxide-study-merge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (pa, pb, snap) = (dir.join("a.db"), dir.join("b.db"), dir.join("snap.db"));
        for p in [&pa, &pb, &snap] {
            let _ = std::fs::remove_file(p);
        }
        let a = Store::open(&pa).unwrap();
        let b = Store::open(&pb).unwrap();
        a.add_attempt(day(27), "num.gcd", 1, true, false, Mode::Practice).unwrap();
        a.mark_read("t1.props", day(28)).unwrap();
        let s1 = review(None, Grade::Good, day(27));
        a.save_review(day(27), "c1.prop", 1, true, &s1).unwrap();
        b.add_attempt(day(28), "num.gcd", 2, false, false, Mode::Practice).unwrap();
        b.add_attempt(day(28), "mat.det", 3, true, true, Mode::Test).unwrap();
        b.mark_read("t1.props", day(26)).unwrap();
        b.add_exam(&Exam { subject: "amd".into(), day: day(28), topic: 1, correct: 7, total: 10 }).unwrap();
        let s2 = review(Some(&s1), Grade::Easy, day(29));
        b.save_review(day(29), "c1.prop", 2, false, &s2).unwrap();

        b.snapshot(&snap).unwrap();
        assert_eq!(a.merge(&snap).unwrap(), Merged { received: 5, sent: 2 });
        a.snapshot(&snap).unwrap();
        assert_eq!(b.merge(&snap).unwrap(), Merged { received: 2, sent: 0 });
        b.snapshot(&snap).unwrap();
        assert_eq!(a.merge(&snap).unwrap(), Merged::default());

        for s in [&a, &b] {
            assert_eq!(s.history().unwrap()["num.gcd"], vec![0.0, 1.0]);
            assert_eq!(s.history().unwrap()["mat.det"], vec![0.5]);
            assert_eq!(s.exams("amd").unwrap().len(), 1);
            assert_eq!(s.card_states().unwrap()["c1.prop"], s2);
            assert_eq!(s.read_lessons().unwrap().len(), 1);
            let first: String = s.conn.query_row("SELECT day FROM lesson_read", [], |r| r.get(0)).unwrap();
            assert_eq!(first, "2026-10-26");
        }
        assert_ne!(a.setting("device").unwrap(), b.setting("device").unwrap());
        drop((a, b));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exams_and_streak() {
        let s = Store::open_in_memory().unwrap();
        s.add_exam(&Exam { subject: "amd".into(), day: day(28), topic: 2, correct: 8, total: 10 }).unwrap();
        s.add_exam(&Exam { subject: "ffi".into(), day: day(28), topic: 3, correct: 5, total: 10 }).unwrap();
        assert_eq!(s.exams("amd").unwrap()[0].correct, 8);
        assert_eq!(s.exams("ffi").unwrap().len(), 1);
        s.add_attempt(day(26), "x", 0, true, false, Mode::Practice).unwrap();
        s.add_attempt(day(27), "x", 0, true, false, Mode::Practice).unwrap();
        let days = s.active_days().unwrap();
        assert_eq!(streak(&days, day(28)), 2);
        assert_eq!(streak(&days, day(27)), 2);
        assert_eq!(streak(&days, day(30)), 0);
        assert_eq!(streak(&[], day(30)), 0);
    }
}
