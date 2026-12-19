import { useEffect, useState } from "react";
import { ipc, type AppInfo, type Project } from "./lib/ipc";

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

  useEffect(() => {
    void ipc.getAppInfo().then(setAppInfo);
  }, []);

  async function handleNewProject() {
    const created = await ipc.createProject("Untitled Audiobook Project");
    setProject(created);
  }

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
            {appInfo ? `v${appInfo.version} · abproj v${appInfo.schemaVersion}` : "Loading…"}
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
            <button type="button" className="btn btn-primary" onClick={handleNewProject}>
              New .abproj
            </button>
          </div>
        </header>

        <section className="content">
          {section === "studio" && (
            <div className="drop-zone" data-testid="studio-drop-zone">
              <ProdioGlyph size={44} />
              <h2 style={{ fontSize: 16, fontWeight: 600 }}>
                Drop audiobook folders, .m4b, or .zip/.rar here
              </h2>
              <p className="muted">
                Non-destructive packaging workspace. Source audio is never modified in place.
              </p>
            </div>
          )}

          {section !== "studio" && (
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
