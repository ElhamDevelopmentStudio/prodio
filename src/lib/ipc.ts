import { invoke } from "@tauri-apps/api/core";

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

function isTauriRuntime(): boolean {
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
    return invoke<Project>("load_project", { path });
  },
};
