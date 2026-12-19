import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

export interface SourceFile {
  path: string;
  sizeBytes: number;
  durationMs: number;
  sha256?: string | null;
}

export interface Chapter {
  id: string;
  title: string;
  startMs: number;
  endMs: number;
}

export interface Metadata {
  title?: string | null;
  subtitle?: string | null;
  author?: string | null;
  narrator?: string | null;
  series?: string | null;
  seriesIndex?: string | null;
  year?: number | null;
  publisher?: string | null;
  isbn?: string | null;
  asin?: string | null;
  genres: string[];
  blurb?: string | null;
}

export interface Book {
  id: string;
  title: string;
  sources: SourceFile[];
  chapters: Chapter[];
  metadata: Metadata;
}

export interface Volume {
  id: string;
  title: string;
  bookIds: string[];
}

export interface Project {
  schemaVersion: number;
  id: string;
  name: string;
  books: Book[];
  volumes: Volume[];
}

export interface AppInfo {
  name: string;
  version: string;
  schemaVersion: number;
}

export type IngestGrouping = "singleBook" | "multiDisc" | "batch";

export type IngestIssueKind =
  | "zeroByteFile"
  | "corruptStream"
  | "bitrateMismatch"
  | "sampleRateMismatch"
  | "duplicateChapterTitle"
  | "unsupportedArchive";

export interface IngestIssue {
  kind: IngestIssueKind;
  path: string;
  message: string;
  isFatal: boolean;
}

export interface ScannedTrack {
  path: string;
  title: string;
  sizeBytes: number;
  durationMs: number;
  sampleRate?: number | null;
  bitrateKbps?: number | null;
  discNumber?: number | null;
  trackNumber?: number | null;
  codec?: string | null;
}

export interface ScannedBook {
  id: string;
  title: string;
  grouping: IngestGrouping;
  tracks: ScannedTrack[];
  issues: IngestIssue[];
}

export interface IngestReport {
  grouping: IngestGrouping;
  books: ScannedBook[];
  issues: IngestIssue[];
  extractedDir?: string | null;
}

export type JobState =
  | "queued"
  | "running"
  | "paused"
  | "completed"
  | "cancelled"
  | "failed";

export interface ExportProgress {
  percent: number;
  outTimeMs: number;
  etaSecs?: number | null;
  stage: string;
}

export interface JobStatus {
  id: string;
  label: string;
  state: JobState;
  progress: ExportProgress;
  outputDir?: string | null;
  error?: string | null;
}

export interface QueueSnapshot {
  maxThreads: number;
  paused: boolean;
  jobs: JobStatus[];
}

export interface ConnectionTestReport {
  reachable: boolean;
  latencyMs: number;
  supportsStructuredOutputs: boolean;
  supportsVision: boolean;
  error?: string | null;
}

export type MarketingAssetKind = "intro" | "outro" | "stinger" | "sponsorRead";

export interface MarketingAsset {
  id: string;
  name: string;
  kind: MarketingAssetKind;
  path: string;
  durationMs: number;
}

export interface IntroOutroBinding {
  intro?: MarketingAsset | null;
  outro?: MarketingAsset | null;
  silenceGapMs: number;
  crossfadeMs: number;
}

export type VolumeChapterStyle = "shiftedLinear" | "hierarchicalPart";

export interface VolumeAssembly {
  title: string;
  sourcePaths: string[];
  chapters: Chapter[];
  totalDurationMs: number;
}

export interface WaveformPeaks {
  durationMs: number;
  sampleRate: number;
  peaks: number[];
}

export interface SilenceSplitConfig {
  silenceAmplitude: number;
  minSilenceMs: number;
  minChapterMs: number;
}

export interface MetadataProfile {
  id: string;
  name: string;
  publisher?: string | null;
  copyright?: string | null;
  encodedBy?: string | null;
  platformUrl?: string | null;
  defaultGenres: string[];
  titleTemplate?: string | null;
}

