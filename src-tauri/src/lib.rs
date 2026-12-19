use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use prodio_core::{
    apply_metadata_profile, apply_selected_diff, assemble_volume, auto_split_chapters,
    clean_slate_strip_tags, exclude_broken, export_multi, export_multi_with_progress,
    extract_book_clues, extract_waveform_peaks, fetch_cover_candidates, fetch_metadata_candidates,
    generate_intro_script, llm_rewrite_blurb, normalize_genres, plan_export, process_inbox_once,
    render_square_cover, research_book_with_provider, resolve_ffmpeg_details,
    rewrite_blurb_house_style, scan_paths, score_covers_with_vision, test_llm_connection,
    BatchQueue, BlurbRewrite, Book, Chapter, ConnectionTestReport, CoverCandidate, CoverRecipe,
    ExportPlan, ExportProgress, ExportRequest, FfmpegResolution, IngestReport, IntroOutroBinding,
    JobState, JobStatus, LlmProviderConfig, Metadata, MetadataCandidate, MetadataProfile,
    MultiExportReport, MultiExportRequest, OsKeyringStore, Project, ReqwestHttpTransport,
    ResearchProposal, SearchProviderKind, SecretStore, SilenceSplitConfig, VolumeAssembly,
    VolumeChapterStyle, WatchDaemon, WatchDaemonStatus, WatchRule, WatchRunRecord, WaveformPeaks,
    WhisperCliTranscriber, ABPROJ_SCHEMA_VERSION,
};
use serde::{Deserialize, Serialize};
use tauri::State;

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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSnapshot {
    pub max_threads: usize,
    pub paused: bool,
    pub jobs: Vec<JobStatus>,
}

