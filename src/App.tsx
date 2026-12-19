import { useEffect, useState } from "react";
import {
  Books,
  ClockCounterClockwise,
  FileAudio,
  FloppyDisk,
  FolderOpen,
  Folders,
  GearSix,
  ListChecks,
  Pause,
  Play,
  Plus,
  Queue as QueueIcon,
  Sliders,
  Trash,
  UploadSimple,
  WarningCircle,
  X,
} from "@phosphor-icons/react";
import { BookInspector } from "./components/BookInspector";
import { ConfirmModal } from "./components/ConfirmModal";
import { HistoryDrawer } from "./components/HistoryDrawer";
import {
  DEFAULT_SETTINGS,
  SettingsView,
  type SettingsState,
} from "./components/SettingsView";
import {
  appendHistoryEntry,
  loadHistory,
  type FeatureScope,
  type HistoryEntry,
} from "./lib/history";
import {
  ipc,
  isTauriRuntime,
  type ActiveLlmInput,
  type Book,
  type IngestReport,
  type MarketingAsset,
  type MarketingAssetKind,
  type Project,
  type QueueSnapshot,
  type ScannedBook,
  type WatchDaemonStatus,
  type WatchRule,
} from "./lib/ipc";

interface TemplateItem {
  id: string;
  name: string;
  publisher: string;
  titleTemplate: string;
}

interface WatchRuleItem {
  id: string;
  name: string;
  inbox: string;
  outbox: string;
  enabled: boolean;
}

interface ConfirmState {
  title: string;
  description: string;
  confirmLabel: string;
  tone?: "default" | "danger";
  rollbackHint?: string;
  onConfirm: () => void;
}

const SETTINGS_STORAGE_KEY = "prodio.settings.v1";
const ASSETS_STORAGE_KEY = "prodio.marketing_assets.v1";
const WATCH_STORAGE_KEY = "prodio.watch_rules.v1";

function loadSavedWatchRules(): WatchRuleItem[] {
  try {
    const raw = window.localStorage.getItem(WATCH_STORAGE_KEY);
    if (!raw) return [];
    return JSON.parse(raw) as WatchRuleItem[];
  } catch {
    return [];
  }
}

function loadSavedAssets(): MarketingAsset[] {
  try {
    const raw = window.localStorage.getItem(ASSETS_STORAGE_KEY);
    if (!raw) return [];
    return JSON.parse(raw) as MarketingAsset[];
  } catch {
    return [];
  }
}

