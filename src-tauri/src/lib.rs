use std::path::PathBuf;

use prodio_core::{exclude_broken, scan_paths, IngestReport, Project, ABPROJ_SCHEMA_VERSION};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl From<prodio_core::ProdioError> for ApiError {
    fn from(err: prodio_core::ProdioError) -> Self {
        Self {
            code: "CORE_ERROR".to_string(),
            message: err.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub schema_version: u32,
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        name: "Prodio".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        schema_version: ABPROJ_SCHEMA_VERSION,
    }
}

#[tauri::command]
fn create_project(name: String) -> Project {
    Project::new(name)
}

#[tauri::command]
fn save_project(project: Project, path: String) -> Result<(), ApiError> {
    project.save_to_path(&PathBuf::from(path))?;
    Ok(())
}

#[tauri::command]
fn load_project(path: String) -> Result<Project, ApiError> {
    let project = Project::load_from_path(&PathBuf::from(path))?;
    Ok(project)
}

#[tauri::command]
fn scan_inputs(paths: Vec<String>) -> Result<IngestReport, ApiError> {
    let pb: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let report = scan_paths(&pb)?;
    Ok(report)
}

#[tauri::command]
fn exclude_broken_inputs(report: IngestReport) -> IngestReport {
    exclude_broken(&report)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            create_project,
            save_project,
            load_project,
            scan_inputs,
            exclude_broken_inputs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Prodio desktop application");
}
