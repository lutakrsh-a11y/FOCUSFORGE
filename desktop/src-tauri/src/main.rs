#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use focus_rules::{EvaluationResult, LocalMoment, PolicyBundle};

#[tauri::command]
fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
fn get_platform_info() -> &'static str {
    std::env::consts::OS
}

#[tauri::command]
fn load_default_policy() -> PolicyBundle {
    PolicyBundle::default_policy()
}

#[tauri::command]
fn evaluate_url(
    policy: PolicyBundle,
    url: String,
    weekday: u8,
    minute_of_day: u16,
) -> Result<EvaluationResult, String> {
    policy.validate()?;
    Ok(policy.evaluate_url(&url, LocalMoment { weekday, minute_of_day }))
}

#[tauri::command]
fn evaluate_app(
    policy: PolicyBundle,
    package: String,
    weekday: u8,
    minute_of_day: u16,
) -> Result<EvaluationResult, String> {
    policy.validate()?;
    Ok(policy.evaluate_app_package(&package, LocalMoment { weekday, minute_of_day }))
}

#[tauri::command]
fn export_hosts_block(policy: PolicyBundle) -> Result<String, String> {
    policy.validate()?;
    Ok(policy.export_hosts_block())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            get_platform_info,
            load_default_policy,
            evaluate_url,
            evaluate_app,
            export_hosts_block,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FOCUSFORGE desktop shell");
}
