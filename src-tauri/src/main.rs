#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod text;

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Inspection {
    bytes: usize,
    scalar_values: usize,
    lines: usize,
    os: &'static str,
    architecture: &'static str,
    process_id: u32,
}

#[tauri::command]
fn inspect_text(text: &str) -> Result<Inspection, &'static str> {
    let stats = text::inspect(text)?;

    Ok(Inspection {
        bytes: stats.bytes,
        scalar_values: stats.scalar_values,
        lines: stats.lines,
        os: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        process_id: std::process::id(),
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![inspect_text])
        .run(tauri::generate_context!())
        .expect("failed to run the Tauri application");
}
