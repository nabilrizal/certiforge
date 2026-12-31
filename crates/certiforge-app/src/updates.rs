use serde::Serialize;
use tauri::{AppHandle, State, async_runtime::Mutex};

use crate::{EditorError, Result};

#[derive(Default)]
pub struct UpdateInstall(Mutex<()>);

#[derive(Serialize)]
pub struct AvailableUpdate {
    version: String,
    notes: Option<String>,
}

#[cfg(windows)]
async fn query(
    app: &AppHandle,
    timeout_seconds: u64,
) -> Result<Option<tauri_plugin_updater::Update>> {
    use std::time::Duration;
    use tauri_plugin_updater::UpdaterExt;

    let check_error = |error: tauri_plugin_updater::Error| {
        EditorError::new("UpdateCheckFailed", error.to_string())
    };
    app.updater_builder()
        .timeout(Duration::from_secs(timeout_seconds))
        .build()
        .map_err(check_error)?
        .check()
        .await
        .map_err(check_error)
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<Option<AvailableUpdate>> {
    #[cfg(windows)]
    {
        Ok(query(&app, 15).await?.map(|update| AvailableUpdate {
            version: update.version,
            notes: update.body,
        }))
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Ok(None)
    }
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: State<'_, UpdateInstall>,
    version: String,
) -> Result<()> {
    let _install = state
        .0
        .try_lock()
        .map_err(|error| EditorError::new("UpdateInstallInProgress", error.to_string()))?;
    #[cfg(windows)]
    {
        let update = query(&app, 180)
            .await?
            .filter(|update| update.version == version)
            .ok_or_else(|| EditorError::new("UpdateChanged", "Update offer changed".into()))?;
        update
            .download_and_install(|_, _| {}, || {})
            .await
            .map_err(|error| EditorError::new("UpdateInstallFailed", error.to_string()))
    }
    #[cfg(not(windows))]
    {
        let _ = (app, version);
        Err(EditorError::new(
            "UpdateInstallFailed",
            "Updates require Windows".into(),
        ))
    }
}
