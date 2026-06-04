// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().nth(1).as_deref() == Some("seed") {
        match purrcall_lib::run_seed_cli() {
            Ok(n) => println!("Seeded {n} demo events"),
            Err(e) => {
                eprintln!("seed failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    purrcall_lib::run()
}
