#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Some(exit_code) = goodasnew_desktop_lib::maybe_run_probe_helper() {
        std::process::exit(exit_code);
    }
    goodasnew_desktop_lib::run()
}
