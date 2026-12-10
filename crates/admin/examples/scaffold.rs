//! Print the admin handlers and routes for the models in a file:
//! `cargo run -p atoll-admin --features scaffold --example scaffold -- src/models/post.rs`

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: scaffold <model file>");
    let source = std::fs::read_to_string(&path).expect("read the model file");
    let resources = admin::scaffold::read_models(&source).expect("parse the model file");
    for r in &resources {
        println!("// ---- src/http/handlers/admin/{}.rs ----", r.table);
        println!("{}", admin::scaffold::handlers(r));
    }
    println!("// ---- src/routes/web.rs ----");
    print!("{}", admin::scaffold::routes(&resources));
}
