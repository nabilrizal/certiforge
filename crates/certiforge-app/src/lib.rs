pub mod editor;
mod export;
mod presets;
mod updates;

use std::path::PathBuf;

use certiforge_core::{ConflictPolicy, ImportOptions, Project};
use editor::{
    AssetInfo, DatasetPage, DatasetSummary, Editor, EditorError, OpenProject, Preview,
    PreviewCatalog,
};
use export::{ExportAction, ExportJobs, ExportPreview, ExportStatus, RetryMode};
use tauri::{Manager, Runtime, State};

type Result<T> = std::result::Result<T, EditorError>;

async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| EditorError::new("Internal", error.to_string()))?
        .map_err(EditorError::from)
}

#[tauri::command]
async fn new_project(state: State<'_, Editor>, demo: bool) -> Result<Project> {
    let editor = state.inner().clone();
    blocking(move || editor.new_project(demo)).await
}

#[tauri::command]
async fn new_preset(state: State<'_, Editor>, id: String, english: bool) -> Result<Project> {
    let editor = state.inner().clone();
    blocking(move || editor.new_preset(&id, english)).await
}

#[tauri::command]
async fn preview_catalog(
    state: State<'_, Editor>,
    query: String,
    column: Option<String>,
) -> Result<PreviewCatalog> {
    let editor = state.inner().clone();
    blocking(move || editor.preview_catalog(&query, column.as_deref())).await
}

#[tauri::command]
async fn inspect_export(
    state: State<'_, Editor>,
    project: Project,
    output: Option<PathBuf>,
) -> Result<ExportPreview> {
    let editor = state.inner().clone();
    blocking(move || editor.export_input(project)?.inspect(output.as_deref())).await
}

#[tauri::command]
async fn start_export(
    state: State<'_, Editor>,
    jobs: State<'_, ExportJobs>,
    project: Project,
    output: PathBuf,
    conflict: ConflictPolicy,
    confirmed: bool,
) -> Result<ExportStatus> {
    let editor = state.inner().clone();
    let jobs = jobs.inner().clone();
    blocking(move || jobs.start(editor.export_input(project)?, output, conflict, confirmed)).await
}

#[tauri::command]
fn get_export_status(jobs: State<'_, ExportJobs>, id: String) -> Result<ExportStatus> {
    Ok(jobs.status(&id)?)
}

#[tauri::command]
fn control_export(
    jobs: State<'_, ExportJobs>,
    id: String,
    action: ExportAction,
) -> Result<ExportStatus> {
    Ok(jobs.control(&id, action)?)
}

#[tauri::command]
fn retry_export(jobs: State<'_, ExportJobs>, id: String, mode: RetryMode) -> Result<ExportStatus> {
    Ok(jobs.retry(&id, mode)?)
}

#[tauri::command]
fn reveal_export(jobs: State<'_, ExportJobs>, id: String, report: bool) -> Result<()> {
    Ok(jobs.reveal(&id, report)?)
}

#[tauri::command]
async fn load_project(state: State<'_, Editor>, path: String) -> Result<OpenProject> {
    let editor = state.inner().clone();
    blocking(move || editor.load_project(path.as_ref())).await
}

#[tauri::command]
async fn restore_project(state: State<'_, Editor>) -> Result<Option<OpenProject>> {
    let editor = state.inner().clone();
    blocking(move || editor.restore()).await
}

#[tauri::command]
async fn has_recovery(state: State<'_, Editor>) -> Result<bool> {
    let editor = state.inner().clone();
    blocking(move || editor.has_recovery()).await
}

#[tauri::command]
async fn save_project(
    state: State<'_, Editor>,
    project: Project,
    path: Option<String>,
) -> Result<()> {
    let editor = state.inner().clone();
    blocking(move || editor.save_project(project, path.as_deref().map(std::path::Path::new))).await
}

#[tauri::command]
async fn add_asset(
    state: State<'_, Editor>,
    path: String,
    kind: String,
    page: Option<u16>,
) -> Result<AssetInfo> {
    let editor = state.inner().clone();
    blocking(move || editor.add_asset(path.as_ref(), &kind, page.unwrap_or(0))).await
}

#[tauri::command]
async fn get_preview(
    state: State<'_, Editor>,
    project: Project,
    row: Option<u32>,
) -> Result<Preview> {
    let editor = state.inner().clone();
    blocking(move || editor.preview(project, row)).await
}

#[tauri::command]
async fn import_data(
    state: State<'_, Editor>,
    path: Option<String>,
    options: ImportOptions,
) -> Result<DatasetSummary> {
    let editor = state.inner().clone();
    blocking(move || editor.import(path.as_deref().map(std::path::Path::new), options)).await
}

#[tauri::command]
async fn get_rows(state: State<'_, Editor>, offset: usize, limit: usize) -> Result<DatasetPage> {
    let editor = state.inner().clone();
    blocking(move || editor.rows(offset, limit)).await
}

#[tauri::command]
async fn edit_row(
    state: State<'_, Editor>,
    index: u32,
    column: Option<usize>,
    value: Option<String>,
    skipped: Option<bool>,
) -> Result<()> {
    let editor = state.inner().clone();
    blocking(move || editor.edit_row(index, column.zip(value), skipped)).await
}

#[tauri::command]
async fn validate_data(state: State<'_, Editor>, project: Project) -> Result<DatasetSummary> {
    let editor = state.inner().clone();
    blocking(move || editor.validate(project)).await
}

#[tauri::command]
async fn save_csv(
    state: State<'_, Editor>,
    path: String,
    headers: Option<Vec<String>>,
) -> Result<()> {
    let editor = state.inner().clone();
    blocking(move || editor.save_csv(path.as_ref(), headers)).await
}

fn focus_primary<R: Runtime>(app: &tauri::AppHandle<R>, _: Vec<String>, _: String) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn run() {
    let app = tauri::Builder::default();
    #[cfg(windows)]
    let app = app.plugin(tauri_plugin_updater::Builder::new().build());
    app.plugin(tauri_plugin_single_instance::init(focus_primary))
        .plugin(tauri_plugin_dialog::init())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && window.state::<ExportJobs>().is_active()
            {
                api.prevent_close();
            }
        })
        .setup(|app| {
            let autosave = app.path().app_local_data_dir()?.join("autosave");
            app.manage(Editor::new(autosave));
            app.manage(ExportJobs::default());
            app.manage(updates::UpdateInstall::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            new_project,
            new_preset,
            preview_catalog,
            inspect_export,
            start_export,
            get_export_status,
            control_export,
            retry_export,
            reveal_export,
            updates::check_for_update,
            updates::install_update,
            load_project,
            restore_project,
            has_recovery,
            save_project,
            add_asset,
            get_preview,
            import_data,
            get_rows,
            edit_row,
            validate_data,
            save_csv,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run CertiForge desktop");
}
