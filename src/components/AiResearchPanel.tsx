import { useState } from "react";
import { Check, MagicWand, Microphone, Sparkle } from "@phosphor-icons/react";
import {
  ipc,
  type ActiveLlmInput,
  type Book,
  type ResearchProposal,
} from "../lib/ipc";

export interface AiResearchPanelProps {
  book: Book;
  activeProvider?: ActiveLlmInput | null;
  onUpdateBook: (updated: Book, action: string, detail: string) => void;
  onNotify: (msg: string) => void;
}

export function AiResearchPanel({
  book,
  activeProvider,
  onUpdateBook,
  onNotify,
}: AiResearchPanelProps) {
  const [loading, setLoading] = useState(false);
  const [proposal, setProposal] = useState<ResearchProposal | null>(null);
  const [selectedFields, setSelectedFields] = useState<string[]>([]);
  const [introScript, setIntroScript] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function handleResearch() {
    setLoading(true);
    setError(null);
    try {
      const res = await ipc.researchBook(book, activeProvider);
      setProposal(res);
      setSelectedFields(res.fields.filter((f) => f.selected).map((f) => f.field));
    } catch (err) {
      setError(err instanceof Error ? err.message : "AI book research failed.");
    } finally {
      setLoading(false);
    }
  }

  function toggleField(field: string) {
    setSelectedFields((prev) =>
      prev.includes(field) ? prev.filter((f) => f !== field) : [...prev, field]
    );
  }

  async function handleApplySelected() {
    if (!proposal || selectedFields.length === 0) return;
    const nextMeta = await ipc.applyResearchDiff(
      book.metadata,
      proposal,
      selectedFields
    );
    onUpdateBook(
      { ...book, title: nextMeta.title || book.title, metadata: nextMeta },
      "Applied AI Research Diff",
      `Applied ${selectedFields.length} field(s): ${selectedFields.join(", ")}`
    );
    setProposal(null);
    onNotify(`Applied ${selectedFields.length} AI-verified field(s).`);
  }

  async function handleRewriteBlurb() {
    const raw = book.metadata.blurb || book.title;
    const rewritten = await ipc.rewriteBlurb(raw, activeProvider);
    onUpdateBook(
      { ...book, metadata: { ...book.metadata, blurb: rewritten.blurb } },
      "Rewrote Blurb (House Style)",
      `Tagline: "${rewritten.tagline}"`
    );
    onNotify("Rewrote blurb into house style.");
  }

  async function handleGenerateIntroScript() {
    const script = await ipc.generateIntroScript(
      "Prodio Audio",
      book.metadata,
      book.metadata.seriesIndex ? `Book ${book.metadata.seriesIndex}` : null
    );
    setIntroScript(script);
  }

  return (
    <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          gap: 10,
          flexWrap: "wrap",
        }}
      >
        <div>
          <h3 style={{ fontSize: 14, fontWeight: 600 }}>
            AI Identification & Packaging Assistant
          </h3>
          <p className="muted" style={{ fontSize: 12 }}>
            Cross-verifies editions against actual audio runtime. Never overwrites silently.
          </p>
        </div>

        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
          <button
            type="button"
            className="btn btn-primary btn-sm"
            disabled={loading}
            onClick={() => void handleResearch()}
          >
            <Sparkle size={14} />
            {loading ? "Researching..." : "AI Research Book"}
          </button>
          <button
            type="button"
            className="btn btn-sm"
            onClick={() => void handleRewriteBlurb()}
          >
            <MagicWand size={14} />
            Rewrite Blurb
          </button>
          <button
            type="button"
            className="btn btn-sm"
            onClick={() => void handleGenerateIntroScript()}
          >
            <Microphone size={14} />
            Intro Script
          </button>
        </div>
      </div>

      {error && (
        <div className="banner banner-error">
          <span>{error}</span>
        </div>
      )}

      {loading && <div className="skeleton" style={{ height: 110, width: "100%" }} />}

      {/* Side-by-Side Diff Confirmation Table */}
      {!loading && proposal && (
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            gap: 12,
            paddingTop: 8,
            borderTop: "1px solid var(--border-hairline)",
          }}
          data-testid="ai-diff-panel"
        >
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 8 }}>
            <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
              <span
                className={`pill ${
                  proposal.triage === "readyToReview"
                    ? "pill-active"
                    : proposal.triage === "conflictFound"
                    ? "pill-error"
                    : ""
                }`}
              >
                {proposal.triage}
              </span>
              <span className="pill mono">
                Confidence {Math.round(proposal.confidence * 100)}%
              </span>
              {proposal.runtimeDeltaPct !== null &&
                proposal.runtimeDeltaPct !== undefined && (
                  <span className="pill mono">
                    Runtime delta {proposal.runtimeDeltaPct.toFixed(1)}%
                  </span>
                )}
            </div>

            <button
              type="button"
              className="btn btn-primary btn-sm"
              disabled={selectedFields.length === 0}
              onClick={() => void handleApplySelected()}
            >
              <Check size={14} />
              Apply Selected ({selectedFields.length})
            </button>
          </div>

          <div className="list-surface">
            {proposal.fields.map((row) => (
              <label
                key={row.field}
                className="list-row"
                style={{ cursor: "pointer", padding: "10px 14px" }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <input
                    type="checkbox"
                    checked={selectedFields.includes(row.field)}
                    onChange={() => toggleField(row.field)}
                  />
                  <strong className="mono" style={{ fontSize: 12, width: 96 }}>
                    {row.field}
                  </strong>
                  <span className="muted" style={{ fontSize: 12 }}>
                    {row.currentValue || "—"}
                  </span>
                  <span className="muted">→</span>
                  <strong style={{ fontSize: 13 }}>
                    {row.proposedValue || "—"}
                  </strong>
                </div>
              </label>
            ))}
          </div>

          {proposal.sourceLinks.length > 0 && (
            <div style={{ display: "flex", gap: 10, flexWrap: "wrap", fontSize: 12 }}>
              <span className="muted">Sources:</span>
              {proposal.sourceLinks.map((url) => (
                <a
                  key={url}
                  href={url}
                  target="_blank"
                  rel="noreferrer"
                  className="mono"
                  style={{ color: "var(--text-primary)" }}
                >
                  {new URL(url).hostname}
                </a>
              ))}
            </div>
          )}
        </div>
      )}

      {introScript && (
        <div
          style={{
            padding: 12,
            borderRadius: 8,
            background: "var(--bg-subtle)",
            fontSize: 13,
          }}
          data-testid="intro-script-preview"
        >
          <div className="field-label" style={{ marginBottom: 4 }}>
            Generated Intro Script (Ready for TTS / Recording)
          </div>
          <p>{introScript}</p>
        </div>
      )}
    </div>
  );
}