struct AppState {
    queue: Arc<BatchQueue>,
    watch_processed: Arc<Mutex<HashSet<PathBuf>>>,
    watch_daemon: Mutex<Option<WatchDaemon>>,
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
fn check_ffmpeg_status() -> FfmpegResolution {
    resolve_ffmpeg_details()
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

#[tauri::command]
fn plan_export_cmd(request: ExportRequest) -> ExportPlan {
    plan_export(&request)
}

#[tauri::command]
fn run_multi_export(request: MultiExportRequest) -> Result<MultiExportReport, ApiError> {
    let report = export_multi(&request)?;
    Ok(report)
}

#[tauri::command]
fn get_queue_snapshot(state: State<'_, AppState>) -> QueueSnapshot {
    QueueSnapshot {
        max_threads: state.queue.max_threads(),
        paused: state.queue.is_paused(),
        jobs: state.queue.list_jobs(),
    }
}

#[tauri::command]
fn enqueue_job(label: String, state: State<'_, AppState>) -> String {
    state.queue.enqueue(label)
}

#[tauri::command]
fn enqueue_export_job(
    label: String,
    request: MultiExportRequest,
    state: State<'_, AppState>,
) -> String {
    let job_id = state.queue.enqueue(label);
    let out_dir_str = request.output_dir.to_string_lossy().to_string();
    state.queue.set_output_dir(&job_id, out_dir_str);
    let queue = Arc::clone(&state.queue);
    let id_clone = job_id.clone();

    tauri::async_runtime::spawn(async move {
        queue.update_job(
            &id_clone,
            JobState::Running,
            ExportProgress {
                percent: 2.0,
                out_time_ms: 0,
                eta_secs: None,
                stage: "starting".to_string(),
            },
            None,
        );
        let q_prog = Arc::clone(&queue);
        let id_prog = id_clone.clone();
        let res = tokio::task::spawn_blocking(move || {
            export_multi_with_progress(&request, |p| {
                q_prog.update_job(&id_prog, JobState::Running, p, None);
            })
        })
        .await;
        match res {
            Ok(Ok(_report)) => {
                queue.update_job(
                    &id_clone,
                    JobState::Completed,
                    ExportProgress {
                        percent: 100.0,
                        out_time_ms: 0,
                        eta_secs: Some(0),
                        stage: "completed".to_string(),
                    },
                    None,
                );
            }
            Ok(Err(e)) => {
                queue.update_job(
                    &id_clone,
                    JobState::Failed,
                    ExportProgress {
                        percent: 0.0,
                        out_time_ms: 0,
                        eta_secs: None,
                        stage: "failed".to_string(),
                    },
                    Some(e.to_string()),
                );
            }
            Err(e) => {
                queue.update_job(
                    &id_clone,
                    JobState::Failed,
                    ExportProgress {
                        percent: 0.0,
                        out_time_ms: 0,
                        eta_secs: None,
                        stage: "failed".to_string(),
                    },
                    Some(e.to_string()),
                );
            }
        }
    });

    job_id
}

#[tauri::command]
fn reveal_in_finder(path: String) -> Result<(), ApiError> {
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = std::process::Command::new("explorer");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = std::process::Command::new("xdg-open");

    cmd.arg(&path).spawn().map_err(|e| ApiError {
        code: "REVEAL_ERROR".to_string(),
        message: format!("Could not open folder '{path}': {e}"),
    })?;
    Ok(())
}

#[tauri::command]
fn set_queue_paused(paused: bool, state: State<'_, AppState>) -> QueueSnapshot {
    if paused {
        state.queue.pause();
    } else {
        state.queue.resume();
    }
    get_queue_snapshot(state)
}

#[tauri::command]
fn set_max_threads(threads: usize, state: State<'_, AppState>) -> QueueSnapshot {
    state.queue.set_max_threads(threads);
    get_queue_snapshot(state)
}

#[tauri::command]
fn cancel_job(job_id: String, state: State<'_, AppState>) -> bool {
    state.queue.cancel(&job_id)
}

#[tauri::command]
fn apply_metadata_template(metadata: Metadata, profile: MetadataProfile) -> Metadata {
    apply_metadata_profile(&metadata, &profile)
}

#[tauri::command]
fn clean_slate_file(path: String) -> Result<usize, ApiError> {
    let removed = clean_slate_strip_tags(&PathBuf::from(path))?;
    Ok(removed)
}

#[tauri::command]
fn render_cover_preview(source_bytes: Vec<u8>, recipe: CoverRecipe) -> Result<Vec<u8>, ApiError> {
    let rendered = render_square_cover(&source_bytes, &recipe)?;
    Ok(rendered)
}

#[tauri::command]
fn assemble_volume_cmd(
    title: String,
    books: Vec<Book>,
    style: VolumeChapterStyle,
    binding: IntroOutroBinding,
) -> VolumeAssembly {
    assemble_volume(title, &books, style, &binding)
}

#[tauri::command]
fn get_waveform_peaks(path: String, buckets: usize) -> Result<WaveformPeaks, ApiError> {
    let wf = extract_waveform_peaks(&PathBuf::from(path), buckets)?;
    Ok(wf)
}

#[tauri::command]
async fn auto_split_file(
    path: String,
    config: SilenceSplitConfig,
    use_whisper: Option<bool>,
) -> Result<Vec<Chapter>, ApiError> {
    let chapters = tokio::task::spawn_blocking(move || -> Result<Vec<Chapter>, ApiError> {
        let whisper = WhisperCliTranscriber::default();
        let stt: Option<&dyn prodio_core::SpeechTranscriber> = if use_whisper.unwrap_or(false) {
            Some(&whisper)
        } else {
            None
        };
        let res = auto_split_chapters(&PathBuf::from(path), &config, stt)?;
        Ok(res)
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(chapters)
}

#[tauri::command]
fn save_provider_api_key(provider_id: String, api_key: String) -> Result<(), ApiError> {
    let key = format!("llm_provider:{provider_id}");
    OsKeyringStore.set_secret(&key, &api_key)?;
    Ok(())
}

#[tauri::command]
fn has_provider_api_key(provider_id: String) -> Result<bool, ApiError> {
    let key = format!("llm_provider:{provider_id}");
    let exists = OsKeyringStore.get_secret(&key)?.is_some();
    Ok(exists)
}

#[tauri::command]
fn delete_provider_api_key(provider_id: String) -> Result<(), ApiError> {
    let key = format!("llm_provider:{provider_id}");
    OsKeyringStore.delete_secret(&key)?;
    Ok(())
}

#[tauri::command]
async fn run_watch_rule_once(
    rule: WatchRule,
    state: State<'_, AppState>,
) -> Result<Vec<WatchRunRecord>, ApiError> {
    let processed = Arc::clone(&state.watch_processed);
    let runs = tokio::task::spawn_blocking(move || -> Result<Vec<WatchRunRecord>, ApiError> {
        let mut guard = processed.lock().map_err(|e| ApiError {
            code: "LOCK_ERROR".to_string(),
            message: e.to_string(),
        })?;
        let res = process_inbox_once(&rule, &mut guard)?;
        Ok(res)
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(runs)
}

#[tauri::command]
fn sync_watch_daemon(
    rules: Vec<WatchRule>,
    state: State<'_, AppState>,
) -> Result<WatchDaemonStatus, ApiError> {
    let mut guard = state.watch_daemon.lock().map_err(|e| ApiError {
        code: "LOCK_ERROR".to_string(),
        message: e.to_string(),
    })?;
    // Drop existing daemon before starting new one so old threads stop cleanly.
    guard.take();
    let daemon = WatchDaemon::start(rules)?;
    let status = daemon.status();
    *guard = Some(daemon);
    Ok(status)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveLlmInput {
    pub provider_id: String,
    pub preset_name: String,
    pub base_url: String,
    pub model_name: String,
    pub search_provider: SearchProviderKind,
}

impl ActiveLlmInput {
    fn to_config(&self) -> LlmProviderConfig {
        LlmProviderConfig {
            preset_name: self.preset_name.clone(),
            base_url: self.base_url.clone(),
            model_name: self.model_name.clone(),
            search_provider: self.search_provider,
            max_concurrent_requests: 2,
        }
    }

    fn load_api_key(&self) -> Option<String> {
        let key = format!("llm_provider:{}", self.provider_id);
        OsKeyringStore.get_secret(&key).unwrap_or(None)
    }

    fn load_search_key(&self) -> Option<String> {
        let key = format!("search_provider:{}", self.provider_id);
        OsKeyringStore.get_secret(&key).unwrap_or(None)
    }
}

#[tauri::command]
async fn find_cover_candidates(
    query: String,
    active_provider: Option<ActiveLlmInput>,
) -> Result<Vec<CoverCandidate>, ApiError> {
    let results = tokio::task::spawn_blocking(move || -> Result<Vec<CoverCandidate>, ApiError> {
        let transport = ReqwestHttpTransport::new()?;
        let base = fetch_cover_candidates(&transport, &query);
        if let Some(provider) = active_provider {
            let cfg = provider.to_config();
            let api_key = provider.load_api_key();
            Ok(score_covers_with_vision(
                base,
                &transport,
                &cfg,
                api_key.as_deref(),
            ))
        } else {
            Ok(base)
        }
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(results)
}

#[tauri::command]
async fn fetch_book_metadata(query: String) -> Result<Vec<MetadataCandidate>, ApiError> {
    let results =
        tokio::task::spawn_blocking(move || -> Result<Vec<MetadataCandidate>, ApiError> {
            let transport = ReqwestHttpTransport::new()?;
            Ok(fetch_metadata_candidates(&transport, &query))
        })
        .await
        .map_err(|e| ApiError {
            code: "JOIN_ERROR".to_string(),
            message: e.to_string(),
        })??;
    Ok(results)
}

#[tauri::command]
async fn research_book_cmd(
    book: Book,
    active_provider: Option<ActiveLlmInput>,
) -> Result<ResearchProposal, ApiError> {
    let proposal = tokio::task::spawn_blocking(move || -> Result<ResearchProposal, ApiError> {
        let transport = ReqwestHttpTransport::new()?;
        let clues = extract_book_clues(&book, None);
        if let Some(provider) = active_provider {
            let cfg = provider.to_config();
            let api_key = provider.load_api_key();
            let search_key = provider.load_search_key();
            Ok(research_book_with_provider(
                &clues,
                &transport,
                Some(&cfg),
                api_key.as_deref(),
                search_key.as_deref(),
            ))
        } else {
            Ok(research_book_with_provider(
                &clues, &transport, None, None, None,
            ))
        }
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(proposal)
}

#[tauri::command]
fn apply_research_diff_cmd(
    current: Metadata,
    proposal: ResearchProposal,
    selected_fields: Vec<String>,
) -> Metadata {
    apply_selected_diff(&current, &proposal, &selected_fields)
}

#[tauri::command]
async fn rewrite_blurb_cmd(
    raw_blurb: String,
    active_provider: Option<ActiveLlmInput>,
) -> Result<BlurbRewrite, ApiError> {
    let rewritten = tokio::task::spawn_blocking(move || -> Result<BlurbRewrite, ApiError> {
        let terms = ["Exclusive on Audible!", "Audible Original"];
        if let Some(provider) = active_provider {
            let transport = ReqwestHttpTransport::new()?;
            let cfg = provider.to_config();
            let api_key = provider.load_api_key();
            Ok(llm_rewrite_blurb(
                &transport,
                &cfg,
                api_key.as_deref(),
                &raw_blurb,
                &terms,
            ))
        } else {
            Ok(rewrite_blurb_house_style(&raw_blurb, &terms))
        }
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(rewritten)
}

#[tauri::command]
fn normalize_genres_cmd(raw_genres: Vec<String>, controlled_vocab: Vec<String>) -> Vec<String> {
    normalize_genres(&raw_genres, &controlled_vocab)
}

#[tauri::command]
fn generate_intro_script_cmd(
    platform_name: String,
    metadata: Metadata,
    volume_label: Option<String>,
) -> String {
    generate_intro_script(&platform_name, &metadata, volume_label.as_deref())
}

#[tauri::command]
async fn test_provider_connection(
    provider_id: String,
    preset_name: String,
    base_url: String,
    model_name: String,
) -> Result<ConnectionTestReport, ApiError> {
    let report = tokio::task::spawn_blocking(move || -> Result<ConnectionTestReport, ApiError> {
        let transport = ReqwestHttpTransport::new()?;
        let key = format!("llm_provider:{provider_id}");
        let secret = OsKeyringStore.get_secret(&key).unwrap_or(None);
        let cfg = LlmProviderConfig {
            preset_name,
            base_url,
            model_name,
            search_provider: SearchProviderKind::BuiltInBookApis,
            max_concurrent_requests: 1,
        };
        Ok(test_llm_connection(&cfg, secret.as_deref(), &transport))
    })
    .await
    .map_err(|e| ApiError {
        code: "JOIN_ERROR".to_string(),
        message: e.to_string(),
    })??;
    Ok(report)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let default_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            queue: Arc::new(BatchQueue::new(default_threads)),
            watch_processed: Arc::new(Mutex::new(HashSet::new())),
            watch_daemon: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            check_ffmpeg_status,
            create_project,
            save_project,
            load_project,
            scan_inputs,
            exclude_broken_inputs,
            plan_export_cmd,
            run_multi_export,
            get_queue_snapshot,
            enqueue_job,
            enqueue_export_job,
            reveal_in_finder,
            set_queue_paused,
            set_max_threads,
            cancel_job,
            apply_metadata_template,
            clean_slate_file,
            render_cover_preview,
            assemble_volume_cmd,
            get_waveform_peaks,
            auto_split_file,
            save_provider_api_key,
            has_provider_api_key,
            delete_provider_api_key,
            run_watch_rule_once,
            sync_watch_daemon,
            find_cover_candidates,
            fetch_book_metadata,
            research_book_cmd,
            apply_research_diff_cmd,
            rewrite_blurb_cmd,
            normalize_genres_cmd,
            generate_intro_script_cmd,
            test_provider_connection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Prodio desktop application");
}
