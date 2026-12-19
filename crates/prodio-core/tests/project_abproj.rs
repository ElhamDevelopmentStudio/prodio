use prodio_core::{
    Book, Chapter, Metadata, ProdioError, Project, SourceFile, ABPROJ_SCHEMA_VERSION,
};
use tempfile::tempdir;

#[test]
fn project_round_trips_losslessly_as_abproj_json() {
    let dir = tempdir().expect("tempdir");
    let abproj_path = dir.path().join("dune.abproj");

    let mut project = Project::new("Dune Packaging");
    project.books.push(Book {
        id: "book-1".to_string(),
        title: "Dune".to_string(),
        sources: vec![SourceFile {
            path: "/readonly/source/01.mp3".to_string(),
            size_bytes: 12_345,
            duration_ms: 180_000,
            sha256: Some("abc123".to_string()),
        }],
        chapters: vec![Chapter {
            id: "ch-1".to_string(),
            title: "Chapter 1".to_string(),
            start_ms: 0,
            end_ms: 180_000,
        }],
        metadata: Metadata {
            title: Some("Dune".to_string()),
            author: Some("Frank Herbert".to_string()),
            genres: vec!["Science Fiction".to_string()],
            ..Default::default()
        },
    });

    project.save_to_path(&abproj_path).expect("save .abproj");
    let loaded = Project::load_from_path(&abproj_path).expect("load .abproj");

    assert_eq!(loaded.schema_version, ABPROJ_SCHEMA_VERSION);
    assert_eq!(loaded, project);
}

#[test]
fn loading_unsupported_schema_version_returns_typed_error() {
    let dir = tempdir().expect("tempdir");
    let abproj_path = dir.path().join("future.abproj");
    std::fs::write(
        &abproj_path,
        r#"{"schemaVersion":999,"id":"x","name":"Future","books":[],"volumes":[]}"#,
    )
    .expect("write fixture");

    let err = Project::load_from_path(&abproj_path).expect_err("must reject unknown schema");
    assert!(matches!(err, ProdioError::UnsupportedSchemaVersion(999)));
}
