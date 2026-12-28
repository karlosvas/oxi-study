use std::time::Duration;

use serde_json::{Value, json};

use crate::store::{CloudRow, Merged, Store};

const URL: &str = env!("OXIDE_STUDY_CLOUD_URL");
pub const USER: &str = "cloud_user";
const TOKEN: &str = "cloud_token";
const CURSOR: &str = "cloud_cursor";
const BATCH: usize = 500;
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Offline,
    BadCredentials,
    Expired,
    TooMany,
    Server(String),
}

impl Error {
    pub fn message(&self) -> String {
        match self {
            Error::Offline => "Sin conexión. Se sincronizará cuando vuelva la red.".into(),
            Error::BadCredentials => "Usuario o contraseña incorrectos.".into(),
            Error::Expired => "La sesión se ha cerrado. Vuelve a entrar.".into(),
            Error::TooMany => "Demasiados intentos. Espera 15 minutos.".into(),
            Error::Server(e) => e.clone(),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        Error::Server(format!("Error en la base de datos: {e}"))
    }
}

fn base() -> Result<String, Error> {
    let url = std::env::var("OXIDE_STUDY_CLOUD").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| URL.into());
    if url.is_empty() {
        return Err(Error::Server("Esta versión de la app no tiene servidor configurado.".into()));
    }
    Ok(url)
}

pub fn device_name() -> &'static str {
    if cfg!(target_os = "android") { "Móvil" } else { "PC" }
}

fn post(path: &str, token: Option<&str>, body: &Value) -> Result<Value, Error> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .user_agent("oxide-study")
        .http_status_as_error(false)
        .build()
        .new_agent();
    let mut req = agent.post(format!("{}{path}", base()?)).header("Content-Type", "application/json");
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    let mut resp = req.send(body.to_string()).map_err(|e| {
        log::warn!("nube {path}: {e}");
        Error::Offline
    })?;
    let status = resp.status().as_u16();
    let text = resp.body_mut().read_to_string().unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    match status {
        200..=299 => Ok(v),
        401 if v["error"] == "bad_credentials" => Err(Error::BadCredentials),
        401 => Err(Error::Expired),
        429 => Err(Error::TooMany),
        _ => {
            log::warn!("nube {path}: {status} {text}");
            Err(Error::Server(format!("El servidor ha respondido {status}.")))
        }
    }
}

pub fn user(store: &Store) -> Option<String> {
    let logged = store.setting(TOKEN).ok().flatten().is_some();
    if logged { store.setting(USER).ok().flatten() } else { None }
}

pub fn login(store: &Store, user: &str, password: &str) -> Result<String, Error> {
    let v = post("/v1/login", None, &json!({ "user": user.trim(), "password": password, "device": device_name() }))?;
    let (Some(token), Some(name)) = (v["token"].as_str(), v["user"].as_str()) else {
        return Err(Error::Server("Respuesta extraña del servidor.".into()));
    };
    store.set_setting(TOKEN, token)?;
    store.set_setting(USER, name)?;
    store.set_setting(CURSOR, "0")?;
    store.cloud_reset()?;
    Ok(name.to_string())
}

pub fn logout(store: &Store) {
    if let Ok(Some(token)) = store.setting(TOKEN) {
        let _ = post("/v1/logout", Some(&token), &json!({}));
    }
    forget(store);
}

fn forget(store: &Store) {
    for key in [TOKEN, USER, CURSOR] {
        if let Err(e) = store.clear_setting(key) {
            log::error!("no se pudo borrar {key}: {e}");
        }
    }
}

pub fn sync(store: &Store) -> Result<Merged, Error> {
    let Some(token) = store.setting(TOKEN)? else { return Err(Error::Expired) };
    let mut merged = Merged::default();
    loop {
        let rows = store.cloud_pending(BATCH)?;
        let cursor: i64 = store.setting(CURSOR)?.and_then(|c| c.parse().ok()).unwrap_or(0);
        let body = json!({
            "cursor": cursor,
            "rows": rows.iter().map(|r| json!({ "kind": r.kind, "uid": r.uid, "data": r.data })).collect::<Vec<_>>(),
        });
        let v = match post("/v1/sync", Some(&token), &body) {
            Err(Error::Expired) => {
                forget(store);
                return Err(Error::Expired);
            }
            other => other?,
        };
        store.cloud_mark(&rows)?;
        merged.sent += rows.len();
        let incoming: Vec<CloudRow> = v["rows"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|r| {
                        Some(CloudRow { kind: r["kind"].as_str()?.into(), uid: r["uid"].as_str()?.into(), data: r["data"].as_str()?.into() })
                    })
                    .collect()
            })
            .unwrap_or_default();
        merged.received += store.cloud_apply(&incoming)?;
        if let Some(c) = v["cursor"].as_i64() {
            store.set_setting(CURSOR, &c.to_string())?;
        }
        if rows.len() < BATCH && !v["more"].as_bool().unwrap_or(false) {
            return Ok(merged);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Exam, Mode};

    #[test]
    #[ignore = "necesita el Worker en marcha: OXIDE_STUDY_CLOUD, OXIDE_STUDY_USER y OXIDE_STUDY_PASS"]
    fn two_devices_share_progress() {
        let user = std::env::var("OXIDE_STUDY_USER").unwrap();
        let pass = std::env::var("OXIDE_STUDY_PASS").unwrap();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let pc = Store::open_in_memory().unwrap();
        let phone = Store::open_in_memory().unwrap();
        pc.add_attempt(day, "mat.det", 42, true, false, Mode::Practice).unwrap();

        assert_eq!(login(&pc, &user, "mala"), Err(Error::BadCredentials));
        login(&pc, &user, &pass).unwrap();
        login(&phone, &user, &pass).unwrap();
        assert_eq!(super::user(&phone), Some(user.to_lowercase()));
        assert!(sync(&pc).unwrap().sent >= 1);
        assert!(sync(&phone).unwrap().received >= 1);
        assert!(phone.history().unwrap().contains_key("mat.det"));

        phone.add_exam(&Exam { subject: "amd".into(), day, topic: 4, correct: 9, total: 10 }).unwrap();
        assert_eq!(sync(&phone).unwrap().sent, 1);
        assert_eq!(sync(&pc).unwrap().received, 1);
        assert_eq!(sync(&pc).unwrap(), Merged::default());

        logout(&phone);
        assert_eq!(super::user(&phone), None);
        assert_eq!(sync(&phone), Err(Error::Expired));
    }
}
