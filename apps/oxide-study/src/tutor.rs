const NEW_CHAT: &str = "https://claude.ai/new?q=";

const RULES: &str = "Eres mi tutor. Soy alumno de primero de Ingeniería Informática en la UNIR y acabo de fallar este ejercicio en mi app de estudio. Reglas estrictas para tu respuesta:
- Habla solo de este ejercicio y de los conceptos que hacen falta para entenderlo. Si te pido otra cosa, recuérdame que solo puedes ayudarme con este ejercicio.
- Explica en qué me he equivocado y cuál es la idea clave, paso a paso y con los valores concretos del ejercicio. Si hay un atajo útil, dímelo.
- La solución oficial es correcta: no la contradigas ni inventes otro resultado.
- Responde en español, en un tono cercano, en 150 palabras como mucho y sin saludos.
- Las fórmulas del ejercicio están escritas en sintaxis de Typst (por ejemplo `not r or p`, `->` es «implica», `10^(-6)`).";

pub fn prompt(subject: &str, topic: &str, skill: &str, statement: &str, options: &[String], solution: &str) -> String {
    let mut out = format!("{RULES}\n\nAsignatura: {subject}\nTema: {topic}\nTipo de ejercicio: {skill}\n\nEnunciado:\n{statement}\n");
    if !options.is_empty() {
        out.push_str("\nOpciones:\n");
        for o in options {
            out.push_str(&format!("- {o}\n"));
        }
    }
    out.push_str(&format!("\nMi respuesta, la respuesta correcta y la solución oficial:\n{solution}\n\n¿Por qué he fallado?"));
    out
}

pub fn url(prompt: &str) -> String {
    let mut out = String::from(NEW_CHAT);
    for b in prompt.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(not(target_os = "android"))]
pub fn ask(prompt: &str) -> Result<(), String> {
    std::process::Command::new("xdg-open").arg(url(prompt)).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_os = "android")]
const CLAUDE_APP: &str = "com.anthropic.claude";

#[cfg(target_os = "android")]
pub fn ask(prompt: &str) -> Result<(), String> {
    use jni::JNIEnv;
    use jni::JavaVM;
    use jni::objects::JObject;

    const NEW_TASK: i32 = 0x1000_0000;

    fn intent<'a>(env: &mut JNIEnv<'a>, action: &str) -> jni::errors::Result<JObject<'a>> {
        let action = env.new_string(action)?;
        let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[(&action).into()])?;
        env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[NEW_TASK.into()])?;
        Ok(intent)
    }

    fn start(env: &mut JNIEnv, activity: &JObject, intent: &JObject) -> jni::errors::Result<()> {
        env.call_method(activity, "startActivity", "(Landroid/content/Intent;)V", &[intent.into()])?;
        Ok(())
    }

    fn share(env: &mut JNIEnv, activity: &JObject, prompt: &str) -> jni::errors::Result<()> {
        let it = intent(env, "android.intent.action.SEND")?;
        let mime = env.new_string("text/plain")?;
        env.call_method(&it, "setType", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&mime).into()])?;
        let key = env.new_string("android.intent.extra.TEXT")?;
        let text = env.new_string(prompt)?;
        env.call_method(&it, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[(&key).into(), (&text).into()])?;
        let package = env.new_string(CLAUDE_APP)?;
        env.call_method(&it, "setPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&package).into()])?;
        start(env, activity, &it)
    }

    fn launch(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<()> {
        let pm = env.call_method(activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?.l()?;
        let package = env.new_string(CLAUDE_APP)?;
        let it = env
            .call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[(&package).into()])?
            .l()?;
        if it.is_null() {
            return Err(jni::errors::Error::NullPtr("getLaunchIntentForPackage"));
        }
        env.call_method(&it, "addFlags", "(I)Landroid/content/Intent;", &[NEW_TASK.into()])?;
        start(env, activity, &it)
    }

    fn view(env: &mut JNIEnv, activity: &JObject, link: &str) -> jni::errors::Result<()> {
        let it = intent(env, "android.intent.action.VIEW")?;
        let text = env.new_string(link)?;
        let uri = env
            .call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&text).into()])?
            .l()?;
        env.call_method(&it, "setData", "(Landroid/net/Uri;)Landroid/content/Intent;", &[(&uri).into()])?;
        start(env, activity, &it)
    }

    fn report(env: &mut JNIEnv, what: &str, e: &jni::errors::Error) {
        log::warn!("claude ({what}): {e}");
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
    }

    let ctx = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let activity = unsafe { JObject::from_raw(ctx.context().cast()) };
    let Err(e) = share(&mut env, &activity, prompt) else { return Ok(()) };
    report(&mut env, "compartir", &e);
    let Err(e) = launch(&mut env, &activity) else { return Ok(()) };
    report(&mut env, "abrir la app", &e);
    let Err(e) = view(&mut env, &activity, &url(prompt)) else { return Ok(()) };
    report(&mut env, "enlace", &e);
    Err(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_has_everything() {
        let p = prompt("Álgebra", "T1", "Valor de verdad", "Con $p = V$…", &["Verdadera (V)".into(), "Falsa (F)".into()], "*Tu respuesta:* Falsa");
        assert!(p.starts_with("Eres mi tutor."));
        assert!(p.contains("Tema: T1"));
        assert!(p.contains("- Falsa (F)"));
        assert!(p.ends_with("¿Por qué he fallado?"));
    }

    #[test]
    fn url_is_encoded() {
        assert_eq!(url("¿p or q?"), "https://claude.ai/new?q=%C2%BFp%20or%20q%3F");
        assert!(url(&"a".repeat(10)).ends_with("aaaaaaaaaa"));
    }
}
