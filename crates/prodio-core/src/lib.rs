pub mod ai_assistant;
pub mod ai_research;
pub mod ai_settings;
pub mod audio_dsp;
pub mod cover;
pub mod error;
pub mod export;
pub mod ingest;
pub mod metadata;
pub mod packaging;
pub mod project;
pub mod queue;
pub mod splitter;
pub mod timeline;
pub mod watch;

pub use ai_assistant::{
    batch_research_books, generate_intro_script, llm_rewrite_blurb, normalize_genres,
    rewrite_blurb_house_style, smart_name_chapters, BatchResearchItem, BlurbRewrite,
};
pub use ai_research::{
    apply_selected_diff, extract_book_clues, research_book, research_book_with_provider,
    search_web_snippets, BookClues, MetadataDiffField, ResearchProposal, ResearchTriageStatus,
    WebSearchSnippet,
};
pub use ai_settings::{
    estimate_batch_tokens, test_llm_connection, ConnectionTestReport, InMemorySecretStore,
    LlmProviderConfig, LlmProviderRegistry, NamedLlmProvider, OsKeyringStore, SearchProviderKind,
    SecretStore,
};
pub use audio_dsp::{build_audio_filtergraph, AcxChannelTarget};
pub use cover::{
    fetch_cover_candidates, rank_cover_candidates, render_square_cover, score_cover_candidate,
    score_covers_with_vision, vision_check_cover_sticker, CoverCandidate, CoverFitMode,
    CoverRecipe,
};
pub use error::{ProdioError, Result};
pub use export::{
    build_ffmetadata, export_m4b, export_multi, export_multi_with_progress, parse_ffmpeg_progress,
    plan_export, resolve_ffmpeg_bin, resolve_ffmpeg_details, resolve_ffmpeg_in_dir,
    AudioProcessingOptions, ExportFormat, ExportMode, ExportPlan, ExportProgress, ExportRequest,
    ExportResult, FfmpegResolution, MultiExportProfile, MultiExportReport, MultiExportRequest,
    SidecarOptions,
};
pub use ingest::{
    exclude_broken, scan_paths, IngestGrouping, IngestIssue, IngestIssueKind, IngestReport,
    ScannedBook, ScannedTrack,
};
pub use metadata::{
    apply_metadata_profile, clean_slate_strip_tags, expand_tokens, fetch_metadata_candidates,
    HttpTransport, MetadataCandidate, MetadataProfile, MetadataSource, ReqwestHttpTransport,
};
pub use packaging::{
    assemble_volume, IntroOutroBinding, MarketingAsset, MarketingAssetKind, VolumeAssembly,
    VolumeChapterStyle,
};
pub use project::{Book, Chapter, Metadata, Project, SourceFile, Volume, ABPROJ_SCHEMA_VERSION};
pub use queue::{BatchQueue, JobState, JobStatus};
pub use splitter::{
    auto_split_chapters, detect_silence_splits, extract_spoken_chapter_title, SilenceSplitConfig,
    SpeechTranscriber, WhisperCliTranscriber,
};
pub use timeline::{
    extract_waveform_peaks, merge_chapters, move_chapter_boundary, rename_chapter,
    split_chapter_at, WaveformPeaks,
};
pub use watch::{process_inbox_once, WatchDaemon, WatchDaemonStatus, WatchRule, WatchRunRecord};
