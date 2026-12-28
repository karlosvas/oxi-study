pub mod amd;
pub mod classes;
pub mod cloud;
pub mod exercise;
pub mod ffi;
pub mod frac;
pub mod rng;
pub mod store;
pub mod study;
pub mod style;
pub mod subject;
pub mod sync;
pub mod tutor;
pub mod typeset;

mod app;
mod ui;

use std::path::Path;

pub use app::{run, today};
pub use store::Store;

pub fn open_store(data_dir: &Path) -> store::Result<Store> {
    if let Err(e) = std::fs::create_dir_all(data_dir) {
        log::warn!("no se pudo crear {}: {e}", data_dir.display());
    }
    Store::open(&data_dir.join(store::DB_FILE))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("oxide-study"),
    );
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| std::path::PathBuf::from("/data/data/dev.oxide.study/files"));
    let shared = app.external_data_path().unwrap_or_else(|| std::path::PathBuf::from(sync::PHONE_DIR));
    if let Err(e) = slint::android::init(app) {
        log::error!("no se pudo iniciar el backend de Android: {e}");
        return;
    }
    let store = match open_store(&data_dir) {
        Ok(s) => s,
        Err(e) => {
            log::error!("no se pudo abrir la base de datos: {e}");
            return;
        }
    };
    if let Err(e) = run(store, Some(sync::Role::Phone(shared))) {
        log::error!("error en la interfaz: {e}");
    }
}
