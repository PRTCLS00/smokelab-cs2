//! Print the coverage report as Markdown.
//! Usage: cargo run --example coverage_report [path/to/smokelab.sqlite]
//! Without a path it reports on a fresh database (what ships with the app).
fn main() {
    let tmp = std::env::temp_dir().join("smokelab-coverage-media");
    let db = match std::env::args().nth(1) {
        Some(p) => smokelab_lib::db::Db::open(std::path::Path::new(&p), tmp),
        None => smokelab_lib::db::Db::open_in_memory(tmp),
    }
    .expect("open database");
    print!("{}", db.coverage_markdown().expect("coverage"));
}
