import { useState } from "react";
import { Image as ImageIcon, MagnifyingGlass, Star } from "@phosphor-icons/react";
import {
  ipc,
  type ActiveLlmInput,
  type Book,
  type CoverCandidate,
  type CoverRecipe,
} from "../lib/ipc";

export interface CoverStudioTabProps {
  book: Book;
  activeProvider?: ActiveLlmInput | null;
  onNotify: (msg: string) => void;
}

export function CoverStudioTab({
  book,
  activeProvider,
  onNotify,
}: CoverStudioTabProps) {
  const [query, setQuery] = useState(
    book.metadata.asin || book.metadata.title || book.title
  );
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [candidates, setCandidates] = useState<CoverCandidate[]>([]);
  const [selectedUrl, setSelectedUrl] = useState<string | null>(null);

  const [recipe, setRecipe] = useState<CoverRecipe>({
    targetSize: 2400,
    fitMode: "blurPad",
    badgeText: "",
    cornerWatermark: false,
  });

  async function handleFindCovers() {
    if (!query.trim()) return;
    setLoading(true);
    setError(null);
    try {
      const results = await ipc.findCoverCandidates(
        query.trim(),
        activeProvider
      );
      setCandidates(results);
      if (results.length > 0) {
        setSelectedUrl(results[0].url);
        onNotify(`Found ${results.length} cover candidate(s).`);
      } else {
        onNotify("No cover candidates found.");
      }
    } catch (err) {
      setError(
        err instanceof Error ? err.message : "Failed to search cover art."
      );
    } finally {
      setLoading(false);
    }
  }

  const activeCandidate =
    candidates.find((c) => c.url === selectedUrl) ?? candidates[0] ?? null;

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 18 }}
      data-testid="inspector-tab-cover"
    >
      {error && (
        <div className="banner banner-error">
          <span>{error}</span>
        </div>
      )}

      {/* Search Multi-Source Covers */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            type="text"
            className="input"
            aria-label="Search cover art"
            placeholder="Title or ASIN for iTunes, Audnexus, Open Library & Google Books"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleFindCovers();
            }}
          />
          <button
            type="button"
            className="btn btn-primary"
            disabled={loading}
            onClick={() => void handleFindCovers()}
          >
            <MagnifyingGlass size={15} />
            {loading ? "Searching..." : "Find Covers"}
          </button>
        </div>

        {loading && (
          <div className="skeleton" style={{ height: 140, width: "100%" }} />
        )}

        {!loading && activeCandidate && (
          <div
            style={{
              display: "flex",
              gap: 18,
              alignItems: "center",
              padding: 14,
              borderRadius: 10,
              background: "var(--bg-subtle)",
            }}
          >
            <div
              style={{
                width: 112,
                height: 112,
                borderRadius: 8,
                overflow: "hidden",
                background: "#09090b",
                flexShrink: 0,
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
              }}
            >
              <img
                src={activeCandidate.url}
                alt="Selected audiobook cover"
                style={{ width: "100%", height: "100%", objectFit: "cover" }}
              />
            </div>

            <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
              <div style={{ display: "flex", gap: 8, alignItems: "center", flexWrap: "wrap" }}>
                <span className="pill pill-active">
                  <Star size={12} weight="fill" />
                  Score {activeCandidate.score.toFixed(0)}/100
                </span>
                <span className="pill mono">
                  {activeCandidate.width}×{activeCandidate.height}
                </span>
                <span className="pill">{activeCandidate.source}</span>
              </div>
              <ul style={{ paddingLeft: 16, fontSize: 12 }} className="muted">
                {activeCandidate.reasons.map((r, i) => (
                  <li key={i}>{r}</li>
                ))}
              </ul>
            </div>
          </div>
        )}

        {!loading && candidates.length > 1 && (
          <div style={{ display: "flex", gap: 10, overflowX: "auto", paddingBottom: 4 }}>
            {candidates.map((c) => (
              <button
                key={c.url}
                type="button"
                className="btn btn-sm"
                style={{
                  borderColor:
                    c.url === selectedUrl ? "var(--accent-solid)" : undefined,
                }}
                onClick={() => setSelectedUrl(c.url)}
              >
                <ImageIcon size={14} />
                {c.source} ({c.score.toFixed(0)})
              </button>
            ))}
          </div>
        )}
      </div>

      {/* 1:1 Square Cover Studio Recipe */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
        <h3 style={{ fontSize: 14, fontWeight: 600 }}>
          1:1 Square Cover Studio Recipe
        </h3>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
          <div className="field">
            <label className="field-label" htmlFor="cover-fit-mode">
              Square Fit Mode
            </label>
            <select
              id="cover-fit-mode"
              className="select"
              value={recipe.fitMode}
              onChange={(e) =>
                setRecipe({
                  ...recipe,
                  fitMode: e.target.value as CoverRecipe["fitMode"],
                })
              }
            >
              <option value="blurPad">Generate Square Padding (Blurred Fill)</option>
              <option value="centerCrop">Center Crop to 1:1</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="cover-resolution">
              Output Resolution
            </label>
            <select
              id="cover-resolution"
              className="select"
              value={recipe.targetSize}
              onChange={(e) =>
                setRecipe({ ...recipe, targetSize: Number(e.target.value) })
              }
            >
              <option value={2400}>2400 × 2400 (Standard)</option>
              <option value={3000}>3000 × 3000 (Hi-Res)</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="cover-badge">
              Overlay Badge Text (optional)
            </label>
            <input
              id="cover-badge"
              className="input"
              placeholder="e.g. Complete Series, Volume 1"
              value={recipe.badgeText ?? ""}
              onChange={(e) =>
                setRecipe({ ...recipe, badgeText: e.target.value })
              }
            />
          </div>

          <div className="field" style={{ justifyContent: "flex-end" }}>
            <label
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 13,
                cursor: "pointer",
                paddingBottom: 8,
              }}
            >
              <input
                type="checkbox"
                checked={recipe.cornerWatermark}
                onChange={(e) =>
                  setRecipe({ ...recipe, cornerWatermark: e.target.checked })
                }
              />
              <span>Add monochrome corner watermark</span>
            </label>
          </div>
        </div>
      </div>
    </div>
  );
}
