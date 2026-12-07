use oxide_study::rng::Rng;
use oxide_study::subject;
use oxide_study::typeset::{Look, Typesetter};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let key = args.first().cloned().unwrap_or_default();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let out = args.get(2).cloned().unwrap_or("/tmp".into());
    let t = Typesetter::new();
    let look = Look::new(380.0, 17.0, [30, 34, 48, 255], [200, 190, 170, 255]).accent([62, 84, 211, 255]);
    for s in subject::subjects() {
        for k in s.skills.iter().filter(|k| k.key.starts_with(&key)) {
            let e = (k.generate)(&mut Rng::new(seed));
            let doc = format!(
                "*{}* · `{}`\n\n{}\n\n#line(length: 100%, stroke: 0.5pt + rule)\n*Respuesta:* {}\n\n{}\n\n#line(length: 100%, stroke: 0.5pt + rule)\n{}",
                k.name,
                k.key,
                e.statement(),
                e.answer_text(),
                e.options.join(" · "),
                e.solution
            );
            match t.render(&doc, &look) {
                Ok(r) => {
                    let path = format!("{out}/{}.svg", k.key);
                    std::fs::write(&path, r.svg).unwrap();
                    println!("{path}");
                }
                Err(err) => println!("ERROR {}: {err}", k.key),
            }
        }
    }
}
