use std::path::PathBuf;

use oxide_study::classes::library;

struct StderrLogger;

impl log::Log for StderrLogger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("[{}] {}", r.level(), r.args());
        }
    }
    fn flush(&self) {}
}

fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("oxide-study")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    static LOGGER: StderrLogger = StderrLogger;
    let _ = log::set_logger(&LOGGER).map(|()| log::set_max_level(log::LevelFilter::Info));

    let store = oxide_study::open_store(&data_dir())?;
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|a| a == "importar") {
        let files: Vec<PathBuf> = args.map(PathBuf::from).collect();
        let done = library::import(&store, &data_dir().join(library::FOLDER), &files, "amd")?;
        println!("Clases: {}. Respuestas: {}.", done.ids.join(", "), done.answers);
        return Ok(());
    }
    oxide_study::run(store, Some(oxide_study::sync::Role::Pc(data_dir().join(oxide_study::store::DB_FILE))))?;
    Ok(())
}
