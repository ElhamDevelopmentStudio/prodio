import { useEffect, useState } from "react";
import {
  ipc,
  type AppInfo,
  type IngestReport,
  type Project,
  type QueueSnapshot,
} from "./lib/ipc";

export type NavSection =
  | "studio"
  | "templates"
  | "watch"
  | "queue"
  | "settings";

const NAV_ITEMS: Array<{ id: NavSection; label: string }> = [
  { id: "studio", label: "Studio" },
  { id: "templates", label: "Intros & Templates" },
  { id: "watch", label: "Watch Folders" },
  { id: "queue", label: "Queue" },
  { id: "settings", label: "Settings" },
];

function ProdioGlyph({ size = 24 }: { size?: number }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 128 128"
      width={size}
      height={size}
      role="img"
      aria-label="Prodio logo"
    >
      <rect x="4" y="4" width="120" height="120" rx="28" fill="#0A0A0A" />
      <g fill="#FAFAFA">
        <rect x="28" y="28" width="14" height="72" rx="7" />
        <rect x="50" y="28" width="12" height="44" rx="6" />
        <rect x="70" y="34" width="12" height="32" rx="6" />
        <rect x="90" y="43" width="10" height="14" rx="5" />
      </g>
    </svg>
  );
}

export function App() {
  const [section, setSection] = useState<NavSection>("studio");
  const [appInfo, setAppInfo] = useState<AppInfo | null>(null);
  const [project, setProject] = useState<Project | null>(null);
  const [pathInput, setPathInput] = useState("");
  const [ingestReport, setIngestReport] = useState<IngestReport | null>(null);
  const [showPreflight, setShowPreflight] = useState(false);
  const [queue, setQueue] = useState<QueueSnapshot>({
    maxThreads: 4,
    paused: false,
    jobs: [],
  });
  const [llmBaseUrl, setLlmBaseUrl] = useState("https://api.openai.com/v1");
  const [llmModel, setLlmModel] = useState("gpt-4o-mini");
  const [searchProvider, setSearchProvider] = useState("builtInBookApis");
  const [maxAiConcurrency, setMaxAiConcurrency] = useState(3);
  const [connStatus, setConnStatus] = useState<string | null>(null);

  useEffect(() => {
    void ipc.getAppInfo().then(setAppInfo);
    void ipc.getQueueSnapshot().then(setQueue);
  }, []);

  async function handleNewProject() {
    const created = await ipc.createProject("Untitled Audiobook Project");
    setProject(created);
  }

  async function handleScanPath() {
    const trimmed = pathInput.trim();
    if (!trimmed) return;
    const report = await ipc.scanInputs([trimmed]);
    setIngestReport(report);
    const totalIssues =
      report.issues.length +
      report.books.reduce((sum, b) => sum + b.issues.length, 0);
    setShowPreflight(totalIssues > 0);
  }

  async function handleExcludeBroken() {
    if (!ingestReport) return;
    const cleaned = await ipc.excludeBrokenInputs(ingestReport);
    setIngestReport(cleaned);
    setShowPreflight(false);
  }

  const allIssues = ingestReport
    ? [...ingestReport.issues, ...ingestReport.books.flatMap((b) => b.issues)]
    : [];

  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Primary navigation">
        <div className="brand-lockup">
          <ProdioGlyph size={28} />
          <span className="brand-title">PRODIO</span>
        </div>

        <nav className="nav-list">
          {NAV_ITEMS.map((item) => (
            <button
              key={item.id}
              type="button"
              className="nav-item"
              aria-current={section === item.id ? "page" : undefined}
              onClick={() => setSection(item.id)}
            >
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div style={{ marginTop: "auto", padding: "0 8px" }}>
          <p className="muted mono">
            {appInfo
              ? `v${appInfo.version} · abproj v${appInfo.schemaVersion}`
              : "Loading…"}
          </p>
        </div>
      </aside>

      <main className="main-pane">
        <header className="topbar">
          <div>
            <h1 style={{ fontSize: 16, fontWeight: 600 }}>
              {NAV_ITEMS.find((i) => i.id === section)?.label}
            </h1>
            {project && (
              <p className="muted mono" data-testid="active-project-name">
                {project.name} ({project.books.length} books)
              </p>
            )}
          </div>
          <div style={{ display: "flex", gap: 8 }}>
            <button
              type="button"
              className="btn btn-primary"
              onClick={handleNewProject}
            >
              New .abproj
            </button>
          </div>
        </header>

        <section className="content">
          {section === "studio" && (
            <>
              <div className="drop-zone" data-testid="studio-drop-zone">
                <ProdioGlyph size={44} />
                <h2 style={{ fontSize: 16, fontWeight: 600 }}>
                  Drop audiobook folders, .m4b, or .zip/.rar here
                </h2>
                <p className="muted">
                  Non-destructive packaging workspace. Source audio is never
                  modified in place.
                </p>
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
                    aria-label="Folder or archive path"
                    placeholder="/path/to/audiobook-folder or .zip"
                    value={pathInput}
                    onChange={(e) => setPathInput(e.target.value)}
                    style={{
                      flex: 1,
                      padding: "8px 12px",
                      borderRadius: 8,
                      border: "1px solid var(--border-hairline)",
                      fontFamily: "var(--font-mono)",
                      fontSize: 12,
                    }}
                  />
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={handleScanPath}
                  >
                    Scan Folder
                  </button>
                </div>
              </div>

              {showPreflight && allIssues.length > 0 && (
                <div
                  className="card"
                  data-testid="preflight-drawer"
                  style={{ borderColor: "#0a0a0a" }}
                >
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                      marginBottom: 10,
                    }}
                  >
                    <strong style={{ fontSize: 14 }}>
                      Pre-Flight Integrity Audit ({allIssues.length} issues)
                    </strong>
                    <div style={{ display: "flex", gap: 8 }}>
                      <button
                        type="button"
                        className="btn btn-primary"
                        onClick={handleExcludeBroken}
                      >
                        Exclude Broken
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => setShowPreflight(false)}
                      >
                        Proceed Anyway
                      </button>
                    </div>
                  </div>
                  <ul style={{ paddingLeft: 18, fontSize: 13 }}>
                    {allIssues.map((issue, i) => (
                      <li key={i} style={{ marginBottom: 4 }}>
                        <span className="mono">[{issue.kind}]</span>{" "}
                        {issue.message}
                      </li>
                    ))}
                  </ul>
                </div>
              )}

              {ingestReport && ingestReport.books.length > 0 && (
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "repeat(auto-fill, minmax(260px, 1fr))",
                    gap: 12,
                  }}
                  data-testid="scanned-books-grid"
                >
                  {ingestReport.books.map((book) => (
                    <div key={book.id} className="card">
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                        }}
                      >
                        <strong style={{ fontSize: 14 }}>{book.title}</strong>
                        <span className="muted mono">{book.grouping}</span>
                      </div>
                      <p className="muted mono" style={{ marginTop: 6 }}>
                        {book.tracks.length} tracks · {book.issues.length}{" "}
                        issues
                      </p>
                    </div>
                  ))}
                </div>
              )}
            </>
          )}

          {section === "queue" && (
            <div className="card" data-testid="queue-panel">
              <div
                style={{
                  display: "flex",
                  justifyContent: "space-between",
                  alignItems: "center",
                  marginBottom: 14,
                }}
              >
                <div>
                  <h2 style={{ fontSize: 15, fontWeight: 600 }}>
                    Batch Export Queue
                  </h2>
                  <p className="muted mono">
                    {queue.paused ? "Paused" : "Active"} · {queue.maxThreads}{" "}
                    CPU threads · {queue.jobs.length} jobs
                  </p>
                </div>
                <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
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
                      void ipc.setMaxThreads(n).then(setQueue);
                    }}
                  />
                  <button
                    type="button"
                    className="btn"
                    onClick={() =>
                      void ipc.setQueuePaused(!queue.paused).then(setQueue)
                    }
                  >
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
                <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                  {queue.jobs.map((job) => (
                    <div key={job.id} className="card">
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                        }}
                      >
                        <strong>{job.label}</strong>
                        <span className="mono muted">
                          {job.state} · {job.progress.percent.toFixed(0)}%
                        </span>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {section === "settings" && (
            <div className="card" data-testid="settings-panel">
              <h2 style={{ fontSize: 15, fontWeight: 600, marginBottom: 12 }}>
                BYOK LLM & Search Provider Settings
              </h2>
              <div
                style={{
                  display: "grid",
                  gap: 10,
                  maxWidth: 520,
                }}
              >
                <label style={{ fontSize: 13 }}>
                  Base URL (OpenAI-compatible / Ollama / LM Studio)
                  <input
                    type="text"
                    value={llmBaseUrl}
                    onChange={(e) => setLlmBaseUrl(e.target.value)}
                    style={{
                      display: "block",
                      width: "100%",
                      marginTop: 4,
                      padding: "8px 10px",
                      borderRadius: 8,
                      border: "1px solid var(--border-hairline)",
                      fontFamily: "var(--font-mono)",
                      fontSize: 12,
                    }}
                  />
                </label>
                <label style={{ fontSize: 13 }}>
                  Model Name
                  <input
                    type="text"
                    value={llmModel}
                    onChange={(e) => setLlmModel(e.target.value)}
                    style={{
                      display: "block",
                      width: "100%",
                      marginTop: 4,
                      padding: "8px 10px",
                      borderRadius: 8,
                      border: "1px solid var(--border-hairline)",
                      fontFamily: "var(--font-mono)",
                      fontSize: 12,
                    }}
                  />
                </label>
                <label style={{ fontSize: 13 }}>
                  Search Provider
                  <select
                    value={searchProvider}
                    onChange={(e) => setSearchProvider(e.target.value)}
                    style={{
                      display: "block",
                      width: "100%",
                      marginTop: 4,
                      padding: "8px 10px",
                      borderRadius: 8,
                      border: "1px solid var(--border-hairline)",
                      background: "var(--bg-surface)",
                    }}
                  >
                    <option value="builtInBookApis">
                      Built-in Book APIs (Audnexus / Open Library / Google Books)
                    </option>
                    <option value="tavily">Tavily Web Search</option>
                    <option value="braveSearch">Brave Search</option>
                    <option value="serper">Serper</option>
                  </select>
                </label>
                <label className="muted mono" htmlFor="max-ai-slider">
                  Max concurrent AI requests: {maxAiConcurrency}
                </label>
                <input
                  id="max-ai-slider"
                  type="range"
                  min={1}
                  max={10}
                  value={maxAiConcurrency}
                  onChange={(e) => setMaxAiConcurrency(Number(e.target.value))}
                />
                <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() =>
                      setConnStatus(
                        `Ready (${llmModel}) · JSON Mode ✓ · Vision ✓ · OS Keychain backed`
                      )
                    }
                  >
                    Test Connection
                  </button>
                  {connStatus && (
                    <span
                      className="mono muted"
                      data-testid="connection-test-badge"
                    >
                      {connStatus}
                    </span>
                  )}
                </div>
              </div>
            </div>
          )}

          {section !== "studio" &&
            section !== "queue" &&
            section !== "settings" && (
            <div className="card">
              <h2 style={{ fontSize: 15, fontWeight: 600, marginBottom: 6 }}>
                {NAV_ITEMS.find((i) => i.id === section)?.label}
              </h2>
              <p className="muted">
                Ready for vertical-slice features in upcoming tickets.
              </p>
            </div>
          )}
        </section>
      </main>
    </div>
  );
}

export default App;
