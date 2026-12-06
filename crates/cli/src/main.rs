use std::process;

use goodasnew_core::{HardwareProbe, SystemReport, Verdict, evaluate_verdict};
use serde::Serialize;

#[derive(Serialize)]
struct CliOutput {
    report: SystemReport,
    verdict: Verdict,
}

fn active_probe() -> Box<dyn HardwareProbe> {
    #[cfg(target_os = "linux")]
    {
        Box::new(goodasnew_probe_linux::LinuxProbe::new())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(goodasnew_probe_windows::WindowsProbe::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(goodasnew_probe_macos::MacosProbe::new())
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("goodasnew {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "GoodAsNew {} — second-hand laptop inspector\n\n\
             Usage:\n  goodasnew [OPTIONS]\n\n\
             Options:\n  --json       Emit machine-readable JSON report + verdict\n  \
             -V, --version  Print version\n  -h, --help     Print help",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    let probe = active_probe();
    let report = match probe.probe_all() {
        Ok(report) => report,
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(1);
        }
    };
    let verdict = evaluate_verdict(&report);

    if args.iter().any(|a| a == "--json") {
        let payload = CliOutput { report, verdict };
        match serde_json::to_string_pretty(&payload) {
            Ok(json) => println!("{json}"),
            Err(err) => {
                eprintln!("error serializing output: {err}");
                process::exit(1);
            }
        }
        return;
    }

    println!("GoodAsNew v{}", env!("CARGO_PKG_VERSION"));
    println!(
        "Platform: {} ({}) | Tier: {:?}",
        report.probe_meta.os_name, report.probe_meta.architecture, report.probe_meta.privilege_tier
    );
    println!("Verdict [{:?}]: {}", verdict.zone, verdict.headline);
    println!("{}", verdict.summary);
}