function loadSavedSettings(): SettingsState {
  try {
    const raw = window.localStorage.getItem(SETTINGS_STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<SettingsState>) };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

const NAV_ITEMS: Array<{
  id: FeatureScope;
  label: string;
  icon: typeof Books;
}> = [
  { id: "studio", label: "Studio", icon: Books },
  { id: "templates", label: "Intros & Templates", icon: Sliders },
  { id: "watch", label: "Watch Folders", icon: Folders },
  { id: "queue", label: "Queue", icon: QueueIcon },
  { id: "settings", label: "Settings", icon: GearSix },
];

export function App() {
  const [section, setSection] = useState<FeatureScope>("studio");
  const [project, setProject] = useState<Project | null>(null);
  const [projectPath, setProjectPath] = useState<string | null>(null);
  const [activeBookId, setActiveBookId] = useState<string | null>(null);

  // Studio state
  const [pathInput, setPathInput] = useState("");
  const [isScanning, setIsScanning] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);
  const [studioError, setStudioError] = useState<string | null>(null);
  const [ingestReport, setIngestReport] = useState<IngestReport | null>(null);
  const [showPreflight, setShowPreflight] = useState(false);

  // Templates & Watch state
  const [templates, setTemplates] = useState<TemplateItem[]>([
    {
      id: "tmpl-house",
      name: "House Standard",
      publisher: "Prodio Press",
      titleTemplate: "{Series} - Book {SeriesIndex}: {Title}",
    },
  ]);
  const [marketingAssets, setMarketingAssets] =
    useState<MarketingAsset[]>(loadSavedAssets);
  const [watchRules, setWatchRules] =
    useState<WatchRuleItem[]>(loadSavedWatchRules);
  const [watchDaemonStatus, setWatchDaemonStatus] =
    useState<WatchDaemonStatus>({
      active: false,
      watchedRules: 0,
      watchedPaths: [],
      recentRuns: [],
    });

  // Queue state
  const [queue, setQueue] = useState<QueueSnapshot>({
    maxThreads: 4,
    paused: false,
    jobs: [],
  });
  const [queueError, setQueueError] = useState<string | null>(null);

  // Settings state (persisted)
  const [settings, setSettings] = useState<SettingsState>(loadSavedSettings);

  // Per-feature History & Rollback
  const [history, setHistory] =
    useState<Record<FeatureScope, HistoryEntry[]>>(loadHistory);
  const [historyOpen, setHistoryOpen] = useState(false);

  // Confirmation modal & transient toasts
  const [confirmState, setConfirmState] = useState<ConfirmState | null>(null);
  const [toasts, setToasts] = useState<Array<{ id: string; text: string }>>([]);

  function notify(text: string) {
    const id = crypto.randomUUID();
    setToasts((prev) => [...prev, { id, text }]);
    window.setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 3400);
  }

  function recordHistory(
    feature: FeatureScope,
    action: string,
    detail: string,
    snapshot?: unknown
  ) {
    setHistory((prev) =>
      appendHistoryEntry(prev, feature, action, detail, snapshot)
    );
  }

  useEffect(() => {
    void ipc
      .getQueueSnapshot()
      .then(setQueue)
      .catch((err) =>
        setQueueError(err instanceof Error ? err.message : String(err))
      );
  }, []);

  // Live 1-second refresh while viewing Queue or while jobs are active
  useEffect(() => {
    const hasActive = queue.jobs.some(
      (j) => j.state === "queued" || j.state === "running"
    );
    if (!isTauriRuntime() || (!hasActive && section !== "queue")) return;
    const timer = window.setInterval(() => {
      void ipc.getQueueSnapshot().then(setQueue).catch(() => {});
    }, 1000);
    return () => window.clearInterval(timer);
  }, [section, queue.jobs]);

  // Sync background notify WatchDaemon whenever Watch Rules change
  useEffect(() => {
    const payload: WatchRule[] = watchRules.map((r) => ({
      id: r.id,
      name: r.name,
      inboxDir: r.inbox,
      outboxDir: r.outbox,
      enabled: r.enabled,
      settleDelayMs: 500,
      metadataProfile: null,
      exportProfile: {
        name: "Auto M4B",
        formats: ["m4b"],
        zipSplitMp3: false,
        bitrateKbps: 64,
        sidecars: {
          chaptersTxt: false,
          cueSheet: false,
          metadataJson: true,
          coverJpg: false,
        },
      },
      audio: {
        normalizeLufs: -16,
        trimSilence: false,
        voicePreset: null,
        speedFactor: null,
      },
    }));
    void ipc
      .syncWatchDaemon(payload)
      .then(setWatchDaemonStatus)
      .catch(() => {});
  }, [watchRules]);

  // Native Tauri drag-and-drop listener for folders & archives
  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    void import("@tauri-apps/api/webview")
      .then(({ getCurrentWebview }) =>
        getCurrentWebview().onDragDropEvent((event) => {
          if (event.payload.type === "over") {
            setIsDragOver(true);
          } else if (event.payload.type === "leave") {
            setIsDragOver(false);
          } else if (event.payload.type === "drop") {
            setIsDragOver(false);
            if (event.payload.paths.length > 0) {
              void runScan(event.payload.paths);
            }
          }
        })
      )
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        // Non-fatal in preview environments
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  function scannedToBook(scanned: ScannedBook): Book {
    let cursorMs = 0;
    const chapters = scanned.tracks.map((t, idx) => {
      const dur = Math.max(t.durationMs, 100);
      const ch = {
        id: `${scanned.id}-ch-${idx + 1}`,
        title: t.title,
        startMs: cursorMs,
        endMs: cursorMs + dur,
      };
      cursorMs += dur;
      return ch;
    });
    return {
      id: scanned.id,
      title: scanned.title,
      sources: scanned.tracks.map((t) => ({
        path: t.path,
        sizeBytes: t.sizeBytes,
        durationMs: t.durationMs,
        sha256: null,
      })),
      chapters,
      metadata: {
        title: scanned.title,
        genres: [],
      },
    };
  }

  async function runScan(paths: string[]) {
    if (paths.length === 0) return;
    setIsScanning(true);
    setStudioError(null);
    const priorReport = ingestReport;
    try {
      const report = await ipc.scanInputs(paths);
      setIngestReport(report);
      const scannedBooks = report.books.map(scannedToBook);
      setProject((prev) => {
        const base: Project = prev ?? {
          schemaVersion: 1,
          id: crypto.randomUUID(),
          name: report.books[0]?.title || "Untitled Audiobook Project",
          books: [],
          volumes: [],
        };
        const existingIds = new Set(base.books.map((b) => b.id));
        const merged = [
          ...base.books,
          ...scannedBooks.filter((b) => !existingIds.has(b.id)),
        ];
        return { ...base, books: merged };
      });
      const totalIssues =
        report.issues.length +
        report.books.reduce((sum, b) => sum + b.issues.length, 0);
      setShowPreflight(totalIssues > 0);
      recordHistory(
        "studio",
        "Scanned Audiobook Inputs",
        `Scanned ${paths.join(", ")} (${report.books.length} book${report.books.length === 1 ? "" : "s"})`,
        priorReport
      );
      notify(
        `Scanned ${report.books.length} book${report.books.length === 1 ? "" : "s"}.`
      );
    } catch (err) {
      const msg =
        err instanceof Error ? err.message : "Failed to scan selected paths.";
      setStudioError(msg);
    } finally {
      setIsScanning(false);
    }
  }

  async function handleChooseFolder() {
    try {
      const picked = await ipc.pickFolder();
      if (picked && picked.length > 0) {
        setPathInput(picked[0]);
        await runScan(picked);
      } else if (!isTauriRuntime()) {
        notify("Native Finder opens in the desktop app. Use the path box in browser preview.");
      }
    } catch (err) {
      setStudioError(
        err instanceof Error ? err.message : "Could not open folder picker."
      );
    }
  }

  async function handleChooseFiles() {
    try {
      const picked = await ipc.pickFiles();
      if (picked && picked.length > 0) {
        setPathInput(picked[0]);
        await runScan(picked);
      } else if (!isTauriRuntime()) {
        notify("Native file picker opens in the desktop app.");
      }
    } catch (err) {
      setStudioError(
        err instanceof Error ? err.message : "Could not open file picker."
      );
    }
  }

  async function handleNewProject() {
    const prior = project;
    try {
      const created = await ipc.createProject("Untitled Audiobook Project");
      setProject(created);
      setProjectPath(null);
      setActiveBookId(null);
      recordHistory(
        "studio",
        "Created Project",
        `Initialized "${created.name}"`,
        prior
      );
      notify("Created new non-destructive project.");
    } catch (err) {
      setStudioError(
        err instanceof Error ? err.message : "Could not create project."
      );
    }
  }

  async function handleOpenProject() {
    try {
      const picked = await ipc.pickProjectToOpen();
      if (!picked) {
        if (!isTauriRuntime()) {
          notify("Native .abproj file picker opens in the desktop app.");
        }
        return;
      }
      const loaded = await ipc.loadProject(picked);
      const prior = project;
      setProject(loaded);
      setProjectPath(picked);
      setActiveBookId(null);
      recordHistory(
        "studio",
        "Opened Project",
        `Loaded "${loaded.name}" from ${picked}`,
        prior
      );
      notify(`Opened "${loaded.name}".`);
    } catch (err) {
      setStudioError(
        err instanceof Error ? err.message : "Could not open .abproj file."
      );
    }
  }

  async function handleSaveProject() {
    if (!project) return;
    try {
      let targetPath = projectPath;
      if (!targetPath) {
        targetPath = await ipc.pickProjectSavePath(project.name);
        if (!targetPath) {
          if (!isTauriRuntime()) {
            notify("Project saved (preview mode).");
          }
          return;
        }
      }
      await ipc.saveProject(project, targetPath);
      setProjectPath(targetPath);
      recordHistory(
        "studio",
        "Saved Project",
        `Saved "${project.name}" to ${targetPath}`
      );
      notify(`Saved "${project.name}".`);
    } catch (err) {
      setStudioError(
        err instanceof Error ? err.message : "Could not save .abproj file."
      );
    }
  }

  function updateWatchRules(
    next: WatchRuleItem[],
    action: string,
    detail: string
  ) {
    const prior = watchRules;
    setWatchRules(next);
    try {
      window.localStorage.setItem(WATCH_STORAGE_KEY, JSON.stringify(next));
    } catch {
      // ignore storage errors
    }
    recordHistory("watch", action, detail, prior);
  }

  async function handleRunWatchNow(rule: WatchRuleItem) {
    try {
      const runs = await ipc.runWatchRuleOnce({
        id: rule.id,
        name: rule.name,
        inboxDir: rule.inbox,
        outboxDir: rule.outbox,
        enabled: true,
        settleDelayMs: 0,
        metadataProfile: null,
        exportProfile: {
          name: "Watch M4B",
          formats: ["m4b"],
          zipSplitMp3: false,
          bitrateKbps: 96,
          sidecars: {
            chaptersTxt: false,
            cueSheet: false,
            metadataJson: true,
            coverJpg: false,
          },
        },
        audio: {
          normalizeLufs: settings.defaultLufsTarget,
          trimSilence: false,
          voicePreset: null,
          speedFactor: 1.0,
        },
      });
      recordHistory(
        "watch",
        "Ran Watch Folder Scan",
        `Processed ${runs.length} book(s) in "${rule.name}"`
      );
      notify(
        runs.length > 0
          ? `Processed ${runs.length} book(s) into Outbox.`
          : `No new audiobooks found in "${rule.inbox}".`
      );
    } catch (err) {
      notify(err instanceof Error ? err.message : "Watch scan failed.");
    }
  }

  function updateMarketingAssets(
    next: MarketingAsset[],
    action: string,
    detail: string
  ) {
    const prior = marketingAssets;
    setMarketingAssets(next);
    try {
      window.localStorage.setItem(ASSETS_STORAGE_KEY, JSON.stringify(next));
    } catch {
      // ignore storage errors
    }
    recordHistory("templates", action, detail, prior);
  }

  async function handleAddMarketingAsset(kind: MarketingAssetKind) {
    const picked = await ipc.pickFiles();
    const chosenPath = picked?.[0] ?? `/assets/${kind}-${marketingAssets.length + 1}.mp3`;
    const fileName =
      chosenPath.split("/").pop()?.replace(/\.[^.]+$/, "") ||
      `Platform ${kind}`;
    const created: MarketingAsset = {
      id: `asset-${crypto.randomUUID()}`,
      name: fileName,
      kind,
      path: chosenPath,
      durationMs: 4000,
    };
    updateMarketingAssets(
      [...marketingAssets, created],
      "Added Intro/Outro Asset",
      `Added ${kind} "${created.name}"`
    );
    notify(`Added ${kind} "${created.name}".`);
  }

  function handleUpdateBook(updated: Book, action: string, detail: string) {
    if (!project) return;
    const prior = project;
    setProject({
      ...project,
      books: project.books.map((b) => (b.id === updated.id ? updated : b)),
    });
    recordHistory("studio", action, detail, prior);
  }

  function requestExcludeBroken() {
    if (!ingestReport) return;
    const snapshot = ingestReport;
    setConfirmState({
      title: "Exclude broken files from this batch?",
      description:
        "Zero-byte and corrupt tracks will be removed from the active staging list. Source files on disk are never modified or deleted.",
      confirmLabel: "Exclude Broken",
      tone: "danger",
      rollbackHint:
        "You can restore the full pre-flight scan list anytime from Studio History.",
      onConfirm: () => {
        setConfirmState(null);
        void ipc
          .excludeBrokenInputs(snapshot)
          .then((cleaned) => {
            setIngestReport(cleaned);
            setShowPreflight(false);
            recordHistory(
              "studio",
              "Excluded Broken Files",
              "Removed fatal zero-byte/corrupt files from staging",
              snapshot
            );
            notify("Broken files excluded from staging.");
          })
          .catch((err) =>
            setStudioError(
              err instanceof Error ? err.message : "Failed to exclude files."
            )
          );
      },
    });
  }

  async function handleEnqueueBook(bookTitle: string) {
    try {
      const id = await ipc.enqueueJob(`${bookTitle} -> M4B`);
      const nextQueue = await ipc.getQueueSnapshot();
      const jobs =
        nextQueue.jobs.length > 0
          ? nextQueue.jobs
          : [
              ...queue.jobs,
              {
                id,
                label: `${bookTitle} -> M4B`,
                state: "queued" as const,
                progress: { percent: 0, outTimeMs: 0, stage: "queued" },
              },
            ];
      const priorQueue = queue;
      setQueue({ ...nextQueue, jobs });
      recordHistory(
        "queue",
        "Enqueued Export Job",
        `Queued "${bookTitle} -> M4B"`,
        priorQueue
      );
      notify(`Queued "${bookTitle}" for export.`);
    } catch (err) {
      setQueueError(err instanceof Error ? err.message : "Failed to enqueue job.");
    }
  }

  function handleUpdateSettings(
    next: SettingsState,
    action: string,
    detail: string,
    recordSnapshot = true
  ) {
    const prior = settings;
    setSettings(next);
    try {
      window.localStorage.setItem(SETTINGS_STORAGE_KEY, JSON.stringify(next));
    } catch {
      // ignore storage errors
    }
    recordHistory("settings", action, detail, recordSnapshot ? prior : undefined);
  }

  function handleRequestRollback(entry: HistoryEntry) {
    setConfirmState({
      title: `Rollback "${entry.action}"?`,
      description: `This will restore the state from right before "${entry.action}" (${entry.timestamp}).`,
      confirmLabel: "Rollback State",
      tone: "default",
      onConfirm: () => {
        setConfirmState(null);
        if (entry.feature === "studio") {
          setIngestReport((entry.snapshot as IngestReport | null) ?? null);
          setShowPreflight(false);
        } else if (entry.feature === "settings" && entry.snapshot) {
          const restored = entry.snapshot as SettingsState;
          setSettings(restored);
          try {
            window.localStorage.setItem(
              SETTINGS_STORAGE_KEY,
              JSON.stringify(restored)
            );
          } catch {
            // ignore
          }
        } else if (entry.feature === "templates" && Array.isArray(entry.snapshot)) {
          setTemplates(entry.snapshot as TemplateItem[]);
        } else if (entry.feature === "watch" && Array.isArray(entry.snapshot)) {
          setWatchRules(entry.snapshot as WatchRuleItem[]);
        } else if (entry.feature === "queue" && entry.snapshot) {
          setQueue(entry.snapshot as QueueSnapshot);
        }
        recordHistory(
          entry.feature,
          "Rolled Back Action",
          `Restored state prior to "${entry.action}"`
        );
        setHistoryOpen(false);
        notify(`Rolled back "${entry.action}".`);
      },
    });
  }

  const allIssues = ingestReport
    ? [...ingestReport.issues, ...ingestReport.books.flatMap((b) => b.issues)]
    : [];

  const currentHistory = history[section] ?? [];

  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Primary navigation">
        <div className="brand-lockup">
          <img
            src="/prodio-icon.png"
            alt="Prodio logo"
            className="brand-icon"
          />
          <span className="brand-title">PRODIO</span>
        </div>

        <nav className="nav-list">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            return (
              <button
                key={item.id}
                type="button"
                className="nav-item"
                aria-current={section === item.id ? "page" : undefined}
                onClick={() => setSection(item.id)}
              >
                <Icon size={17} weight={section === item.id ? "fill" : "regular"} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>
      </aside>

      <main className="main-pane">
        <header className="topbar">
          <div>
            <h1 className="topbar-title">
              {NAV_ITEMS.find((i) => i.id === section)?.label}
            </h1>
            {project && section === "studio" && (
              <p className="muted" style={{ fontSize: 12 }} data-testid="active-project-name">
                {project.name} ({project.books.length} books)
              </p>
            )}
          </div>

          <div className="topbar-actions">
            <button
              type="button"
              className="btn"
              onClick={() => setHistoryOpen(true)}
            >
              <ClockCounterClockwise size={15} />
              <span>History</span>
              {currentHistory.length > 0 && (
                <span className="pill mono">{currentHistory.length}</span>
              )}
            </button>
            {section === "studio" && (
              <>
                <button
                  type="button"
                  className="btn"
                  onClick={() => void handleOpenProject()}
                >
                  <FolderOpen size={15} />
                  Open .abproj
                </button>
                {project && (
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void handleSaveProject()}
                  >
                    <FloppyDisk size={15} />
                    Save .abproj
                  </button>
                )}
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => void handleNewProject()}
                >
                  <Plus size={15} weight="bold" />
                  New Project
                </button>
              </>
            )}
          </div>
        </header>

        <section className="content">
          <div className="page-container">
          {section === "studio" &&
            (() => {
              const activeBook =
                activeBookId && project
                  ? project.books.find((b) => b.id === activeBookId) ?? null
                  : null;
              if (activeBook) {
                const chosenProvider =
                  settings.providers.find(
                    (p) => p.id === settings.activeProviderId
                  ) ?? null;
                const activeProvider: ActiveLlmInput | null = chosenProvider
                  ? {
                      providerId: chosenProvider.id,
                      presetName: chosenProvider.presetName,
                      baseUrl: chosenProvider.baseUrl,
                      modelName: chosenProvider.modelName,
                      searchProvider: settings.searchProvider,
                    }
                  : null;
                return (
                  <BookInspector
                    book={activeBook}
                    activeProvider={activeProvider}
                    marketingAssets={marketingAssets}
                    metadataProfiles={templates.map((t) => ({
                      id: t.id,
                      name: t.name,
                      publisher: t.publisher,
                      defaultGenres: [],
                      titleTemplate: t.titleTemplate,
                    }))}
                    onBack={() => setActiveBookId(null)}
                    onUpdateBook={handleUpdateBook}
                    onEnqueueExport={(title) => void handleEnqueueBook(title)}
                    onRequestConfirm={(opts) =>
                      setConfirmState({
                        ...opts,
                        onConfirm: () => {
                          setConfirmState(null);
                          opts.onConfirm();
                        },
                      })
                    }
                    onNotify={notify}
                  />
                );
              }
              return (
            <>
              {studioError && (
                <div className="banner banner-error" role="alert">
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <WarningCircle size={18} />
                    <span>{studioError}</span>
                  </div>
                  <div style={{ display: "flex", gap: 6 }}>
                    {pathInput.trim() && (
                      <button
                        type="button"
                        className="btn btn-sm"
                        onClick={() => void runScan([pathInput.trim()])}
                      >
                        Retry
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      aria-label="Dismiss error"
                      onClick={() => setStudioError(null)}
                    >
                      <X size={14} />
                    </button>
                  </div>
                </div>
              )}

              <div
                className={`drop-zone ${isDragOver ? "drag-active" : ""}`}
                data-testid="studio-drop-zone"
                onDragOver={(e) => {
                  e.preventDefault();
                  setIsDragOver(true);
                }}
                onDragLeave={() => setIsDragOver(false)}
                onDrop={(e) => {
                  e.preventDefault();
                  setIsDragOver(false);
                  const dropped = Array.from(e.dataTransfer.files)
                    .map((f) => (f as File & { path?: string }).path || f.name)
                    .filter(Boolean);
                  if (dropped.length > 0) {
                    void runScan(dropped);
                  }
                }}
              >
                <UploadSimple size={34} weight="duotone" />
                <h2 style={{ fontSize: 16, fontWeight: 600 }}>
                  Drop audiobook folders, .m4b, or .zip/.rar here
                </h2>
                <p className="muted" style={{ maxWidth: 480 }}>
                  Non-destructive studio workspace. Choose a folder from Finder,
                  drop files directly, or paste a path below.
                </p>

                <div style={{ display: "flex", gap: 10, flexWrap: "wrap", justifyContent: "center" }}>
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={isScanning}
                    onClick={() => void handleChooseFolder()}
                  >
                    <FolderOpen size={16} />
                    Choose Folder
                  </button>
                  <button
                    type="button"
                    className="btn"
                    disabled={isScanning}
                    onClick={() => void handleChooseFiles()}
                  >
                    <FileAudio size={16} />
                    Choose Files / Archive
                  </button>
                </div>

                <div
                  style={{
                    display: "flex",
                    gap: 8,
                    marginTop: 8,
                    width: "100%",
                    maxWidth: 520,
                  }}
                >
                  <input
                    type="text"
                    className="input mono"
                    aria-label="Folder or archive path"
                    placeholder="/path/to/audiobook-folder or .zip"
                    value={pathInput}
                    onChange={(e) => setPathInput(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter" && pathInput.trim()) {
                        void runScan([pathInput.trim()]);
                      }
                    }}
                  />
                  <button
                    type="button"
                    className="btn"
                    disabled={isScanning || !pathInput.trim()}
                    onClick={() => void runScan([pathInput.trim()])}
                  >
                    {isScanning ? "Scanning..." : "Scan Path"}
                  </button>
                </div>
              </div>

              {isScanning && (
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "repeat(auto-fill, minmax(260px, 1fr))",
                    gap: 14,
                  }}
                  aria-label="Scanning audiobooks"
                >
                  {[0, 1, 2].map((i) => (
                    <div key={i} className="card" style={{ display: "flex", flexDirection: "column", gap: 10 }}>
                      <div className="skeleton" style={{ height: 18, width: "65%" }} />
                      <div className="skeleton" style={{ height: 14, width: "45%" }} />
                      <div className="skeleton" style={{ height: 30, width: "100%" }} />
                    </div>
                  ))}
                </div>
              )}

              {showPreflight && allIssues.length > 0 && (
                <div
                  className="card"
                  data-testid="preflight-drawer"
                  style={{ borderColor: "var(--accent-solid)" }}
                >
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                      marginBottom: 10,
                      gap: 12,
                    }}
                  >
                    <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                      <ListChecks size={18} />
                      <strong style={{ fontSize: 14 }}>
                        Pre-Flight Integrity Audit ({allIssues.length} issue
                        {allIssues.length === 1 ? "" : "s"})
                      </strong>
                    </div>
                    <div style={{ display: "flex", gap: 8 }}>
                      <button
                        type="button"
                        className="btn btn-primary btn-sm"
                        onClick={requestExcludeBroken}
                      >
                        Exclude Broken
                      </button>
                      <button
                        type="button"
                        className="btn btn-sm"
                        onClick={() => setShowPreflight(false)}
                      >
                        Proceed Anyway
                      </button>
                    </div>
                  </div>
                  <ul style={{ paddingLeft: 18, fontSize: 13 }}>
                    {allIssues.map((issue, i) => (
                      <li key={i} style={{ marginBottom: 4 }}>
                        <span className="pill mono" style={{ marginRight: 6 }}>
                          {issue.kind}
                        </span>
                        {issue.message}
                      </li>
                    ))}
                  </ul>
                </div>
              )}

              {!isScanning && ingestReport && ingestReport.books.length > 0 && (
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "repeat(auto-fill, minmax(280px, 1fr))",
                    gap: 14,
                  }}
                  data-testid="scanned-books-grid"
                >
                  {ingestReport.books.map((book) => (
                    <div
                      key={book.id}
                      className="card"
                      style={{ display: "flex", flexDirection: "column", gap: 10 }}
                    >
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                          gap: 8,
                        }}
                      >
                        <strong style={{ fontSize: 14 }}>{book.title}</strong>
                        <span className="pill mono">{book.grouping}</span>
                      </div>
                      <p className="muted mono" style={{ fontSize: 12 }}>
                        {book.tracks.length} track
                        {book.tracks.length === 1 ? "" : "s"} ·{" "}
                        {book.issues.length} issue
                        {book.issues.length === 1 ? "" : "s"}
                      </p>
                      <div style={{ display: "flex", gap: 8, marginTop: 4 }}>
                        <button
                          type="button"
                          className="btn btn-primary btn-sm"
                          onClick={() => setActiveBookId(book.id)}
                        >
                          Open Inspector
                        </button>
                        <button
                          type="button"
                          className="btn btn-sm"
                          onClick={() => void handleEnqueueBook(book.title)}
                        >
                          Queue M4B Export
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </>
              );
            })()}

          {section === "templates" && (
            <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                }}
              >
                <div>
                  <h2 style={{ fontSize: 16, fontWeight: 600 }}>
                    Metadata Profiles & Intros
                  </h2>
                  <p className="muted">
                    Reusable publisher tags, dynamic title tokens, and platform
                    intro/outro bindings.
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8 }}>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void handleAddMarketingAsset("intro")}
                  >
                    <Plus size={15} />
                    Add Intro Audio
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => void handleAddMarketingAsset("outro")}
                  >
                    <Plus size={15} />
                    Add Outro Audio
                  </button>
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => {
                      const prior = templates;
                      const created: TemplateItem = {
                        id: `tmpl-${crypto.randomUUID()}`,
                        name: `Profile ${templates.length + 1}`,
                        publisher: "Prodio Press",
                        titleTemplate: "{Series} - Book {SeriesIndex}: {Title}",
                      };
                      setTemplates([...templates, created]);
                      recordHistory(
                        "templates",
                        "Created Metadata Profile",
                        `Added "${created.name}"`,
                        prior
                      );
                      notify(`Created profile "${created.name}".`);
                    }}
                  >
                    <Plus size={15} />
                    New Profile
                  </button>
                </div>
              </div>

              {marketingAssets.length > 0 && (
                <div className="list-surface" data-testid="marketing-assets-list">
                  {marketingAssets.map((asset) => (
                    <div key={asset.id} className="list-row">
                      <div>
                        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                          <strong style={{ fontSize: 13 }}>{asset.name}</strong>
                          <span className="pill mono">{asset.kind}</span>
                        </div>
                        <p className="mono muted" style={{ fontSize: 11 }}>
                          {asset.path}
                        </p>
                      </div>
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        aria-label={`Delete asset ${asset.name}`}
                        onClick={() =>
                          setConfirmState({
                            title: `Delete "${asset.name}"?`,
                            description: "Remove this audio asset from your global library.",
                            confirmLabel: "Delete Asset",
                            tone: "danger",
                            rollbackHint: "You can restore it from Intros & Templates History.",
                            onConfirm: () => {
                              setConfirmState(null);
                              updateMarketingAssets(
                                marketingAssets.filter((a) => a.id !== asset.id),
                                "Deleted Intro/Outro Asset",
                                `Removed "${asset.name}"`
                              );
                              notify(`Deleted "${asset.name}".`);
                            },
                          })
                        }
                      >
                        <Trash size={14} />
                      </button>
                    </div>
                  ))}
                </div>
              )}

              <div
                style={{
                  display: "grid",
                  gridTemplateColumns: "repeat(auto-fill, minmax(300px, 1fr))",
                  gap: 14,
                }}
              >
                {templates.map((t) => (
                  <div key={t.id} className="card">
                    <div
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                        marginBottom: 8,
                      }}
                    >
                      <strong>{t.name}</strong>
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        aria-label={`Delete ${t.name}`}
                        onClick={() =>
                          setConfirmState({
                            title: `Delete "${t.name}"?`,
                            description:
                              "Remove this metadata profile from your library.",
                            confirmLabel: "Delete Profile",
                            tone: "danger",
                            rollbackHint:
                              "You can undo this deletion from Intros & Templates History.",
                            onConfirm: () => {
                              const prior = templates;
                              setTemplates(
                                templates.filter((item) => item.id !== t.id)
                              );
                              setConfirmState(null);
                              recordHistory(
                                "templates",
                                "Deleted Metadata Profile",
                                `Removed "${t.name}"`,
                                prior
                              );
                              notify(`Deleted "${t.name}".`);
                            },
                          })
                        }
                      >
                        <Trash size={14} />
                      </button>
                    </div>
                    <p className="muted" style={{ fontSize: 12 }}>
                      Publisher: {t.publisher}
                    </p>
                    <p
                      className="mono muted"
                      style={{ fontSize: 11, marginTop: 4 }}
                    >
                      {t.titleTemplate}
                    </p>
                  </div>
                ))}
              </div>
            </div>
          )}

          {section === "watch" && (
            <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                }}
              >
                <div>
                  <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                    <h2 style={{ fontSize: 16, fontWeight: 600 }}>
                      Watch Folders
                    </h2>
                    <span
                      className={`pill ${watchDaemonStatus.active ? "pill-active" : ""}`}
                      data-testid="watch-daemon-status"
                    >
                      {watchDaemonStatus.active
                        ? `Daemon Active · ${watchDaemonStatus.watchedRules}`
                        : "Idle"}
                    </span>
                  </div>
                  <p className="muted">
                    Automatically ingest books dropped in an Inbox folder and
                    export finished packages to Outbox.
                  </p>
                </div>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    void (async () => {
                      const inboxPick = await ipc.pickFolder();
                      const outboxPick = inboxPick ? await ipc.pickFolder() : null;
                      const created: WatchRuleItem = {
                        id: `watch-${crypto.randomUUID()}`,
                        name: `Watch Rule ${watchRules.length + 1}`,
                        inbox: inboxPick?.[0] ?? "~/Audiobooks/Inbox",
                        outbox: outboxPick?.[0] ?? "~/Audiobooks/Outbox",
                        enabled: true,
                      };
                      updateWatchRules(
                        [...watchRules, created],
                        "Added Watch Rule",
                        `${created.inbox} -> ${created.outbox}`
                      );
                      notify(`Added "${created.name}".`);
                    })();
                  }}
                >
                  <Plus size={15} />
                  Add Watch Folder
                </button>
              </div>

              {watchRules.length === 0 ? (
                <div
                  className="card"
                  style={{ textAlign: "center", padding: "36px 20px" }}
                >
                  <p className="muted">
                    No watch folders configured yet. Add one to automate
                    Inbox-to-Outbox packaging.
                  </p>
                </div>
              ) : (
                <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
                  {watchRules.map((rule) => (
                    <div
                      key={rule.id}
                      className="card"
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                        gap: 12,
                      }}
                    >
                      <div>
                        <strong>{rule.name}</strong>
                        <p className="mono muted" style={{ fontSize: 12 }}>
                          {rule.inbox} → {rule.outbox}
                        </p>
                      </div>
                      <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                        <button
                          type="button"
                          className="btn btn-sm"
                          onClick={() => void handleRunWatchNow(rule)}
                        >
                          Scan Inbox Now
                        </button>
                        <button
                          type="button"
                          className={`pill ${rule.enabled ? "pill-active" : ""}`}
                          style={{ cursor: "pointer" }}
                          onClick={() =>
                            updateWatchRules(
                              watchRules.map((r) =>
                                r.id === rule.id
                                  ? { ...r, enabled: !r.enabled }
                                  : r
                              ),
                              "Toggled Watch Rule",
                              `${rule.name} ${rule.enabled ? "paused" : "resumed"}`
                            )
                          }
                        >
                          {rule.enabled ? "Watching" : "Paused"}
                        </button>
                        <button
                          type="button"
                          className="btn btn-sm"
                          onClick={() =>
                            setConfirmState({
                              title: `Remove "${rule.name}"?`,
                              description:
                                "Prodio will stop monitoring this Inbox folder.",
                              confirmLabel: "Remove Rule",
                              tone: "danger",
                              rollbackHint:
                                "You can restore this rule from Watch Folders History.",
                              onConfirm: () => {
                                setConfirmState(null);
                                updateWatchRules(
                                  watchRules.filter((r) => r.id !== rule.id),
                                  "Removed Watch Rule",
                                  `Removed "${rule.name}"`
                                );
                                notify(`Removed "${rule.name}".`);
                              },
                            })
                          }
                        >
                          <Trash size={14} />
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "queue" && (
            <div className="card" data-testid="queue-panel">
              {queueError && (
                <div className="banner banner-error" style={{ marginBottom: 14 }}>
                  <span>{queueError}</span>
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm"
                    onClick={() => setQueueError(null)}
                  >
                    <X size={14} />
                  </button>
                </div>
              )}

              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  marginBottom: 16,
                  gap: 12,
                  flexWrap: "wrap",
                }}
              >
                <div>
                  <h2 style={{ fontSize: 15, fontWeight: 600 }}>
                    Batch Export Queue
                  </h2>
                  <p className="muted mono" style={{ fontSize: 12 }}>
                    {queue.paused ? "Paused" : "Active"} · {queue.maxThreads}{" "}
                    CPU threads · {queue.jobs.length} job
                    {queue.jobs.length === 1 ? "" : "s"}
                  </p>
                </div>
                <div style={{ display: "flex", gap: 10, alignItems: "center" }}>
                  <label className="muted mono" htmlFor="max-threads-slider">
                    Threads: {queue.maxThreads}
                  </label>
                  <input
                    id="max-threads-slider"
                    type="range"
                    min={1}
                    max={16}
                    value={queue.maxThreads}
                    onChange={(e) => {
                      const n = Number(e.target.value);
                      const prior = queue;
                      void ipc.setMaxThreads(n).then((snap) => {
                        setQueue({ ...snap, jobs: queue.jobs });
                        recordHistory(
                          "queue",
                          "Adjusted CPU Threads",
                          `Max CPU threads set to ${n}`,
                          prior
                        );
                      });
                    }}
                  />
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      const prior = queue;
                      void ipc.setQueuePaused(!queue.paused).then((snap) => {
                        setQueue({ ...snap, jobs: queue.jobs });
                        recordHistory(
                          "queue",
                          snap.paused ? "Paused Queue" : "Resumed Queue",
                          snap.paused
                            ? "Paused background exports"
                            : "Resumed background exports",
                          prior
                        );
                      });
                    }}
                  >
                    {queue.paused ? <Play size={14} /> : <Pause size={14} />}
                    {queue.paused ? "Resume Queue" : "Pause Queue"}
                  </button>
                </div>
              </div>

              {queue.jobs.length === 0 ? (
                <p className="muted">
                  Queue is idle. Scan a folder in Studio or configure a Watch
                  Folder to enqueue exports.
                </p>
              ) : (
                <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
                  {queue.jobs.map((job) => (
                    <div
                      key={job.id}
                      className="card"
                      style={{
                        padding: 14,
                        display: "flex",
                        flexDirection: "column",
                        gap: 8,
                      }}
                    >
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                          gap: 10,
                        }}
                      >
                        <div>
                          <strong style={{ fontSize: 13 }}>{job.label}</strong>
                          <p className="mono muted" style={{ fontSize: 11 }}>
                            {job.state} · {job.progress.stage} ·{" "}
                            {job.progress.percent.toFixed(0)}%
                            {job.progress.etaSecs !== null &&
                            job.progress.etaSecs !== undefined &&
                            job.state === "running"
                              ? ` · ETA ${job.progress.etaSecs}s`
                              : ""}
                          </p>
                        </div>

                        <div style={{ display: "flex", gap: 6 }}>
                          {job.state === "completed" && job.outputDir && (
                            <button
                              type="button"
                              className="btn btn-sm"
                              onClick={() =>
                                void ipc.revealInFinder(job.outputDir!)
                              }
                            >
                              <FolderOpen size={14} />
                              Reveal in Finder
                            </button>
                          )}
                          {job.state !== "cancelled" &&
                            job.state !== "completed" &&
                            job.state !== "failed" && (
                              <button
                                type="button"
                                className="btn btn-sm"
                                onClick={() =>
                                  setConfirmState({
                                    title: `Cancel "${job.label}"?`,
                                    description:
                                      "This will stop the queued export job.",
                                    confirmLabel: "Cancel Job",
                                    tone: "danger",
                                    onConfirm: () => {
                                      const prior = queue;
                                      setConfirmState(null);
                                      void ipc.cancelJob(job.id).then(() => {
                                        setQueue((prev) => ({
                                          ...prev,
                                          jobs: prev.jobs.map((j) =>
                                            j.id === job.id
                                              ? { ...j, state: "cancelled" }
                                              : j
                                          ),
                                        }));
                                        recordHistory(
                                          "queue",
                                          "Cancelled Export Job",
                                          `Cancelled "${job.label}"`,
                                          prior
                                        );
                                        notify(`Cancelled "${job.label}".`);
                                      });
                                    },
                                  })
                                }
                              >
                                Cancel
                              </button>
                            )}
                        </div>
                      </div>

                      {/* Monochrome progress bar */}
                      <div
                        style={{
                          height: 5,
                          borderRadius: 999,
                          background: "var(--bg-subtle)",
                          overflow: "hidden",
                        }}
                      >
                        <div
                          style={{
                            height: "100%",
                            width: `${Math.min(100, Math.max(0, job.progress.percent))}%`,
                            background:
                              job.state === "failed"
                                ? "var(--status-err)"
                                : "var(--accent-solid)",
                            transition: "width 240ms ease",
                          }}
                        />
                      </div>

                      {job.error && (
                        <p
                          style={{
                            fontSize: 12,
                            color: "var(--status-err)",
                          }}
                        >
                          {job.error}
                        </p>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "settings" && (
            <SettingsView
              settings={settings}
              onUpdateSettings={handleUpdateSettings}
              onRequestConfirm={(opts) =>
                setConfirmState({
                  ...opts,
                  onConfirm: () => {
                    setConfirmState(null);
                    opts.onConfirm();
                  },
                })
              }
              onNotify={notify}
            />
          )}
          </div>
        </section>
      </main>

      <HistoryDrawer
        open={historyOpen}
        feature={section}
        entries={currentHistory}
        onClose={() => setHistoryOpen(false)}
        onRequestRollback={handleRequestRollback}
      />

      <ConfirmModal
        open={confirmState !== null}
        title={confirmState?.title ?? ""}
        description={confirmState?.description ?? ""}
        confirmLabel={confirmState?.confirmLabel}
        tone={confirmState?.tone}
        rollbackHint={confirmState?.rollbackHint}
        onConfirm={() => confirmState?.onConfirm()}
        onCancel={() => setConfirmState(null)}
      />

      {toasts.length > 0 && (
        <div className="toast-container" aria-live="polite">
          {toasts.map((t) => (
            <div key={t.id} className="toast">
              <span>{t.text}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

export default App;