export interface MetadataCandidate {
  source: "audnexus" | "openLibrary" | "googleBooks" | "hardcover";
  sourceUrl: string;
  metadata: Metadata;
  coverUrl?: string | null;
  runtimeSecs?: number | null;
}

export interface CoverCandidate {
  url: string;
  source: string;
  width: number;
  height: number;
  hasRetailSticker?: boolean | null;
  score: number;
  reasons: string[];
}

export interface CoverRecipe {
  targetSize: number;
  fitMode: "blurPad" | "centerCrop";
  badgeText?: string | null;
  cornerWatermark: boolean;
}

export type ExportFormat =
  | "m4b"
  | "mp3Single"
  | "mp3Split"
  | "flac"
  | "opus"
  | "ogg";

export interface AudioProcessingOptions {
  normalizeLufs?: number | null;
  trimSilence: boolean;
  voicePreset?: string | null;
  speedFactor?: number | null;
}

export interface SidecarOptions {
  chaptersTxt: boolean;
  cueSheet: boolean;
  metadataJson: boolean;
  coverJpg: boolean;
}

export interface MultiExportProfile {
  name: string;
  formats: ExportFormat[];
  zipSplitMp3: boolean;
  bitrateKbps?: number | null;
  sidecars: SidecarOptions;
}

export interface MultiExportRequest {
  baseName: string;
  sources: string[];
  chapters: Chapter[];
  metadata: Metadata;
  audio: AudioProcessingOptions;
  coverBytes?: number[] | null;
  outputDir: string;
  profile: MultiExportProfile;
}

export interface WatchRule {
  id: string;
  name: string;
  inboxDir: string;
  outboxDir: string;
  enabled: boolean;
  settleDelayMs: number;
  metadataProfile?: MetadataProfile | null;
  exportProfile: MultiExportProfile;
  audio: AudioProcessingOptions;
}

export interface WatchRunRecord {
  ruleId: string;
  sourceName: string;
  artifacts: string[];
}

export type ResearchTriageStatus =
  | "readyToReview"
  | "lowConfidence"
  | "conflictFound";

export interface MetadataDiffField {
  field: string;
  currentValue?: string | null;
  proposedValue?: string | null;
  selected: boolean;
}

export interface ResearchProposal {
  triage: ResearchTriageStatus;
  confidence: number;
  runtimeDeltaPct?: number | null;
  sourceLinks: string[];
  fields: MetadataDiffField[];
  proposedMetadata: Metadata;
}

export interface BlurbRewrite {
  blurb: string;
  tagline: string;
}

export type SearchProviderKind =
  | "builtInBookApis"
  | "tavily"
  | "braveSearch"
  | "serper";

export interface ActiveLlmInput {
  providerId: string;
  presetName: string;
  baseUrl: string;
  modelName: string;
  searchProvider: SearchProviderKind;
}

