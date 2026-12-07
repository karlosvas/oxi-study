use oxide_study::typeset::{Look, Typesetter};

fn main() {
    let t = Typesetter::new();
    let src = std::fs::read_to_string(std::env::args().nth(1).expect("fichero")).unwrap();
    let out = std::env::args().nth(2).unwrap_or("/tmp/probe.svg".into());
    let look = Look::new(400.0, 17.0, [30, 34, 48, 255], [190, 180, 160, 255]);
    match t.render(&src, &look) {
        Ok(r) => {
            std::fs::write(&out, r.svg).unwrap();
            println!("ok {}x{}", r.width, r.height);
        }
        Err(e) => println!("ERROR: {e}"),
    }
}
