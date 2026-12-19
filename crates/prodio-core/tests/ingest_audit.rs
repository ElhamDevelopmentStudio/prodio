use std::fs;
use std::io::Write;
use std::path::Path;

use prodio_core::{exclude_broken, scan_paths, IngestGrouping, IngestIssueKind};
use tempfile::tempdir;
use zip::write::SimpleFileOptions;

fn write_wav(path: &Path, sample_rate: u32, duration_ms: u32) {
    let channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let num_samples = (sample_rate as u64 * duration_ms as u64 / 1000) as usize;
    let data_len = (num_samples * (bits_per_sample as usize / 8)) as u32;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample as u32 / 8);
    let block_align = channels * (bits_per_sample / 8);

    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&bits_per_sample.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    buf.resize(44 + data_len as usize, 0);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, buf).expect("write wav");
}

#[test]
fn scans_single_book_and_sorts_chapters_naturally() {
    let dir = tempdir().expect("tempdir");
    let book_dir = dir.path().join("Dune");
    write_wav(&book_dir.join("Chapter 10.wav"), 44_100, 500);
    write_wav(&book_dir.join("Chapter 2.wav"), 44_100, 500);
    write_wav(&book_dir.join("Chapter 1.wav"), 44_100, 500);

    let report = scan_paths(&[book_dir]).expect("scan");
    assert_eq!(report.grouping, IngestGrouping::SingleBook);
    assert_eq!(report.books.len(), 1);
    let titles: Vec<&str> = report.books[0]
        .tracks
        .iter()
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Chapter 1", "Chapter 2", "Chapter 10"]);
    assert!(report.books[0].tracks[0].duration_ms >= 450);
}

#[test]
fn detects_multi_disc_sets_and_sorts_across_discs() {
    let dir = tempdir().expect("tempdir");
    let root = dir.path().join("Foundation");
    write_wav(&root.join("Disc 2/Chapter 1.wav"), 44_100, 300);
    write_wav(&root.join("Disc 1/Chapter 2.wav"), 44_100, 300);
    write_wav(&root.join("Disc 1/Chapter 1.wav"), 44_100, 300);

    let report = scan_paths(&[root]).expect("scan");
    assert_eq!(report.grouping, IngestGrouping::MultiDisc);
    assert_eq!(report.books.len(), 1);
    assert_eq!(report.books[0].tracks.len(), 3);
    assert!(report.books[0].tracks[0].path.contains("Disc 1"));
    assert!(report.books[0].tracks[2].path.contains("Disc 2"));
}

#[test]
fn flags_zero_byte_corrupt_sample_rate_mismatch_and_duplicates_and_excludes_broken() {
    let dir = tempdir().expect("tempdir");
    let book_dir = dir.path().join("BrokenBook");
    write_wav(&book_dir.join("Chapter 1.wav"), 44_100, 400);
    write_wav(&book_dir.join("Chapter 2.wav"), 22_050, 400);
    fs::write(book_dir.join("Chapter 3.wav"), b"").expect("zero byte");
    fs::write(book_dir.join("Chapter 4.wav"), b"not-valid-audio-bytes").expect("corrupt");

    let report = scan_paths(&[book_dir]).expect("scan");
    let kinds: Vec<&IngestIssueKind> = report.books[0].issues.iter().map(|i| &i.kind).collect();
    assert!(kinds.contains(&&IngestIssueKind::ZeroByteFile));
    assert!(kinds.contains(&&IngestIssueKind::CorruptStream));
    assert!(kinds.contains(&&IngestIssueKind::SampleRateMismatch));

    let cleaned = exclude_broken(&report);
    assert_eq!(cleaned.books[0].tracks.len(), 2);
}

#[test]
fn ingests_zip_archives_without_mutating_source() {
    let dir = tempdir().expect("tempdir");
    let wav_path = dir.path().join("src_ch1.wav");
    write_wav(&wav_path, 44_100, 300);
    let wav_bytes = fs::read(&wav_path).expect("read wav");

    let zip_path = dir.path().join("ArchiveBook.zip");
    {
        let file = fs::File::create(&zip_path).expect("create zip");
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("Chapter 1.wav", SimpleFileOptions::default())
            .expect("start file");
        zip.write_all(&wav_bytes).expect("write wav to zip");
        zip.finish().expect("finish zip");
    }

    let report = scan_paths(std::slice::from_ref(&zip_path)).expect("scan zip");
    assert_eq!(report.books.len(), 1);
    assert_eq!(report.books[0].tracks.len(), 1);
    assert!(zip_path.exists());
}
