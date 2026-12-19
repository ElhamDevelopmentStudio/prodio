import { useState } from "react";
import { Export, FolderOpen, Lightning } from "@phosphor-icons/react";
import {
  ipc,
  type AudioProcessingOptions,
  type Book,
  type ExportFormat,
  type SidecarOptions,
} from "../lib/ipc";

export interface AudioExportTabProps {
  book: Book;
  onNotify: (msg: string) => void;
  onJobEnqueued: () => void;
}

const FORMAT_OPTIONS: Array<{ id: ExportFormat; label: string }> = [
  { id: "m4b", label: "M4B (Chapterized AAC)" },
  { id: "mp3Single", label: "MP3 (Single File + CHAP)" },
  { id: "mp3Split", label: "MP3 (Split Chapters)" },
  { id: "flac", label: "FLAC (Archival Lossless)" },
  { id: "opus", label: "OPUS (Low-Bandwidth Web)" },
  { id: "ogg", label: "OGG (Streaming)" },
];

export function AudioExportTab({
  book,
  onNotify,
  onJobEnqueued,
}: AudioExportTabProps) {
  const [audio, setAudio] = useState<AudioProcessingOptions>({
    normalizeLufs: null,
    trimSilence: false,
    voicePreset: null,
    speedFactor: 1.0,
  });
  const [formats, setFormats] = useState<ExportFormat[]>(["m4b"]);
  const [zipSplitMp3, setZipSplitMp3] = useState(true);
  const [bitrateKbps, setBitrateKbps] = useState(96);
  const [sidecars, setSidecars] = useState<SidecarOptions>({
    chaptersTxt: true,
    cueSheet: false,
    metadataJson: true,
    coverJpg: true,
  });
  const [outputDir, setOutputDir] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const hasDsp =
    audio.normalizeLufs !== null && audio.normalizeLufs !== undefined
      ? true
      : audio.trimSilence ||
        Boolean(audio.voicePreset) ||
        Math.abs((audio.speedFactor ?? 1.0) - 1.0) > 0.001;

  const isLosslessFastPath =
    !hasDsp &&
    book.sources.length === 1 &&
    formats.length === 1 &&
    formats[0] === "m4b" &&
    (book.sources[0].path.toLowerCase().endsWith(".m4b") ||
      book.sources[0].path.toLowerCase().endsWith(".m4a"));

  function toggleFormat(fmt: ExportFormat) {
    setFormats((prev) =>
      prev.includes(fmt) ? prev.filter((f) => f !== fmt) : [...prev, fmt]
    );
  }

  async function handleChooseOutputDir() {
    const picked = await ipc.pickFolder();
    if (picked && picked.length > 0) {
      setOutputDir(picked[0]);
    }
  }

  async function handleStartExport() {
    if (formats.length === 0) {
      onNotify("Select at least one export format.");
      return;
    }
    const targetDir = outputDir.trim() || "./prodio-exports";
    setSubmitting(true);
    try {
      const label = `${book.title} -> ${formats.map((f) => f.toUpperCase()).join(" + ")}`;
      await ipc.enqueueExportJob(label, {
        baseName: book.metadata.title || book.title,
        sources: book.sources.map((s) => s.path),
        chapters: book.chapters,
        metadata: book.metadata,
        audio,
        coverBytes: null,
        outputDir: targetDir,
        profile: {
          name: "Custom Export",
          formats,
          zipSplitMp3,
          bitrateKbps,
          sidecars,
        },
      });
      onJobEnqueued();
      onNotify(`Queued export "${label}". Check Queue for live progress.`);
    } catch (err) {
      onNotify(err instanceof Error ? err.message : "Failed to start export.");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 18 }}
      data-testid="inspector-tab-export"
    >
      {/* Lossless Fast-Path Status Banner */}
      <div className="banner" data-testid="export-mode-banner">
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <Lightning size={16} weight="fill" />
          <span>
            <strong>
              {isLosslessFastPath
                ? "Lossless Pass-Through Ready (-c copy)"
                : "Transcode / DSP Pipeline"}
            </strong>{" "}
            —{" "}
            {isLosslessFastPath
              ? "Audio streams are untouched; packaging will finish near-instantly."
              : "FFmpeg will apply selected DSP filters and encode target formats."}
          </span>
        </div>
      </div>

      {/* Audio Processing & Enhancement */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
        <h3 style={{ fontSize: 14, fontWeight: 600 }}>
          Audio Processing & Enhancement
        </h3>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 12 }}>
          <div className="field">
            <label className="field-label" htmlFor="exp-lufs">
              ACX Loudness Normalization
            </label>
            <select
              id="exp-lufs"
              className="select"
              value={audio.normalizeLufs ?? ""}
              onChange={(e) =>
                setAudio({
                  ...audio,
                  normalizeLufs: e.target.value ? Number(e.target.value) : null,
                })
              }
            >
              <option value="">Off (Preserve Original Loudness)</option>
              <option value="-16">-16 LUFS (Stereo ACX Standard)</option>
              <option value="-19">-19 LUFS (Mono ACX Standard)</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="exp-voice-preset">
              Voice Cleanup Preset
            </label>
            <select
              id="exp-voice-preset"
              className="select"
              value={audio.voicePreset ?? ""}
              onChange={(e) =>
                setAudio({
                  ...audio,
                  voicePreset: e.target.value || null,
                })
              }
            >
              <option value="">None</option>
              <option value="Voice Clarity">Voice Clarity (Highpass + Presence)</option>
              <option value="Reduce Background Hiss">Reduce Background Hiss (FFT Denoise)</option>
              <option value="De-Ess">De-Ess</option>
            </select>
          </div>

          <div className="field">
            <label className="field-label" htmlFor="exp-speed">
              Pitch-Preserved Speed
            </label>
            <select
              id="exp-speed"
              className="select"
              value={String(audio.speedFactor ?? 1.0)}
              onChange={(e) =>
                setAudio({ ...audio, speedFactor: Number(e.target.value) })
              }
            >
              <option value="1">1.0x (Original)</option>
              <option value="1.15">1.15x</option>
              <option value="1.25">1.25x</option>
              <option value="1.5">1.5x</option>
            </select>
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
                checked={audio.trimSilence}
                onChange={(e) =>
                  setAudio({ ...audio, trimSilence: e.target.checked })
                }
              />
              <span>Tighten long pauses (&gt;2.5s → 1.0s)</span>
            </label>
          </div>
        </div>
      </div>

      {/* Multi-Format Export & Sidecars */}
      <div className="card" style={{ display: "flex", flexDirection: "column", gap: 14 }}>
        <h3 style={{ fontSize: 14, fontWeight: 600 }}>
          Target Formats & Sidecars
        </h3>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
          {FORMAT_OPTIONS.map((f) => (
            <label
              key={f.id}
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                fontSize: 13,
                cursor: "pointer",
              }}
            >
              <input
                type="checkbox"
                checked={formats.includes(f.id)}
                onChange={() => toggleFormat(f.id)}
              />
              <span>{f.label}</span>
            </label>
          ))}
        </div>

        <div
          style={{
            display: "flex",
            gap: 16,
            flexWrap: "wrap",
            paddingTop: 10,
            borderTop: "1px solid var(--border-hairline)",
          }}
        >
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
            <input
              type="checkbox"
              checked={sidecars.chaptersTxt}
              onChange={(e) =>
                setSidecars({ ...sidecars, chaptersTxt: e.target.checked })
              }
            />
            chapters.txt
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
            <input
              type="checkbox"
              checked={sidecars.cueSheet}
              onChange={(e) =>
                setSidecars({ ...sidecars, cueSheet: e.target.checked })
              }
            />
            .cue sheet
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
            <input
              type="checkbox"
              checked={sidecars.metadataJson}
              onChange={(e) =>
                setSidecars({ ...sidecars, metadataJson: e.target.checked })
              }
            />
            metadata.json
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
            <input
              type="checkbox"
              checked={sidecars.coverJpg}
              onChange={(e) =>
                setSidecars({ ...sidecars, coverJpg: e.target.checked })
              }
            />
            cover.jpg
          </label>
          <label style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 12 }}>
            <input
              type="checkbox"
              checked={zipSplitMp3}
              onChange={(e) => setZipSplitMp3(e.target.checked)}
            />
            Zip split MP3s
          </label>
        </div>

        <div style={{ display: "flex", gap: 8, alignItems: "flex-end", paddingTop: 8 }}>
          <div className="field" style={{ flex: 1 }}>
            <label className="field-label" htmlFor="exp-out-dir">
              Output Directory
            </label>
            <input
              id="exp-out-dir"
              className="input mono"
              placeholder="/path/to/export-folder"
              value={outputDir}
              onChange={(e) => setOutputDir(e.target.value)}
            />
          </div>
          <div className="field" style={{ width: 110 }}>
            <label className="field-label" htmlFor="exp-bitrate">
              Bitrate (kbps)
            </label>
            <input
              id="exp-bitrate"
              type="number"
              className="input mono"
              min={32}
              max={320}
              step={16}
              value={bitrateKbps}
              onChange={(e) => setBitrateKbps(Number(e.target.value))}
            />
          </div>
          <button
            type="button"
            className="btn"
            onClick={() => void handleChooseOutputDir()}
          >
            <FolderOpen size={15} />
            Browse
          </button>
          <button
            type="button"
            className="btn btn-primary"
            disabled={submitting || formats.length === 0}
            onClick={() => void handleStartExport()}
          >
            <Export size={15} />
            {submitting ? "Queueing..." : "Start Export"}
          </button>
        </div>
      </div>
    </div>
  );
}
