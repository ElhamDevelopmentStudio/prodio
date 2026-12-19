import { ArrowCounterClockwise, ClockCounterClockwise, X } from "@phosphor-icons/react";
import type { FeatureScope, HistoryEntry } from "../lib/history";

const SCOPE_LABELS: Record<FeatureScope, string> = {
  studio: "Studio",
  templates: "Intros & Templates",
  watch: "Watch Folders",
  queue: "Queue",
  settings: "Settings",
};

interface HistoryDrawerProps {
  open: boolean;
  feature: FeatureScope;
  entries: HistoryEntry[];
  onClose: () => void;
  onRequestRollback: (entry: HistoryEntry) => void;
}

export function HistoryDrawer({
  open,
  feature,
  entries,
  onClose,
  onRequestRollback,
}: HistoryDrawerProps) {
  if (!open) return null;

  return (
    <div
      className="drawer-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={`${SCOPE_LABELS[feature]} History`}
      data-testid="history-drawer"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <aside className="drawer-panel">
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <ClockCounterClockwise size={18} />
            <h2 style={{ fontSize: 15, fontWeight: 600 }}>
              {SCOPE_LABELS[feature]} History
            </h2>
          </div>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            aria-label="Close history"
            onClick={onClose}
          >
            <X size={16} />
          </button>
        </div>

        <p className="muted" style={{ fontSize: 12 }}>
          Recent actions in {SCOPE_LABELS[feature]}. Entries with a snapshot can
          be rolled back cleanly.
        </p>

        {entries.length === 0 ? (
          <div
            className="card"
            style={{ textAlign: "center", padding: "32px 16px" }}
          >
            <p className="muted">No actions recorded yet in this section.</p>
          </div>
        ) : (
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            {entries.map((entry) => (
              <div
                key={entry.id}
                className="card"
                style={{ padding: 14, display: "flex", flexDirection: "column", gap: 6 }}
              >
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    gap: 8,
                  }}
                >
                  <strong style={{ fontSize: 13 }}>{entry.action}</strong>
                  <span className="mono muted" style={{ fontSize: 11 }}>
                    {entry.timestamp}
                  </span>
                </div>
                <p className="muted" style={{ fontSize: 12 }}>
                  {entry.detail}
                </p>
                {entry.canRollback && (
                  <div style={{ marginTop: 4 }}>
                    <button
                      type="button"
                      className="btn btn-sm"
                      onClick={() => onRequestRollback(entry)}
                    >
                      <ArrowCounterClockwise size={14} />
                      Rollback to Before This
                    </button>
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </aside>
    </div>
  );
}
