use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use lofty::prelude::{Accessor, AudioFile, TaggedFileExt};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::Result;

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "m4a", "m4b", "flac", "ogg", "wav", "wma", "opus"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IngestGrouping {
    SingleBook,
    MultiDisc,
    Batch,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum IngestIssueKind {
    ZeroByteFile,
    CorruptStream,
    BitrateMismatch,
    SampleRateMismatch,
    DuplicateChapterTitle,
    UnsupportedArchive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IngestIssue {
    pub kind: IngestIssueKind,
    pub path: String,
    pub message: String,
    pub is_fatal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScannedTrack {
    pub path: String,
    pub title: String,
    pub size_bytes: u64,
    pub duration_ms: u64,
    pub sample_rate: Option<u32>,
    pub bitrate_kbps: Option<u32>,
    pub disc_number: Option<u32>,
    pub track_number: Option<u32>,
    pub codec: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScannedBook {
    pub id: String,
    pub title: String,
    pub grouping: IngestGrouping,
    pub tracks: Vec<ScannedTrack>,
    pub issues: Vec<IngestIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IngestReport {
    pub grouping: IngestGrouping,
    pub books: Vec<ScannedBook>,
    pub issues: Vec<IngestIssue>,
    pub extracted_dir: Option<String>,
}

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn parse_disc_folder(name: &str) -> Option<u32> {
    let lower = name.trim().to_ascii_lowercase();
    for prefix in ["disc ", "disc", "disk ", "disk", "cd ", "cd"] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = digits.parse::<u32>() {
                return Some(n);
            }
        }
    }
    None
}

fn extract_zip_to(zip_path: &Path, dest: &Path) -> Result<()> {
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| crate::ProdioError::InvalidProject(format!("zip error: {e}")))?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| crate::ProdioError::InvalidProject(format!("zip entry error: {e}")))?;
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let out_path = dest.join(enclosed);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            io::copy(&mut entry, &mut out_file)?;
        }
    }
    Ok(())
}

fn probe_track(path: &Path) -> (Option<ScannedTrack>, Option<IngestIssue>) {
    let path_str = path.to_string_lossy().to_string();
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            return (
                None,
                Some(IngestIssue {
                    kind: IngestIssueKind::CorruptStream,
                    path: path_str,
                    message: format!("Unable to read file metadata: {e}"),
                    is_fatal: true,
                }),
            );
        }
    };

    let size_bytes = meta.len();
    if size_bytes == 0 {
        return (
            None,
            Some(IngestIssue {
                kind: IngestIssueKind::ZeroByteFile,
                path: path_str,
                message: "Zero-byte audio file".to_string(),
                is_fatal: true,
            }),
        );
    }

    let file_stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    let disc_from_parent = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .and_then(parse_disc_folder);

    // Probe stream via symphonia
    let mut duration_ms = 0u64;
    let mut sample_rate = None;
    let mut codec = None;
    let mut probe_ok = false;

    if let Ok(file) = File::open(path) {
        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        if let Ok(probed) = symphonia::default::get_probe().format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        ) {
            if let Some(track) = probed.format.default_track() {
                probe_ok = true;
                let params = &track.codec_params;
                sample_rate = params.sample_rate;
                codec = Some(format!("{:?}", params.codec));
                if let (Some(n_frames), Some(tb)) = (params.n_frames, params.time_base) {
                    let time = tb.calc_time(n_frames);
                    duration_ms = time.seconds * 1000 + (time.frac * 1000.0) as u64;
                } else if let (Some(n_frames), Some(sr)) = (params.n_frames, params.sample_rate) {
                    if sr > 0 {
                        duration_ms = (n_frames * 1000) / sr as u64;
                    }
                }
            }
        }
    }

    if !probe_ok {
        return (
            None,
            Some(IngestIssue {
                kind: IngestIssueKind::CorruptStream,
                path: path_str,
                message: "Corrupt or unreadable audio stream".to_string(),
                is_fatal: true,
            }),
        );
    }

    // Best-effort tag extraction via lofty
    let mut title = file_stem;
    let mut track_number = None;
    let mut disc_number = disc_from_parent;
    let mut bitrate_kbps = (size_bytes * 8).checked_div(duration_ms).map(|v| v as u32);

    if let Ok(tagged) = lofty::read_from_path(path) {
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(t) = tag.title() {
                if !t.trim().is_empty() {
                    title = t.trim().to_string();
                }
            }
            if tag.track().is_some() {
                track_number = tag.track();
            }
            if tag.disk().is_some() {
                disc_number = tag.disk();
            }
        }
        let props = tagged.properties();
        if let Some(br) = props.audio_bitrate() {
            bitrate_kbps = Some(br);
        }
        if duration_ms == 0 {
            duration_ms = props.duration().as_millis() as u64;
        }
    }

    (
        Some(ScannedTrack {
            path: path_str,
            title,
            size_bytes,
            duration_ms,
            sample_rate,
            bitrate_kbps,
            disc_number,
            track_number,
            codec,
        }),
        None,
    )
}

