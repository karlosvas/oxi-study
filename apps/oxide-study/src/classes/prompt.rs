use super::{mmss, subs};
use super::subs::Cue;

/// Goes in the link: the rest is too long for it and is pasted.
pub const OPENING: &str = "Voy a pegar aquí las instrucciones y la transcripción de una clase. Síguelas y devuélveme solo el JSON.";

const RULES: &str = r#"Convierte esta clase grabada en un JSON para mi app de estudio. La transcripción está al final, con el segundo en el que empieza cada trozo entre corchetes.

Devuelve solo el JSON, completo y válido, en un único bloque de código. Este es el formato:

{
  "nombre": "Nombre corto de la clase",
  "fin": 5606,
  "capitulos": [
    { "inicio": 0, "titulo": "Saludo y avisos" },
    {
      "inicio": 136,
      "titulo": "Qué significa que d divide a a",
      "tituloTex": "Qué significa que $d$ divide a $a$",
      "html": "<p>Todo pasa en los <b>enteros</b>, $\\mathbb{Z}$.</p><p>$$d \\mid a \\iff a = d \\cdot q$$</p>",
      "ojo": "Solo si el profesor se equivoca o hay una trampa habitual.",
      "pregunta": {
        "texto": "¿Cuál es verdadera?",
        "opciones": ["$4 \\mid 12$", "$12 \\mid 4$", "$4 \\mid 10$"],
        "porque": "$12 = 4 \\cdot 3$.",
        "fallos": ["Está al revés: 12 no cabe en 4.", "$10 = 4 \\cdot 2{,}5$, y 2,5 no es entero."],
        "explicacion": "<p>El pequeño va <b>delante</b>.</p>"
      }
    }
  ]
}

Capítulos
- Cubren la clase entera, en orden. «inicio» es el segundo en el que se empieza a hablar de ese tema, sacado de los corchetes. El primero empieza en 0.
- De 3 a 10 minutos cada uno, cortando donde cambia el tema de verdad. Títulos concretos y distintos entre sí.
- Los trozos sin materia (saludos, avisos, esperas, preguntas de organización) son capítulos aparte, solo con «inicio» y «titulo». La app se los salta.

Apuntes («html»)
- Lo que hay que saber de ese trozo, breve y claro, con los ejemplos y números de la clase. No resumas lo que «se comenta»: explica la materia.
- Solo estas etiquetas: p, b, i, u, s, ul, ol, li, br, code, table, tr, th, td.
- La transcripción es automática y escribe mal muchos términos: corrígelos por el contexto. Si algo no se entiende, no te lo inventes.

Preguntas
- Una por cada capítulo con materia, que obligue a razonar o a calcular y no a recordar una frase.
- La opción correcta va siempre la primera (la app las baraja). Dos o tres incorrectas, cada una con un error típico.
- «fallos» explica por qué está mal cada incorrecta, en el mismo orden. «porque» dice en una frase por qué la buena es la buena. «explicacion» lo desarrolla paso a paso.
- Resuelve tú cada pregunta antes de escribirla y comprueba que solo hay una opción correcta.

Fórmulas
- En LaTeX: $…$ dentro del texto y $$…$$ en su propia línea. La barra va doble por ser JSON: \\frac. En «titulo» no pongas fórmulas; usa «tituloTex».
- Matrices con \\begin{pmatrix} o \\begin{array}{cc|c}. Varias líneas con \\begin{aligned}.
- La coma decimal se escribe 2{,}5.

No pongas nombres de alumnos ni nada personal que se oiga en la clase."#;

pub fn full(name: &str, duration: f64, cues: &[Cue]) -> String {
    let end = duration.max(cues.last().map_or(0.0, |c| c.end)).round() as i64;
    format!("{RULES}\n\nClase: {name}\nDuración: {end} segundos ({}). Pon {end} en «fin».\n\nTranscripción:\n{}\n", mmss(end as f64), subs::transcript(cues))
}

pub fn doubt(class: &str, chapter: &str, q: &super::Question, chosen: usize) -> String {
    let p = super::markup::plain;
    let options: String = q.options.iter().map(|o| format!("- {}\n", p(o))).collect();
    format!(
        "Eres mi tutor. Acabo de fallar esta pregunta sobre una clase grabada. Habla solo de esta pregunta y de lo que hace falta para entenderla, en español, paso a paso y en 150 palabras como mucho.\n\nClase: {class}\nTema: {chapter}\n\nPregunta: {}\nOpciones:\n{options}\nHe elegido: {}\nLa correcta es: {}\nExplicación: {} {}\n\n¿Por qué he fallado?",
        p(&q.text),
        p(q.options.get(chosen).map_or("", String::as_str)),
        p(&q.options[0]),
        p(&q.why),
        p(&q.explanation),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_of_the_prompt_is_a_valid_class() {
        let example = RULES.split("Capítulos\n").next().unwrap();
        let c = crate::classes::parse(example).unwrap();
        assert_eq!(c.chapters.len(), 2);
        assert!(c.chapters[0].filler() && c.chapters[1].question.is_some());
        let p = full("Clase 8", 100.4, &[Cue { start: 3.0, end: 4.0, text: "Hola".into() }]);
        assert!(p.contains("Pon 100 en «fin»") && p.ends_with("[3] Hola\n"));
    }
}
