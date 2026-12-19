import { useState } from "react";
import {
  ArrowDown,
  ArrowLeft,
  ArrowUp,
  Export,
  Image,
  ListNumbers,
  Sparkle,
  Waveform,
} from "@phosphor-icons/react";
import {
  ipc,
  type Book,
  type MarketingAsset,
  type VolumeChapterStyle,
} from "../lib/ipc";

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
  marketingAssets: MarketingAsset[];
  onBack: () => void;
  onUpdateBook: (updated: Book, action: string, detail: string) => void;
  onEnqueueExport: (bookTitle: string) => void;
  onNotify: (msg: string) => void;
}

export function BookInspector({
  book,
  marketingAssets,
  onBack,
  onUpdateBook,
  onEnqueueExport,
  onNotify,
}: BookInspectorProps) {
  const [tab, setTab] = useState<InspectorTab>("tracks");
  const [selectedIntroId, setSelectedIntroId] = useState("");
  const [selectedOutroId, setSelectedOutroId] = useState("");
  const [silenceGapMs, setSilenceGapMs] = useState(1500);
  const [crossfadeMs, setCrossfadeMs] = useState(0);
  const [chapterStyle, setChapterStyle] =
    useState<VolumeChapterStyle>("shiftedLinear");

  function moveTrack(index: number, delta: -1 | 1) {
    const target = index + delta;
    if (target < 0 || target >= book.sources.length) return;
    const nextSources = [...book.sources];
    const [moved] = nextSources.splice(index, 1);
    nextSources.splice(target, 0, moved);

    let cursor = 0;
    const nextChapters = nextSources.map((src, i) => {
      const dur = Math.max(src.durationMs, 100);
      const ch = {
        id: book.chapters[i]?.id ?? `${book.id}-ch-${i + 1}`,
        title: src.path.split("/").pop()?.replace(/\.[^.]+$/, "") || `Chapter ${i + 1}`,
        startMs: cursor,
        endMs: cursor + dur,
      };
      cursor += dur;
      return ch;
    });

    onUpdateBook(
      { ...book, sources: nextSources, chapters: nextChapters },
      "Reordered Tracks",
      `Moved track ${index + 1} to position ${target + 1}`
    );
  }

  async function handleApplyPackaging() {
    const intro = marketingAssets.find((a) => a.id === selectedIntroId) ?? null;
    const outro = marketingAssets.find((a) => a.id === selectedOutroId) ?? null;
    const assembled = await ipc.assembleVolume({
      title: book.title,
      books: [book],
      style: chapterStyle,
      binding: {
        intro,
        outro,
        silenceGapMs,
        crossfadeMs,
      },
    });
    onUpdateBook(
      { ...book, chapters: assembled.chapters },
      "Applied Volume & Intro/Outro Packaging",
      `Assembled ${assembled.chapters.length} chapters (${chapterStyle})`
    );
    onNotify(`Updated chapter packaging (${assembled.chapters.length} chapters).`);
  }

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
        <div
          style={{ display: "flex", flexDirection: "column", gap: 16 }}
          data-testid="inspector-tab-tracks"
        >
          <div className="list-surface">
            {book.sources.length === 0 ? (
              <div style={{ padding: 24, textAlign: "center" }}>
                <p className="muted">
                  No source audio files attached to this book yet.
                </p>
              </div>
            ) : (
              book.sources.map((src, idx) => (
                <div key={`${src.path}-${idx}`} className="list-row">
                  <div style={{ minWidth: 0 }}>
                    <strong style={{ fontSize: 13 }}>
                      {String(idx + 1).padStart(2, "0")}.{" "}
                      {src.path.split("/").pop() || src.path}
                    </strong>
                    <p
                      className="mono muted"
                      style={{
                        fontSize: 11,
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      }}
                    >
                      {src.path}
                    </p>
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                    <span className="mono muted" style={{ fontSize: 12 }}>
                      {(src.durationMs / 1000).toFixed(1)}s
                    </span>
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      aria-label={`Move track ${idx + 1} up`}
                      disabled={idx === 0}
                      onClick={() => moveTrack(idx, -1)}
                    >
                      <ArrowUp size={14} />
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      aria-label={`Move track ${idx + 1} down`}
                      disabled={idx === book.sources.length - 1}
                      onClick={() => moveTrack(idx, 1)}
                    >
                      <ArrowDown size={14} />
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>

          <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
              <div>
                <h3 style={{ fontSize: 14, fontWeight: 600 }}>
                  Intro / Outro & Volume Packaging
                </h3>
                <p className="muted" style={{ fontSize: 12 }}>
                  Attach global intros/outros with silence gap or crossfade and choose chapter numbering style.
                </p>
              </div>
              <button
                type="button"
                className="btn btn-primary btn-sm"
                onClick={() => void handleApplyPackaging()}
              >
                Apply Packaging
              </button>
            </div>

            <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
              <div className="field">
                <label className="field-label" htmlFor="book-intro-select">
                  Prepend Intro
                </label>
                <select
                  id="book-intro-select"
                  className="select"
                  value={selectedIntroId}
                  onChange={(e) => setSelectedIntroId(e.target.value)}
                >
                  <option value="">None</option>
                  {marketingAssets
                    .filter((a) => a.kind === "intro" || a.kind === "stinger")
                    .map((a) => (
                      <option key={a.id} value={a.id}>
                        {a.name}
                      </option>
                    ))}
                </select>
              </div>

              <div className="field">
                <label className="field-label" htmlFor="book-outro-select">
                  Append Outro
                </label>
                <select
                  id="book-outro-select"
                  className="select"
                  value={selectedOutroId}
                  onChange={(e) => setSelectedOutroId(e.target.value)}
                >
                  <option value="">None</option>
                  {marketingAssets
                    .filter((a) => a.kind === "outro" || a.kind === "sponsorRead")
                    .map((a) => (
                      <option key={a.id} value={a.id}>
                        {a.name}
                      </option>
                    ))}
                </select>
              </div>

              <div className="field">
                <label className="field-label" htmlFor="silence-gap-ms">
                  Silence Buffer (ms)
                </label>
                <input
                  id="silence-gap-ms"
                  type="number"
                  className="input mono"
                  min={0}
                  step={250}
                  value={silenceGapMs}
                  onChange={(e) => setSilenceGapMs(Number(e.target.value))}
                />
              </div>

              <div className="field">
                <label className="field-label" htmlFor="crossfade-ms">
                  Crossfade (ms)
                </label>
                <input
                  id="crossfade-ms"
                  type="number"
                  className="input mono"
                  min={0}
                  step={100}
                  value={crossfadeMs}
                  onChange={(e) => setCrossfadeMs(Number(e.target.value))}
                />
              </div>

              <div className="field" style={{ gridColumn: "1 / -1" }}>
                <label className="field-label" htmlFor="chapter-style-select">
                  Volume Chapter Style
                </label>
                <select
                  id="chapter-style-select"
                  className="select"
                  value={chapterStyle}
                  onChange={(e) =>
                    setChapterStyle(e.target.value as VolumeChapterStyle)
                  }
                >
                  <option value="shiftedLinear">
                    Shifted Linear (Chapter 1, Chapter 2, ...)
                  </option>
                  <option value="hierarchicalPart">
                    Hierarchical Parts (Part 1: Book Title -&gt; Chapter 1)
                  </option>
                </select>
              </div>
            </div>
          </div>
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
