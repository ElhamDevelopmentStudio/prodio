export type FeatureScope =
  | "studio"
  | "templates"
  | "watch"
  | "queue"
  | "settings";

export interface HistoryEntry {
  id: string;
  feature: FeatureScope;
  action: string;
  detail: string;
  timestamp: string;
  canRollback: boolean;
  /** Serialized prior state snapshot for one-click rollback */
  snapshot?: unknown;
}

const STORAGE_KEY = "prodio.history.v1";
const MAX_ENTRIES_PER_FEATURE = 30;

export function loadHistory(): Record<FeatureScope, HistoryEntry[]> {
  const empty: Record<FeatureScope, HistoryEntry[]> = {
    studio: [],
    templates: [],
    watch: [],
    queue: [],
    settings: [],
  };
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return empty;
    const parsed = JSON.parse(raw) as Partial<Record<FeatureScope, HistoryEntry[]>>;
    return { ...empty, ...parsed };
  } catch {
    return empty;
  }
}

export function saveHistory(history: Record<FeatureScope, HistoryEntry[]>): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(history));
  } catch {
    // Ignore storage quota errors gracefully
  }
}

export function appendHistoryEntry(
  prev: Record<FeatureScope, HistoryEntry[]>,
  feature: FeatureScope,
  action: string,
  detail: string,
  snapshot?: unknown
): Record<FeatureScope, HistoryEntry[]> {
  const entry: HistoryEntry = {
    id: crypto.randomUUID(),
    feature,
    action,
    detail,
    timestamp: new Date().toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    }),
    canRollback: snapshot !== undefined,
    snapshot,
  };
  const nextList = [entry, ...(prev[feature] ?? [])].slice(
    0,
    MAX_ENTRIES_PER_FEATURE
  );
  const next = { ...prev, [feature]: nextList };
  saveHistory(next);
  return next;
}