fn sort_tracks(tracks: &mut [ScannedTrack]) {
    tracks.sort_by(|a, b| {
        let disc_cmp = a.disc_number.unwrap_or(0).cmp(&b.disc_number.unwrap_or(0));
        if disc_cmp != std::cmp::Ordering::Equal {
            return disc_cmp;
        }
        let a_name = Path::new(&a.path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&a.title);
        let b_name = Path::new(&b.path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&b.title);
        let nat = natord::compare_ignore_case(a_name, b_name);
        if nat != std::cmp::Ordering::Equal {
            return nat;
        }
        a.track_number
            .unwrap_or(u32::MAX)
            .cmp(&b.track_number.unwrap_or(u32::MAX))
    });
}

fn audit_book(tracks: &[ScannedTrack], issues: &mut Vec<IngestIssue>) {
    let sample_rates: HashSet<u32> = tracks.iter().filter_map(|t| t.sample_rate).collect();
    if sample_rates.len() > 1 {
        let mut sorted: Vec<u32> = sample_rates.into_iter().collect();
        sorted.sort_unstable();
        issues.push(IngestIssue {
            kind: IngestIssueKind::SampleRateMismatch,
            path: tracks.first().map(|t| t.path.clone()).unwrap_or_default(),
            message: format!("Inconsistent sample rates detected: {:?}", sorted),
            is_fatal: false,
        });
    }

    let bitrates: Vec<u32> = tracks
        .iter()
        .filter_map(|t| t.bitrate_kbps)
        .filter(|b| *b > 0)
        .collect();
    if let (Some(&min_b), Some(&max_b)) = (bitrates.iter().min(), bitrates.iter().max()) {
        if max_b > min_b.saturating_mul(2) {
            issues.push(IngestIssue {
                kind: IngestIssueKind::BitrateMismatch,
                path: tracks.first().map(|t| t.path.clone()).unwrap_or_default(),
                message: format!("Wildly inconsistent bitrates ({min_b} kbps to {max_b} kbps)"),
                is_fatal: false,
            });
        }
    }

    let mut seen_titles: HashMap<String, usize> = HashMap::new();
    for track in tracks {
        let key = track.title.trim().to_ascii_lowercase();
        let count = seen_titles.entry(key).or_insert(0);
        *count += 1;
        if *count == 2 {
            issues.push(IngestIssue {
                kind: IngestIssueKind::DuplicateChapterTitle,
                path: track.path.clone(),
                message: format!("Duplicate chapter title: '{}'", track.title),
                is_fatal: false,
            });
        }
    }
}

