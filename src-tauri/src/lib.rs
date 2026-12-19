use std::path::PathBuf;

use prodio_core::{Project, ABPROJ_SCHEMA_VERSION};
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            create_project,
            save_project,
            load_project,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Prodio desktop application");
}