export interface WatchDaemonStatus {
  active: boolean;
  watchedRules: number;
  watchedPaths: string[];
  recentRuns: WatchRunRecord[];
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const ipc = {
  async getAppInfo(): Promise<AppInfo> {
    if (!isTauriRuntime()) {
      return { name: "Prodio", version: "0.1.0", schemaVersion: 1 };
    }
    return invoke<AppInfo>("get_app_info");
  },

  async createProject(name: string): Promise<Project> {
    if (!isTauriRuntime()) {
      return {
        schemaVersion: 1,
        id: crypto.randomUUID(),
        name,
        books: [],
        volumes: [],
      };
    }
    return invoke<Project>("create_project", { name });
  },

  async saveProject(project: Project, path: string): Promise<void> {
    if (!isTauriRuntime()) {
      return;
    }
    return invoke<void>("save_project", { project, path });
  },

  async loadProject(path: string): Promise<Project> {
    if (!isTauriRuntime()) {
      return {
        schemaVersion: 1,
        id: crypto.randomUUID(),
        name: path.split("/").pop()?.replace(/\.abproj$/i, "") || "Opened Project",
        books: [],
        volumes: [],
      };
    }
    return invoke<Project>("load_project", { path });
  },

  async pickProjectToOpen(): Promise<string | null> {
    if (!isTauriRuntime()) {
      return null;
    }
    const selected = await open({
      directory: false,
      multiple: false,
      title: "Open Prodio Project (.abproj)",
      filters: [{ name: "Prodio Project", extensions: ["abproj", "json"] }],
    });
    if (!selected) return null;
    return Array.isArray(selected) ? selected[0] ?? null : selected;
  },

  async pickProjectSavePath(defaultName: string): Promise<string | null> {
    if (!isTauriRuntime()) {
      return null;
    }
    const safeName = defaultName.replace(/[^a-zA-Z0-9 _-]/g, "").trim() || "project";
    return save({
      title: "Save Prodio Project (.abproj)",
      defaultPath: `${safeName}.abproj`,
      filters: [{ name: "Prodio Project", extensions: ["abproj"] }],
    });
  },

  async pickFolder(): Promise<string[] | null> {
    if (!isTauriRuntime()) {
      return null;
    }
    const selected = await open({
      directory: true,
      multiple: true,
      title: "Select Audiobook Folder",
    });
    if (!selected) return null;
    return Array.isArray(selected) ? selected : [selected];
  },

  async pickFiles(): Promise<string[] | null> {
    if (!isTauriRuntime()) {
      return null;
    }
    const selected = await open({
      directory: false,
      multiple: true,
      title: "Select Audiobook Files or Archives",
      filters: [
        {
          name: "Audiobooks & Archives",
          extensions: ["mp3", "m4b", "m4a", "flac", "ogg", "wav", "wma", "opus", "zip", "rar"],
        },
      ],
    });
    if (!selected) return null;
    return Array.isArray(selected) ? selected : [selected];
  },

  async scanInputs(paths: string[]): Promise<IngestReport> {
    if (!isTauriRuntime()) {
      return {
        grouping: paths.length > 1 ? "batch" : "singleBook",
        books: paths.map((p, idx) => ({
          id: `preview-${idx}-${Date.now()}`,
          title: p.split("/").filter(Boolean).pop() || "Imported Audiobook",
          grouping: "singleBook",
          tracks: [
            {
              path: `${p}/Chapter 1.mp3`,
              title: "Chapter 1",
              sizeBytes: 2_450_000,
              durationMs: 420_000,
              sampleRate: 44100,
              bitrateKbps: 128,
            },
          ],
          issues: [],
        })),
        issues: [],
      };
    }
    return invoke<IngestReport>("scan_inputs", { paths });
  },

  async excludeBrokenInputs(report: IngestReport): Promise<IngestReport> {
    if (!isTauriRuntime()) {
      return {
        ...report,
        issues: report.issues.filter((i) => !i.isFatal),
        books: report.books.map((b) => ({
          ...b,
          issues: b.issues.filter((i) => !i.isFatal),
        })),
      };
    }
    return invoke<IngestReport>("exclude_broken_inputs", { report });
  },

  async getQueueSnapshot(): Promise<QueueSnapshot> {
    if (!isTauriRuntime()) {
      return { maxThreads: 4, paused: false, jobs: [] };
    }
    return invoke<QueueSnapshot>("get_queue_snapshot");
  },

  async setQueuePaused(paused: boolean): Promise<QueueSnapshot> {
    if (!isTauriRuntime()) {
      return { maxThreads: 4, paused, jobs: [] };
    }
    return invoke<QueueSnapshot>("set_queue_paused", { paused });
  },

  async setMaxThreads(threads: number): Promise<QueueSnapshot> {
    if (!isTauriRuntime()) {
      return { maxThreads: threads, paused: false, jobs: [] };
    }
    return invoke<QueueSnapshot>("set_max_threads", { threads });
  },

  async enqueueJob(label: string): Promise<string> {
    if (!isTauriRuntime()) {
      return crypto.randomUUID();
    }
    return invoke<string>("enqueue_job", { label });
  },

  async cancelJob(jobId: string): Promise<boolean> {
    if (!isTauriRuntime()) {
      return true;
    }
    return invoke<boolean>("cancel_job", { jobId });
  },

  async revealInFinder(path: string): Promise<void> {
    if (!isTauriRuntime()) {
      return;
    }
    return invoke<void>("reveal_in_finder", { path });
  },

  async saveProviderApiKey(providerId: string, apiKey: string): Promise<void> {
    if (!isTauriRuntime()) {
      return;
    }
    return invoke<void>("save_provider_api_key", { providerId, apiKey });
  },

  async hasProviderApiKey(providerId: string): Promise<boolean> {
    if (!isTauriRuntime()) {
      return false;
    }
    return invoke<boolean>("has_provider_api_key", { providerId });
  },

  async deleteProviderApiKey(providerId: string): Promise<void> {
    if (!isTauriRuntime()) {
      return;
    }
    return invoke<void>("delete_provider_api_key", { providerId });
  },

  async testProviderConnection(params: {
    providerId: string;
    presetName: string;
    baseUrl: string;
    modelName: string;
  }): Promise<ConnectionTestReport> {
    if (!isTauriRuntime()) {
      const valid =
        params.baseUrl.startsWith("http://") ||
        params.baseUrl.startsWith("https://");
      return valid
        ? {
            reachable: true,
            latencyMs: params.baseUrl.includes("localhost") ? 28 : 142,
            supportsStructuredOutputs: true,
            supportsVision:
              params.modelName.includes("4o") ||
              params.modelName.includes("claude") ||
              params.modelName.includes("gemini"),
            error: null,
          }
        : {
            reachable: false,
            latencyMs: 0,
            supportsStructuredOutputs: false,
            supportsVision: false,
            error: "Base URL must begin with http:// or https://",
          };
    }
    return invoke<ConnectionTestReport>("test_provider_connection", {
      providerId: params.providerId,
      presetName: params.presetName,
      baseUrl: params.baseUrl,
      modelName: params.modelName,
    });
  },

  async assembleVolume(params: {
    title: string;
    books: Book[];
    style: VolumeChapterStyle;
    binding: IntroOutroBinding;
  }): Promise<VolumeAssembly> {
    if (!isTauriRuntime()) {
      const chapters: Chapter[] = [];
      let cursor = 0;
      if (params.binding.intro) {
        chapters.push({
          id: crypto.randomUUID(),
          title: params.binding.intro.name,
          startMs: 0,
          endMs: params.binding.intro.durationMs,
        });
        cursor = params.binding.intro.durationMs + params.binding.silenceGapMs;
      }
      let chNum = 1;
      params.books.forEach((b, bIdx) => {
        b.chapters.forEach((c) => {
          const dur = Math.max(c.endMs - c.startMs, 100);
          chapters.push({
            id: crypto.randomUUID(),
            title:
              params.style === "shiftedLinear"
                ? `Chapter ${chNum++}`
                : `Part ${bIdx + 1}: ${b.title} -> ${c.title}`,
            startMs: cursor,
            endMs: cursor + dur,
          });
          cursor += dur;
        });
      });
      if (params.binding.outro) {
        cursor += params.binding.silenceGapMs;
        chapters.push({
          id: crypto.randomUUID(),
          title: params.binding.outro.name,
          startMs: cursor,
          endMs: cursor + params.binding.outro.durationMs,
        });
        cursor += params.binding.outro.durationMs;
      }
      return {
        title: params.title,
        sourcePaths: params.books.flatMap((b) => b.sources.map((s) => s.path)),
        chapters,
        totalDurationMs: cursor,
      };
    }
    return invoke<VolumeAssembly>("assemble_volume_cmd", {
      title: params.title,
      books: params.books,
      style: params.style,
      binding: params.binding,
    });
  },

  async getWaveformPeaks(path: string, buckets = 160): Promise<WaveformPeaks> {
    if (!isTauriRuntime()) {
      const peaks = Array.from({ length: buckets }, (_, i) =>
        Math.max(0.08, Math.abs(Math.sin(i * 0.27) * 0.75 + Math.cos(i * 0.11) * 0.2))
      );
      return { durationMs: 420_000, sampleRate: 44100, peaks };
    }
    return invoke<WaveformPeaks>("get_waveform_peaks", { path, buckets });
  },

  async autoSplitFile(
    path: string,
    config: SilenceSplitConfig,
    useWhisper: boolean
  ): Promise<Chapter[]> {
    if (!isTauriRuntime()) {
      return [
        { id: crypto.randomUUID(), title: "Chapter 1", startMs: 0, endMs: 210_000 },
        { id: crypto.randomUUID(), title: "Chapter 2", startMs: 210_000, endMs: 420_000 },
      ];
    }
    return invoke<Chapter[]>("auto_split_file", {
      path,
      config,
      useWhisper,
    });
  },

  async fetchBookMetadata(query: string): Promise<MetadataCandidate[]> {
    if (!isTauriRuntime()) {
      return [
        {
          source: "openLibrary",
          sourceUrl: `https://openlibrary.org/search.json?q=${encodeURIComponent(query)}`,
          metadata: {
            title: query,
            author: "Frank Herbert",
            year: 1965,
            publisher: "Chilton Books",
            genres: ["Science Fiction"],
            blurb: "Set on the desert planet Arrakis.",
          },
        },
      ];
    }
    return invoke<MetadataCandidate[]>("fetch_book_metadata", { query });
  },

  async applyMetadataTemplate(
    metadata: Metadata,
    profile: MetadataProfile
  ): Promise<Metadata> {
    if (!isTauriRuntime()) {
      let title = metadata.title ?? "";
      if (profile.titleTemplate) {
        title = profile.titleTemplate
          .replace("{Title}", metadata.title ?? "")
          .replace("{Series}", metadata.series ?? "")
          .replace("{SeriesIndex}", metadata.seriesIndex ?? "")
          .trim();
      }
      return {
        ...metadata,
        title: title || metadata.title,
        publisher: profile.publisher || metadata.publisher,
      };
    }
    return invoke<Metadata>("apply_metadata_template", { metadata, profile });
  },

  async cleanSlateFile(path: string): Promise<number> {
    if (!isTauriRuntime()) {
      return 1;
    }
    return invoke<number>("clean_slate_file", { path });
  },

  async findCoverCandidates(
    query: string,
    activeProvider?: ActiveLlmInput | null
  ): Promise<CoverCandidate[]> {
    if (!isTauriRuntime()) {
      return [
        {
          url: "https://is1-ssl.mzstatic.com/image/thumb/1400x1400bb.jpg",
          source: "iTunes / Apple Books",
          width: 1400,
          height: 1400,
          hasRetailSticker: false,
          score: 100,
          reasons: [
            "Ideal audiobook resolution (1400-3000px)",
            "1:1 square audiobook aspect ratio",
          ],
        },
      ];
    }
    return invoke<CoverCandidate[]>("find_cover_candidates", {
      query,
      activeProvider: activeProvider ?? null,
    });
  },

  async enqueueExportJob(
    label: string,
    request: MultiExportRequest
  ): Promise<string> {
    if (!isTauriRuntime()) {
      return crypto.randomUUID();
    }
    return invoke<string>("enqueue_export_job", { label, request });
  },

  async runWatchRuleOnce(rule: WatchRule): Promise<WatchRunRecord[]> {
    if (!isTauriRuntime()) {
      return [];
    }
    return invoke<WatchRunRecord[]>("run_watch_rule_once", { rule });
  },

  async researchBook(
    book: Book,
    activeProvider?: ActiveLlmInput | null
  ): Promise<ResearchProposal> {
    if (!isTauriRuntime()) {
      const proposed: Metadata = {
        ...book.metadata,
        title: book.metadata.title || book.title,
        author: "Frank Herbert",
        narrator: "Scott Brick",
        year: 1965,
        publisher: "Macmillan Audio",
        blurb: "Set on the desert planet Arrakis, Paul Atreides navigates politics and survival.",
      };
      return {
        triage: "readyToReview",
        confidence: 0.92,
        runtimeDeltaPct: 1.4,
        sourceLinks: ["https://openlibrary.org/search.json?q=Dune"],
        fields: [
          {
            field: "author",
            currentValue: book.metadata.author ?? null,
            proposedValue: "Frank Herbert",
            selected: true,
          },
          {
            field: "narrator",
            currentValue: book.metadata.narrator ?? null,
            proposedValue: "Scott Brick",
            selected: true,
          },
          {
            field: "publisher",
            currentValue: book.metadata.publisher ?? null,
            proposedValue: "Macmillan Audio",
            selected: false,
          },
        ],
        proposedMetadata: proposed,
      };
    }
    return invoke<ResearchProposal>("research_book_cmd", {
      book,
      activeProvider: activeProvider ?? null,
    });
  },

  async applyResearchDiff(
    current: Metadata,
    proposal: ResearchProposal,
    selectedFields: string[]
  ): Promise<Metadata> {
    if (!isTauriRuntime()) {
      const set = new Set(selectedFields);
      const p = proposal.proposedMetadata;
      return {
        ...current,
        title: set.has("title") && p.title ? p.title : current.title,
        author: set.has("author") && p.author ? p.author : current.author,
        narrator: set.has("narrator") && p.narrator ? p.narrator : current.narrator,
        publisher: set.has("publisher") && p.publisher ? p.publisher : current.publisher,
        year: set.has("year") && p.year ? p.year : current.year,
        blurb: set.has("blurb") && p.blurb ? p.blurb : current.blurb,
      };
    }
    return invoke<Metadata>("apply_research_diff_cmd", {
      current,
      proposal,
      selectedFields,
    });
  },

  async rewriteBlurb(
    rawBlurb: string,
    activeProvider?: ActiveLlmInput | null
  ): Promise<BlurbRewrite> {
    if (!isTauriRuntime()) {
      const cleaned = rawBlurb.replace(/Exclusive on Audible!/g, "").trim();
      const first = cleaned.split(".")[0]?.trim() || cleaned;
      return { blurb: cleaned, tagline: first ? `${first}.` : "" };
    }
    return invoke<BlurbRewrite>("rewrite_blurb_cmd", {
      rawBlurb,
      activeProvider: activeProvider ?? null,
    });
  },

  async syncWatchDaemon(rules: WatchRule[]): Promise<WatchDaemonStatus> {
    if (!isTauriRuntime()) {
      const enabled = rules.filter((r) => r.enabled);
      return {
        active: enabled.length > 0,
        watchedRules: enabled.length,
        watchedPaths: enabled.map((r) => r.inboxDir),
        recentRuns: [],
      };
    }
    return invoke<WatchDaemonStatus>("sync_watch_daemon", { rules });
  },

  async generateIntroScript(
    platformName: string,
    metadata: Metadata,
    volumeLabel?: string | null
  ): Promise<string> {
    if (!isTauriRuntime()) {
      return `This is ${platformName}. You are listening to ${metadata.title || "this audiobook"}, written by ${metadata.author || "an acclaimed author"}.`;
    }
    return invoke<string>("generate_intro_script_cmd", {
      platformName,
      metadata,
      volumeLabel: volumeLabel ?? null,
    });
  },
};
