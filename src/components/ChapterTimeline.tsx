import { useEffect, useState } from "react";
import { ArrowsMerge, MagicWand, Scissors } from "@phosphor-icons/react";
import { ipc, type Book, type Chapter, type WaveformPeaks } from "../lib/ipc";

function formatTime(ms: number): string {
  const totalSec = Math.floor(ms / 1000);
  const h = Math.floor(totalSec / 3600);
  const m = Math.floor((totalSec % 3600) / 60);
  const s = totalSec % 60;
  return h > 0
    ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
    : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export interface ChapterTimelineProps {
  book: Book;
  onUpdateBook: (updated: Book, action: string, detail: string) => void;
  onNotify: (msg: string) => void;
  extraToolbar?: React.ReactNode;
}

export function ChapterTimeline({
  book,
  onUpdateBook,
  onNotify,
  extraToolbar,
}: ChapterTimelineProps) {
  const [waveform, setWaveform] = useState<WaveformPeaks | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [zoom, setZoom] = useState<1 | 2 | 4>(1);
  const [cursorMs, setCursorMs] = useState<number>(0);
  const [minSilenceMs, setMinSilenceMs] = useState(1500);
  const [useWhisper, setUseWhisper] = useState(false);
  const [splitting, setSplitting] = useState(false);

  async function handleAutoSplit() {
    if (!firstSource) return;
    setSplitting(true);
    setError(null);
    try {
      const proposed = await ipc.autoSplitFile(
        firstSource,
        {
          silenceAmplitude: 0.02,
          minSilenceMs,
          minChapterMs: 5000,
        },
        useWhisper
      );
      onUpdateBook(
        { ...book, chapters: proposed },
        "Auto-Split Chapters",
        `Detected ${proposed.length} chapters (min silence ${minSilenceMs}ms${useWhisper ? ", Whisper naming" : ""})`
      );
      onNotify(`Auto-split detected ${proposed.length} chapters.`);
    } catch (err) {
      setError(
        err instanceof Error ? err.message : "Auto-split failed on source file."
      );
    } finally {
      setSplitting(false);
    }
  }

  const firstSource = book.sources[0]?.path;
  const totalDurationMs =
    book.chapters[book.chapters.length - 1]?.endMs ||
    waveform?.durationMs ||
    book.sources.reduce((s, f) => s + f.durationMs, 0) ||
    60_000;

  useEffect(() => {
    if (!firstSource) return;
    let active = true;
    setLoading(true);
    setError(null);
    void ipc
      .getWaveformPeaks(firstSource, 120)
      .then((wf) => {
        if (active) {
          setWaveform(wf);
          setCursorMs(Math.floor((wf.durationMs || totalDurationMs) / 2));
        }
      })
      .catch((err) => {
        if (active) {
          setError(
            err instanceof Error ? err.message : "Could not decode waveform."
          );
        }
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [firstSource]);

  function handleSplitAtCursor() {
    const splitAt = Math.max(100, Math.min(cursorMs, totalDurationMs - 100));
    const baseChapters: Chapter[] =
      book.chapters.length > 0
        ? book.chapters
        : [
            {
              id: `${book.id}-ch-1`,
              title: "Chapter 1",
              startMs: 0,
              endMs: totalDurationMs,
            },
          ];

    const next: Chapter[] = [];
    let didSplit = false;
    for (const ch of baseChapters) {
      if (!didSplit && splitAt > ch.startMs && splitAt < ch.endMs) {
        next.push({ ...ch, endMs: splitAt });
        next.push({
          id: crypto.randomUUID(),
          title: `Chapter ${baseChapters.length + 1}`,
          startMs: splitAt,
          endMs: ch.endMs,
        });
        didSplit = true;
      } else {
        next.push(ch);
      }
    }

    if (!didSplit) {
      onNotify("Move the cursor inside a chapter to split.");
      return;
    }

    onUpdateBook(
      { ...book, chapters: next },
      "Split Chapter on Timeline",
      `Inserted marker at ${formatTime(splitAt)}`
    );
    onNotify(`Split chapter at ${formatTime(splitAt)}.`);
  }

  function handleRename(index: number, title: string) {
    const next = book.chapters.map((c, i) => (i === index ? { ...c, title } : c));
    onUpdateBook(
      { ...book, chapters: next },
      "Renamed Chapter",
      `Renamed chapter ${index + 1} to "${title}"`
    );
  }

  function handleMergeWithNext(index: number) {
    if (index + 1 >= book.chapters.length) return;
    const next = [...book.chapters];
    const mergedTitle = next[index].title;
    next[index] = { ...next[index], endMs: next[index + 1].endMs };
    next.splice(index + 1, 1);
    onUpdateBook(
      { ...book, chapters: next },
      "Merged Chapters",
      `Merged chapter ${index + 1} ("${mergedTitle}") with next chapter`
    );
    onNotify(`Merged "${mergedTitle}" with next chapter.`);
  }

  const peaks = waveform?.peaks ?? [];

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 16 }}
      data-testid="inspector-tab-chapters"
    >
      {/* Waveform Card */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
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
            <strong style={{ fontSize: 14 }}>Waveform Timeline</strong>
            <span className="mono muted" style={{ marginLeft: 10, fontSize: 12 }}>
              Cursor: {formatTime(cursorMs)} / {formatTime(totalDurationMs)}
            </span>
          </div>

          <div style={{ display: "flex", gap: 6, alignItems: "center", flexWrap: "wrap" }}>
            {([1, 2, 4] as const).map((z) => (
              <button
                key={z}
                type="button"
                className={`btn btn-sm ${zoom === z ? "btn-primary" : ""}`}
                onClick={() => setZoom(z)}
              >
                {z}x
              </button>
            ))}
            <button
              type="button"
              className="btn btn-primary btn-sm"
              onClick={handleSplitAtCursor}
            >
              <Scissors size={14} />
              Split at Cursor
            </button>
          </div>
        </div>

        {/* Auto-Split Silence/VAD + Optional Local Whisper Toolbar */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
            flexWrap: "wrap",
            padding: "10px 12px",
            borderRadius: 8,
            background: "var(--bg-subtle)",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 12, flexWrap: "wrap" }}>
            <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
              <span className="muted">Min silence (ms):</span>
              <input
                type="number"
                className="input mono"
                style={{ width: 90, padding: "4px 8px" }}
                min={300}
                step={250}
                value={minSilenceMs}
                onChange={(e) => setMinSilenceMs(Number(e.target.value))}
              />
            </label>
            <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12, cursor: "pointer" }}>
              <input
                type="checkbox"
                checked={useWhisper}
                onChange={(e) => setUseWhisper(e.target.checked)}
              />
              <span>Local Whisper 5s chapter naming</span>
            </label>
          </div>
          <button
            type="button"
            className="btn btn-sm"
            disabled={splitting || !firstSource}
            onClick={() => void handleAutoSplit()}
          >
            <MagicWand size={14} />
            {splitting ? "Detecting..." : "Auto-Split Clumped File"}
          </button>
        </div>

        {extraToolbar}

        {error && (
          <div className="banner banner-error">
            <span>{error}</span>
          </div>
        )}

        {loading ? (
          <div
            className="skeleton"
            style={{ width: "100%", height: 96 }}
            aria-label="Loading waveform"
          />
        ) : (
          <div
            style={{
              overflowX: "auto",
              border: "1px solid var(--border-hairline)",
              borderRadius: 8,
              background: "#fafafa",
              padding: "10px 8px",
            }}
          >
            <div
              data-testid="waveform-canvas"
              style={{
                position: "relative",
                display: "flex",
                alignItems: "center",
                gap: 2,
                height: 84,
                width: `${zoom * 100}%`,
                cursor: "crosshair",
              }}
              onClick={(e) => {
                const rect = e.currentTarget.getBoundingClientRect();
                const ratio = Math.max(
                  0,
                  Math.min(1, (e.clientX - rect.left) / Math.max(rect.width, 1))
                );
                setCursorMs(Math.round(ratio * totalDurationMs));
              }}
            >
              {peaks.map((amp, i) => (
                <div
                  key={i}
                  style={{
                    flex: 1,
                    height: `${Math.max(8, Math.round(amp * 100))}%`,
                    background: "#09090b",
                    opacity: 0.78,
                    borderRadius: 2,
                  }}
                />
              ))}

              {/* Chapter boundary ticks */}
              {book.chapters.slice(1).map((ch) => (
                <div
                  key={ch.id}
                  title={`${ch.title} (${formatTime(ch.startMs)})`}
                  style={{
                    position: "absolute",
                    top: 0,
                    bottom: 0,
                    left: `${(ch.startMs / Math.max(totalDurationMs, 1)) * 100}%`,
                    width: 2,
                    background: "#71717a",
                  }}
                />
              ))}

              {/* Active cursor line */}
              <div
                style={{
                  position: "absolute",
                  top: 0,
                  bottom: 0,
                  left: `${(cursorMs / Math.max(totalDurationMs, 1)) * 100}%`,
                  width: 2,
                  background: "#09090b",
                }}
              />
            </div>
          </div>
        )}
      </div>

      {/* Editable Chapter Table */}
      <div className="list-surface" data-testid="chapter-list">
        {book.chapters.length === 0 ? (
          <div style={{ padding: 24, textAlign: "center" }}>
            <p className="muted">
              No chapters yet. Click on the waveform and press Split at Cursor, or
              run Auto-Split.
            </p>
          </div>
        ) : (
          book.chapters.map((ch, idx) => (
            <div key={ch.id} className="list-row">
              <div style={{ display: "flex", alignItems: "center", gap: 10, flex: 1 }}>
                <span className="mono muted" style={{ fontSize: 12, width: 24 }}>
                  {String(idx + 1).padStart(2, "0")}
                </span>
                <input
                  type="text"
                  className="input"
                  aria-label={`Chapter ${idx + 1} title`}
                  value={ch.title}
                  onChange={(e) => handleRename(idx, e.target.value)}
                  style={{ maxWidth: 340 }}
                />
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                <span className="mono muted" style={{ fontSize: 12 }}>
                  {formatTime(ch.startMs)} → {formatTime(ch.endMs)}
                </span>
                {idx + 1 < book.chapters.length && (
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => handleMergeWithNext(idx)}
                  >
                    <ArrowsMerge size={14} />
                    Merge
                  </button>
                )}
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
