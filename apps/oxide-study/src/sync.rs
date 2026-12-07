use std::path::{Path, PathBuf};
use std::process::Command;

use crate::store::{Merged, Store};

pub enum Role {
    Phone(PathBuf),
    Pc(PathBuf),
}

pub const PHONE_DIR: &str = "/sdcard/Android/data/dev.oxide.study/files";
pub const FROM_PHONE: &str = "phone.sqlite3";
pub const FROM_PC: &str = "pc.sqlite3";

pub fn publish(store: &Store, dir: &Path) {
    if let Err(e) = store.snapshot(&dir.join(FROM_PHONE)) {
        log::error!("no se pudo dejar la copia para el PC: {e}");
    }
}

pub fn receive(store: &Store, dir: &Path) -> Option<Merged> {
    let incoming = dir.join(FROM_PC);
    if !incoming.exists() {
        return None;
    }
    let merged = store.merge(&incoming);
    if let Err(e) = std::fs::remove_file(&incoming) {
        log::error!("no se pudo borrar {}: {e}", incoming.display());
    }
    match merged {
        Ok(m) => {
            publish(store, dir);
            Some(m)
        }
        Err(e) => {
            log::error!("no se pudieron unir los datos del PC: {e}");
            None
        }
    }
}

fn adb() -> PathBuf {
    let sdk = std::env::var_os("ANDROID_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Android/Sdk")));
    sdk.map(|s| s.join("platform-tools/adb")).filter(|p| p.exists()).unwrap_or_else(|| PathBuf::from("adb"))
}

fn run(args: &[&str]) -> Result<String, String> {
    let out = Command::new(adb()).args(args).output().map_err(|_| "No encuentro adb en este ordenador.".to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        log::warn!("adb {}: {err}", args.join(" "));
        Err(err)
    }
}

pub fn with_phone(db: &Path) -> Result<Merged, String> {
    match run(&["get-state"]).as_deref() {
        Ok("device") => {}
        Err(e) if e.contains("unauthorized") => return Err("Acepta la depuración USB en el móvil.".into()),
        _ => return Err("Conecta el móvil por USB.".into()),
    }
    let tmp = std::env::temp_dir().join("oxide-study-sync");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let (phone, pc) = (tmp.join(FROM_PHONE), tmp.join(FROM_PC));
    let _ = std::fs::remove_file(&phone);
    run(&["pull", &format!("{PHONE_DIR}/{FROM_PHONE}"), &phone.to_string_lossy()])
        .map_err(|_| "Abre la app en el móvil (versión nueva) y vuelve a probar.".to_string())?;
    let store = Store::open(db).map_err(|e| e.to_string())?;
    let merged = store.merge(&phone).map_err(|e| match e {
        rusqlite::Error::InvalidQuery => "Actualiza la app del móvil.".to_string(),
        e => e.to_string(),
    })?;
    store.snapshot(&pc).map_err(|e| e.to_string())?;
    let part = format!("{PHONE_DIR}/{FROM_PC}.part");
    run(&["push", &pc.to_string_lossy(), &part]).map_err(|_| "No se pudo copiar al móvil.".to_string())?;
    run(&["shell", "mv", &part, &format!("{PHONE_DIR}/{FROM_PC}")]).map_err(|_| "No se pudo copiar al móvil.".to_string())?;
    let _ = std::fs::remove_file(&phone);
    let _ = std::fs::remove_file(&pc);
    Ok(merged)
}