pub fn scan_paths(inputs: &[PathBuf]) -> Result<IngestReport> {
    let mut top_issues = Vec::new();
    let mut extracted_dir: Option<PathBuf> = None;
    let mut discovered_files: Vec<PathBuf> = Vec::new();

    for input in inputs {
        if input.is_file() {
            let ext = input
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase());
            match ext.as_deref() {
                Some("zip") => {
                    let staging = extracted_dir.get_or_insert_with(|| {
                        let p =
                            std::env::temp_dir().join(format!("prodio-extract-{}", Uuid::new_v4()));
                        let _ = fs::create_dir_all(&p);
                        p
                    });
                    let sub = staging.join(
                        input
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("archive"),
                    );
                    fs::create_dir_all(&sub)?;
                    extract_zip_to(input, &sub)?;
                    for entry in WalkDir::new(&sub).into_iter().flatten() {
                        if entry.file_type().is_file() && is_audio_file(entry.path()) {
                            discovered_files.push(entry.path().to_path_buf());
                        }
                    }
                }
                Some("rar") => {
                    top_issues.push(IngestIssue {
                        kind: IngestIssueKind::UnsupportedArchive,
                        path: input.to_string_lossy().to_string(),
                        message: "RAR archive requires unrar/libarchive extractor; please unpack or convert to .zip".to_string(),
                        is_fatal: false,
                    });
                }
                _ if is_audio_file(input) => discovered_files.push(input.clone()),
                _ => {}
            }
        } else if input.is_dir() {
            for entry in WalkDir::new(input).into_iter().flatten() {
                if entry.file_type().is_file() {
                    let p = entry.path();
                    if is_audio_file(p) {
                        discovered_files.push(p.to_path_buf());
                    } else if p
                        .extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
                    {
                        let staging = extracted_dir.get_or_insert_with(|| {
                            let d = std::env::temp_dir()
                                .join(format!("prodio-extract-{}", Uuid::new_v4()));
                            let _ = fs::create_dir_all(&d);
                            d
                        });
                        let sub = staging
                            .join(p.file_stem().and_then(|s| s.to_str()).unwrap_or("archive"));
                        fs::create_dir_all(&sub)?;
                        extract_zip_to(p, &sub)?;
                        for ze in WalkDir::new(&sub).into_iter().flatten() {
                            if ze.file_type().is_file() && is_audio_file(ze.path()) {
                                discovered_files.push(ze.path().to_path_buf());
                            }
                        }
                    }
                }
            }
        }
    }

    // Group discovered files into books (collapsing multi-disc folders under their parent)
    let mut grouped: BTreeMap<PathBuf, (bool, Vec<PathBuf>)> = BTreeMap::new();
    for file in discovered_files {
        let parent = file
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let is_disc = parent
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(parse_disc_folder)
            .is_some();

        let book_root = if is_disc {
            parent.parent().unwrap_or(&parent).to_path_buf()
        } else {
            parent
        };

        let entry = grouped.entry(book_root).or_insert((false, Vec::new()));
        if is_disc {
            entry.0 = true;
        }
        entry.1.push(file);
    }

    let mut books = Vec::new();
    for (book_root, (has_discs, files)) in grouped {
        let title = book_root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled Audiobook")
            .to_string();

        let probed: Vec<(Option<ScannedTrack>, Option<IngestIssue>)> =
            files.par_iter().map(|p| probe_track(p)).collect();

        let mut tracks = Vec::new();
        let mut issues = Vec::new();
        for (track, issue) in probed {
            if let Some(t) = track {
                tracks.push(t);
            }
            if let Some(i) = issue {
                issues.push(i);
            }
        }

        sort_tracks(&mut tracks);
        audit_book(&tracks, &mut issues);

        let book_grouping = if has_discs {
            IngestGrouping::MultiDisc
        } else {
            IngestGrouping::SingleBook
        };

        books.push(ScannedBook {
            id: Uuid::new_v4().to_string(),
            title,
            grouping: book_grouping,
            tracks,
            issues,
        });
    }

    let grouping = if books.len() > 1 {
        IngestGrouping::Batch
    } else if books
        .first()
        .is_some_and(|b| b.grouping == IngestGrouping::MultiDisc)
    {
        IngestGrouping::MultiDisc
    } else {
        IngestGrouping::SingleBook
    };

    Ok(IngestReport {
        grouping,
        books,
        issues: top_issues,
        extracted_dir: extracted_dir.map(|p| p.to_string_lossy().to_string()),
    })
}

pub fn exclude_broken(report: &IngestReport) -> IngestReport {
    let mut cleaned = report.clone();
    cleaned.issues.retain(|i| !i.is_fatal);
    for book in &mut cleaned.books {
        let fatal_paths: HashSet<String> = book
            .issues
            .iter()
            .filter(|i| i.is_fatal)
            .map(|i| i.path.clone())
            .collect();
        book.tracks.retain(|t| !fatal_paths.contains(&t.path));
        book.issues.retain(|i| !i.is_fatal);
    }
    cleaned
}
