use goodasnew_core::{HardwareProbe, VerdictZone, evaluate_verdict};
use serde::Serialize;

#[derive(Serialize)]
pub struct AppInfo {
    name: String,
    version: String,
    os_name: String,
    architecture: String,
    privilege_tier: String,
    verdict_zone: VerdictZone,
    verdict_headline: String,
    verdict_summary: String,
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

#[tauri::command]
fn get_app_info() -> Result<AppInfo, String> {
    let probe = active_probe();
    let report = probe.probe_all().map_err(|err| err.to_string())?;
    let verdict = evaluate_verdict(&report);
    let tier = match report.probe_meta.privilege_tier {
        goodasnew_core::PrivilegeTier::Standard => "standard",
        goodasnew_core::PrivilegeTier::Elevated => "elevated",
    };

    Ok(AppInfo {
        name: "GoodAsNew".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        os_name: report.probe_meta.os_name,
        architecture: report.probe_meta.architecture,
        privilege_tier: tier.to_string(),
        verdict_zone: verdict.zone,
        verdict_headline: verdict.headline,
        verdict_summary: verdict.summary,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_app_info])
        .run(tauri::generate_context!())
        .expect("error while running GoodAsNew application");
}
