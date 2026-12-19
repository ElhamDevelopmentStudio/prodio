import { useState } from "react";
import { Broom, MagnifyingGlass, Sparkle } from "@phosphor-icons/react";
import {
  ipc,
  type Book,
  type Metadata,
  type MetadataCandidate,
  type MetadataProfile,
} from "../lib/ipc";

export interface MetadataTabProps {
  book: Book;
  profiles: MetadataProfile[];
  onUpdateBook: (updated: Book, action: string, detail: string) => void;
  onRequestConfirm: (opts: {
    title: string;
    description: string;
    confirmLabel: string;
    tone?: "default" | "danger";
    rollbackHint?: string;
    onConfirm: () => void;
  }) => void;
  onNotify: (msg: string) => void;
  aiSlot?: React.ReactNode;
}

export function MetadataTab({
  book,
  profiles,
  onUpdateBook,
  onRequestConfirm,
  onNotify,
  aiSlot,
}: MetadataTabProps) {
  const [query, setQuery] = useState(
    book.metadata.asin || book.metadata.title || book.title
  );
  const [searching, setSearching] = useState(false);
  const [candidates, setCandidates] = useState<MetadataCandidate[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [selectedProfileId, setSelectedProfileId] = useState(
    profiles[0]?.id ?? ""
  );

  function updateField<K extends keyof Metadata>(key: K, value: Metadata[K]) {
    const nextMeta = { ...book.metadata, [key]: value };
    onUpdateBook(
      {
        ...book,
        title: (nextMeta.title || book.title).trim() || book.title,
        metadata: nextMeta,
      },
      "Edited Metadata",
      `Updated ${String(key)}`
    );
  }

  async function handleFetchApis() {
    if (!query.trim()) return;
    setSearching(true);
    setError(null);
    try {
      const results = await ipc.fetchBookMetadata(query.trim());
      setCandidates(results);
      if (results.length === 0) {
        onNotify("No matching books found across public APIs.");
      }
    } catch (err) {
      setError(
        err instanceof Error ? err.message : "Failed to fetch book metadata."
      );
    } finally {
      setSearching(false);
    }
  }

  async function handleApplyTemplate() {
    const profile = profiles.find((p) => p.id === selectedProfileId);
    if (!profile) return;
    const nextMeta = await ipc.applyMetadataTemplate(book.metadata, profile);
    onUpdateBook(
      { ...book, metadata: nextMeta, title: nextMeta.title || book.title },
      "Applied Metadata Template",
      `Applied "${profile.name}"`
    );
    onNotify(`Applied template "${profile.name}".`);
  }

  function handleCleanSlate() {
    if (book.sources.length === 0) return;
    onRequestConfirm({
      title: "Strip legacy metadata tags (Clean Slate)?",
      description: `This removes embedded junk comments, URLs, and legacy ID3/MP4 tags losslessly from ${book.sources.length} source file(s) using lofty without re-encoding audio.`,
      confirmLabel: "Strip Legacy Tags",
      tone: "danger",
      onConfirm: () => {
        void Promise.all(book.sources.map((s) => ipc.cleanSlateFile(s.path)))
          .then((counts) => {
            const total = counts.reduce((a, b) => a + b, 0);
            onNotify(`Clean Slate stripped ${total} tag container(s) losslessly.`);
          })
          .catch((err) => {
            setError(
              err instanceof Error ? err.message : "Clean Slate failed."
            );
          });
      },
    });
  }

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 18 }}
      data-testid="inspector-tab-metadata"
    >
      {error && (
        <div className="banner banner-error">
          <span>{error}</span>
        </div>
      )}

      {/* Public API Lookup + Template + Clean Slate Bar */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            type="text"
            className="input"
            aria-label="Search title, author, ISBN, or ASIN"
            placeholder="Title, author, ISBN, or ASIN (e.g. B002V1OF70)"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleFetchApis();
            }}
          />
          <button
            type="button"
            className="btn btn-primary"
            disabled={searching}
            onClick={() => void handleFetchApis()}
          >
            <MagnifyingGlass size={15} />
            {searching ? "Searching..." : "Fetch APIs"}
          </button>
        </div>

        <div
          style={{
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
            gap: 10,
            flexWrap: "wrap",
          }}
        >
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <select
              aria-label="Metadata profile"
              className="select"
              style={{ width: 200 }}
              value={selectedProfileId}
              onChange={(e) => setSelectedProfileId(e.target.value)}
            >
              {profiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn btn-sm"
              disabled={!selectedProfileId}
              onClick={() => void handleApplyTemplate()}
            >
              <Sparkle size={14} />
              Apply Template
            </button>
          </div>

          <button
            type="button"
            className="btn btn-sm"
            disabled={book.sources.length === 0}
            onClick={handleCleanSlate}
          >
            <Broom size={14} />
            Clean Slate
          </button>
        </div>

        {candidates.length > 0 && (
          <div className="list-surface">
            {candidates.map((c, idx) => (
              <div key={`${c.source}-${idx}`} className="list-row">
                <div>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <strong style={{ fontSize: 13 }}>
                      {c.metadata.title || "Untitled"}
                    </strong>
                    <span className="pill mono">{c.source}</span>
                  </div>
                  <p className="muted" style={{ fontSize: 12 }}>
                    {c.metadata.author || "Unknown Author"}
                    {c.metadata.year ? ` · ${c.metadata.year}` : ""}
                    {c.metadata.publisher ? ` · ${c.metadata.publisher}` : ""}
                  </p>
                </div>
                <button
                  type="button"
                  className="btn btn-sm"
                  onClick={() => {
                    onUpdateBook(
                      {
                        ...book,
                        title: c.metadata.title || book.title,
                        metadata: { ...book.metadata, ...c.metadata },
                      },
                      "Applied Public API Metadata",
                      `Applied metadata from ${c.source}`
                    );
                    onNotify(`Applied metadata from ${c.source}.`);
                  }}
                >
                  Apply
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Optional AI Research & Packaging Assistant Slot (Ticket 25) */}
      {aiSlot}

      {/* Structured Metadata Form */}
      <div className="card">
        <h3 style={{ fontSize: 14, fontWeight: 600, marginBottom: 14 }}>
          Metadata Fields
        </h3>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
          <div className="field">
            <label className="field-label" htmlFor="meta-title">
              Title
            </label>
            <input
              id="meta-title"
              className="input"
              value={book.metadata.title ?? ""}
              onChange={(e) => updateField("title", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-subtitle">
              Subtitle
            </label>
            <input
              id="meta-subtitle"
              className="input"
              value={book.metadata.subtitle ?? ""}
              onChange={(e) => updateField("subtitle", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-author">
              Author
            </label>
            <input
              id="meta-author"
              className="input"
              value={book.metadata.author ?? ""}
              onChange={(e) => updateField("author", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-narrator">
              Narrator
            </label>
            <input
              id="meta-narrator"
              className="input"
              value={book.metadata.narrator ?? ""}
              onChange={(e) => updateField("narrator", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-series">
              Series
            </label>
            <input
              id="meta-series"
              className="input"
              value={book.metadata.series ?? ""}
              onChange={(e) => updateField("series", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-series-idx">
              Series #
            </label>
            <input
              id="meta-series-idx"
              className="input mono"
              value={book.metadata.seriesIndex ?? ""}
              onChange={(e) => updateField("seriesIndex", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-publisher">
              Publisher
            </label>
            <input
              id="meta-publisher"
              className="input"
              value={book.metadata.publisher ?? ""}
              onChange={(e) => updateField("publisher", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-year">
              Release Year
            </label>
            <input
              id="meta-year"
              type="number"
              className="input mono"
              value={book.metadata.year ?? ""}
              onChange={(e) =>
                updateField(
                  "year",
                  e.target.value ? Number(e.target.value) : null
                )
              }
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-isbn">
              ISBN
            </label>
            <input
              id="meta-isbn"
              className="input mono"
              value={book.metadata.isbn ?? ""}
              onChange={(e) => updateField("isbn", e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="meta-asin">
              ASIN
            </label>
            <input
              id="meta-asin"
              className="input mono"
              value={book.metadata.asin ?? ""}
              onChange={(e) => updateField("asin", e.target.value)}
            />
          </div>
          <div className="field" style={{ gridColumn: "1 / -1" }}>
            <label className="field-label" htmlFor="meta-genres">
              Genres (comma-separated)
            </label>
            <input
              id="meta-genres"
              className="input"
              value={book.metadata.genres.join(", ")}
              onChange={(e) =>
                updateField(
                  "genres",
                  e.target.value
                    .split(",")
                    .map((g) => g.trim())
                    .filter(Boolean)
                )
              }
            />
          </div>
          <div className="field" style={{ gridColumn: "1 / -1" }}>
            <label className="field-label" htmlFor="meta-blurb">
              Blurb / Description
            </label>
            <textarea
              id="meta-blurb"
              className="input"
              rows={3}
              value={book.metadata.blurb ?? ""}
              onChange={(e) => updateField("blurb", e.target.value)}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
