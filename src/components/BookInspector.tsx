import { useState } from "react";
import {
  ArrowLeft,
  Export,
  Image,
  ListNumbers,
  Sparkle,
  Waveform,
} from "@phosphor-icons/react";
import type { Book } from "../lib/ipc";

export type InspectorTab =
  | "tracks"
  | "chapters"
  | "metadata"
  | "cover"
  | "export";

const INSPECTOR_TABS: Array<{
  id: InspectorTab;
  label: string;
  icon: typeof ListNumbers;
}> = [
  { id: "tracks", label: "Tracks & Volumes", icon: ListNumbers },
  { id: "chapters", label: "Chapters & Timeline", icon: Waveform },
  { id: "metadata", label: "Metadata & AI", icon: Sparkle },
  { id: "cover", label: "Cover Studio", icon: Image },
  { id: "export", label: "Audio & Export", icon: Export },
];

export interface BookInspectorProps {
  book: Book;
  onBack: () => void;
  onUpdateBook: (updated: Book, action: string, detail: string) => void;
  onEnqueueExport: (bookTitle: string) => void;
}

export function BookInspector({
  book,
  onBack,
  onEnqueueExport,
}: BookInspectorProps) {
  const [tab, setTab] = useState<InspectorTab>("tracks");

  const totalMins = Math.round(
    book.sources.reduce((sum, s) => sum + s.durationMs, 0) / 60_000
  );

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 20 }}
      data-testid="book-inspector"
    >
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
          flexWrap: "wrap",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
          <button
            type="button"
            className="btn btn-sm"
            onClick={onBack}
            aria-label="Back to Studio"
          >
            <ArrowLeft size={14} />
            Studio
          </button>
          <div>
            <h2 style={{ fontSize: 16, fontWeight: 600 }}>{book.title}</h2>
            <p className="mono muted" style={{ fontSize: 12 }}>
              {book.sources.length} source{book.sources.length === 1 ? "" : "s"} ·{" "}
              {book.chapters.length} chapter{book.chapters.length === 1 ? "" : "s"} ·{" "}
              {totalMins} min
            </p>
          </div>
        </div>

        <button
          type="button"
          className="btn btn-primary btn-sm"
          onClick={() => onEnqueueExport(book.title)}
        >
          Queue M4B Export
        </button>
      </div>

      {/* Horizontal Segmented Tabs (Zero Nested Sidebars) */}
      <div
        className="segmented-tabs"
        role="tablist"
        aria-label="Book inspector tabs"
        style={{ flexWrap: "wrap" }}
      >
        {INSPECTOR_TABS.map((t) => {
          const Icon = t.icon;
          return (
            <button
              key={t.id}
              type="button"
              role="tab"
              className="segmented-tab"
              aria-selected={tab === t.id}
              onClick={() => setTab(t.id)}
            >
              <Icon size={15} />
              {t.label}
            </button>
          );
        })}
      </div>

      {tab === "tracks" && (
        <div className="list-surface" data-testid="inspector-tab-tracks">
          {book.sources.length === 0 ? (
            <div style={{ padding: 24, textAlign: "center" }}>
              <p className="muted">No source audio files attached to this book yet.</p>
            </div>
          ) : (
            book.sources.map((src, idx) => (
              <div key={src.path} className="list-row">
                <div>
                  <strong style={{ fontSize: 13 }}>
                    {String(idx + 1).padStart(2, "0")}.{" "}
                    {src.path.split("/").pop() || src.path}
                  </strong>
                  <p className="mono muted" style={{ fontSize: 11 }}>
                    {src.path}
                  </p>
                </div>
                <span className="mono muted" style={{ fontSize: 12 }}>
                  {(src.durationMs / 1000).toFixed(1)}s
                </span>
              </div>
            ))
          )}
        </div>
      )}

      {tab === "chapters" && (
        <div className="list-surface" data-testid="inspector-tab-chapters">
          {book.chapters.length === 0 ? (
            <div style={{ padding: 24, textAlign: "center" }}>
              <p className="muted">No chapters defined yet.</p>
            </div>
          ) : (
            book.chapters.map((ch, idx) => (
              <div key={ch.id} className="list-row">
                <strong style={{ fontSize: 13 }}>
                  {String(idx + 1).padStart(2, "0")}. {ch.title}
                </strong>
                <span className="mono muted" style={{ fontSize: 12 }}>
                  {(ch.startMs / 1000).toFixed(1)}s → {(ch.endMs / 1000).toFixed(1)}s
                </span>
              </div>
            ))
          )}
        </div>
      )}

      {tab === "metadata" && (
        <div className="card" data-testid="inspector-tab-metadata">
          <strong style={{ fontSize: 14 }}>Metadata & AI Research</strong>
          <p className="muted" style={{ marginTop: 6 }}>
            Title: {book.metadata.title || book.title} · Author:{" "}
            {book.metadata.author || "Unassigned"}
          </p>
        </div>
      )}

      {tab === "cover" && (
        <div className="card" data-testid="inspector-tab-cover">
          <strong style={{ fontSize: 14 }}>Cover Studio</strong>
          <p className="muted" style={{ marginTop: 6 }}>
            Square 1:1 cover studio & multi-source cover finder ready for wiring.
          </p>
        </div>
      )}

      {tab === "export" && (
        <div className="card" data-testid="inspector-tab-export">
          <strong style={{ fontSize: 14 }}>Audio & Export</strong>
          <p className="muted" style={{ marginTop: 6 }}>
            Configure ACX loudness, voice presets, formats, and sidecars.
          </p>
        </div>
      )}
    </div>
  );
}
