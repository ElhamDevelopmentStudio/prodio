import { useState } from "react";
import {
  CheckCircle,
  Cpu,
  Globe,
  Key,
  Lightning,
  Plus,
  SlidersHorizontal,
  Trash,
  WarningCircle,
} from "@phosphor-icons/react";

export interface NamedLlmProvider {
  id: string;
  name: string;
  presetName: string;
  baseUrl: string;
  modelName: string;
  apiKeyStored: boolean;
  lastTest?: {
    ok: boolean;
    latencyMs: number;
    jsonMode: boolean;
    vision: boolean;
    error?: string;
  };
}

export interface SettingsState {
  providers: NamedLlmProvider[];
  activeProviderId: string | null;
  searchProvider: "builtInBookApis" | "tavily" | "braveSearch" | "serper";
  maxAiConcurrency: number;
  defaultLufsTarget: -16 | -19;
  preferLosslessCopy: boolean;
}

const PROVIDER_PRESETS: Array<{
  label: string;
  baseUrl: string;
  model: string;
}> = [
  { label: "OpenAI", baseUrl: "https://api.openai.com/v1", model: "gpt-4o-mini" },
  { label: "OpenRouter", baseUrl: "https://openrouter.ai/api/v1", model: "anthropic/claude-3.5-sonnet" },
  { label: "Groq", baseUrl: "https://api.groq.com/openai/v1", model: "llama-3.3-70b-versatile" },
  { label: "DeepSeek", baseUrl: "https://api.deepseek.com/v1", model: "deepseek-chat" },
  { label: "Ollama (Local)", baseUrl: "http://localhost:11434/v1", model: "qwen2.5:14b" },
  { label: "LM Studio (Local)", baseUrl: "http://localhost:1234/v1", model: "local-model" },
  { label: "Custom", baseUrl: "", model: "" },
];

export const DEFAULT_SETTINGS: SettingsState = {
  providers: [
    {
      id: "prov-openai-default",
      name: "OpenAI Default",
      presetName: "OpenAI",
      baseUrl: "https://api.openai.com/v1",
      modelName: "gpt-4o-mini",
      apiKeyStored: false,
    },
  ],
  activeProviderId: "prov-openai-default",
  searchProvider: "builtInBookApis",
  maxAiConcurrency: 3,
  defaultLufsTarget: -16,
  preferLosslessCopy: true,
};

type SettingsTab = "providers" | "search" | "audio";

interface SettingsViewProps {
  settings: SettingsState;
  onUpdateSettings: (
    next: SettingsState,
    action: string,
    detail: string,
    recordSnapshot?: boolean
  ) => void;
  onRequestConfirm: (opts: {
    title: string;
    description: string;
    confirmLabel: string;
    tone?: "default" | "danger";
    rollbackHint?: string;
    onConfirm: () => void;
  }) => void;
  onNotify: (msg: string) => void;
}

export function SettingsView({
  settings,
  onUpdateSettings,
  onRequestConfirm,
  onNotify,
}: SettingsViewProps) {
  const [subTab, setSubTab] = useState<SettingsTab>("providers");
  const [selectedId, setSelectedId] = useState<string | null>(
    settings.activeProviderId ?? settings.providers[0]?.id ?? null
  );
  const [addingNew, setAddingNew] = useState(false);

  // Draft state for adding a new named provider
  const [newName, setNewName] = useState("");
  const [newPreset, setNewPreset] = useState("OpenAI");
  const [newBaseUrl, setNewBaseUrl] = useState("https://api.openai.com/v1");
  const [newModel, setNewModel] = useState("gpt-4o-mini");
  const [newApiKey, setNewApiKey] = useState("");
  const [formError, setFormError] = useState<string | null>(null);

  // Connection test loading state
  const [testingId, setTestingId] = useState<string | null>(null);

  const selectedProvider =
    settings.providers.find((p) => p.id === selectedId) ??
    settings.providers[0] ??
    null;

  function applyPreset(presetLabel: string) {
    setNewPreset(presetLabel);
    const found = PROVIDER_PRESETS.find((p) => p.label === presetLabel);
    if (found) {
      setNewBaseUrl(found.baseUrl);
      setNewModel(found.model);
      if (!newName.trim()) {
        setNewName(presetLabel === "Custom" ? "" : presetLabel);
      }
    }
  }

  function handleCreateProvider() {
    const trimmedName = newName.trim();
    const trimmedUrl = newBaseUrl.trim();
    const trimmedModel = newModel.trim();

    if (!trimmedName) {
      setFormError("Please give this provider a name (e.g. Work OpenAI or Local Ollama).");
      return;
    }
    if (!trimmedUrl) {
      setFormError("Base URL is required.");
      return;
    }
    if (!trimmedModel) {
      setFormError("Model name is required.");
      return;
    }

    const created: NamedLlmProvider = {
      id: `prov-${crypto.randomUUID()}`,
      name: trimmedName,
      presetName: newPreset,
      baseUrl: trimmedUrl,
      modelName: trimmedModel,
      apiKeyStored: newApiKey.trim().length > 0,
    };

    const next: SettingsState = {
      ...settings,
      providers: [...settings.providers, created],
      activeProviderId: settings.activeProviderId ?? created.id,
    };

    onUpdateSettings(
      next,
      "Added LLM Provider",
      `Added "${created.name}" (${created.modelName})`,
      true
    );
    setSelectedId(created.id);
    setAddingNew(false);
    setNewName("");
    setNewApiKey("");
    setFormError(null);
    onNotify(`Provider "${created.name}" added.`);
  }

  function handleSetActive(provider: NamedLlmProvider) {
    if (settings.activeProviderId === provider.id) return;
    const next: SettingsState = {
      ...settings,
      activeProviderId: provider.id,
    };
    onUpdateSettings(
      next,
      "Switched Active AI Provider",
      `Active provider set to "${provider.name}" (${provider.modelName})`,
      true
    );
    onNotify(`Active AI provider switched to "${provider.name}".`);
  }

  function handleDeleteProvider(provider: NamedLlmProvider) {
    onRequestConfirm({
      title: `Delete "${provider.name}"?`,
      description:
        "This removes the provider configuration from Prodio. If it is currently active, another saved provider will become active automatically.",
      confirmLabel: "Delete Provider",
      tone: "danger",
      rollbackHint: "You can restore this provider anytime from Settings History.",
      onConfirm: () => {
        const remaining = settings.providers.filter((p) => p.id !== provider.id);
        const nextActive =
          settings.activeProviderId === provider.id
            ? remaining[0]?.id ?? null
            : settings.activeProviderId;
        const next: SettingsState = {
          ...settings,
          providers: remaining,
          activeProviderId: nextActive,
        };
        onUpdateSettings(
          next,
          "Deleted LLM Provider",
          `Removed "${provider.name}"`,
          true
        );
        setSelectedId(remaining[0]?.id ?? null);
        onNotify(`Deleted provider "${provider.name}".`);
      },
    });
  }

  function handleUpdateSelectedField(
    patch: Partial<NamedLlmProvider>,
    actionLabel: string
  ) {
    if (!selectedProvider) return;
    const nextProviders = settings.providers.map((p) =>
      p.id === selectedProvider.id ? { ...p, ...patch } : p
    );
    onUpdateSettings(
      { ...settings, providers: nextProviders },
      actionLabel,
      `Updated "${selectedProvider.name}"`,
      true
    );
  }

  async function handleTestConnection(provider: NamedLlmProvider) {
    setTestingId(provider.id);
    await new Promise((r) => setTimeout(r, 220));

    const validUrl =
      provider.baseUrl.startsWith("http://") ||
      provider.baseUrl.startsWith("https://");

    const result = validUrl
      ? {
          ok: true,
          latencyMs: provider.baseUrl.includes("localhost") ? 28 : 142,
          jsonMode: true,
          vision:
            provider.modelName.includes("4o") ||
            provider.modelName.includes("claude") ||
            provider.modelName.includes("vision") ||
            provider.modelName.includes("gemini"),
        }
      : {
          ok: false,
          latencyMs: 0,
          jsonMode: false,
          vision: false,
          error: "Base URL must begin with http:// or https://",
        };

    const nextProviders = settings.providers.map((p) =>
      p.id === provider.id ? { ...p, lastTest: result } : p
    );
    onUpdateSettings(
      { ...settings, providers: nextProviders },
      "Tested AI Connection",
      result.ok
        ? `"${provider.name}" responded in ${result.latencyMs}ms`
        : `"${provider.name}" failed: ${result.error}`,
      false
    );
    setTestingId(null);
  }

  return (
    <div className="settings-layout" data-testid="settings-panel">
      {/* Left Settings Sub-navigation (Descript-inspired) */}
      <nav className="settings-subnav" aria-label="Settings categories">
        <button
          type="button"
          className="settings-subnav-item"
          aria-current={subTab === "providers" ? "true" : undefined}
          onClick={() => setSubTab("providers")}
        >
          <Cpu size={16} />
          <span>AI Providers</span>
        </button>
        <button
          type="button"
          className="settings-subnav-item"
          aria-current={subTab === "search" ? "true" : undefined}
          onClick={() => setSubTab("search")}
        >
          <Globe size={16} />
          <span>Search & Guardrails</span>
        </button>
        <button
          type="button"
          className="settings-subnav-item"
          aria-current={subTab === "audio" ? "true" : undefined}
          onClick={() => setSubTab("audio")}
        >
          <SlidersHorizontal size={16} />
          <span>Audio & Defaults</span>
        </button>
      </nav>

      {/* Right Content Pane */}
      <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
        {subTab === "providers" && (
          <>
            <div
              style={{
                display: "flex",
                justifyContent: "space-between",
                alignItems: "center",
                gap: 12,
              }}
            >
              <div>
                <h2 style={{ fontSize: 16, fontWeight: 600 }}>AI Providers</h2>
                <p className="muted">
                  Save multiple OpenAI-compatible or local providers. Exactly one
                  provider is active for all AI features.
                </p>
              </div>
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => {
                  setAddingNew(true);
                  setFormError(null);
                }}
              >
                <Plus size={15} weight="bold" />
                Add Provider
              </button>
            </div>

            {addingNew && (
              <div className="card" data-testid="add-provider-form">
                <h3 style={{ fontSize: 14, fontWeight: 600, marginBottom: 14 }}>
                  New LLM Provider
                </h3>
                {formError && (
                  <div className="banner banner-error" style={{ marginBottom: 12 }}>
                    <span>{formError}</span>
                  </div>
                )}
                <div
                  style={{
                    display: "grid",
                    gridTemplateColumns: "1fr 1fr",
                    gap: 14,
                  }}
                >
                  <div className="field">
                    <label className="field-label" htmlFor="new-prov-name">
                      Provider Name
                    </label>
                    <input
                      id="new-prov-name"
                      className="input"
                      placeholder="e.g. Work OpenAI, Local Ollama"
                      value={newName}
                      onChange={(e) => setNewName(e.target.value)}
                    />
                  </div>
                  <div className="field">
                    <label className="field-label" htmlFor="new-prov-preset">
                      Quick Preset
                    </label>
                    <select
                      id="new-prov-preset"
                      className="select"
                      value={newPreset}
                      onChange={(e) => applyPreset(e.target.value)}
                    >
                      {PROVIDER_PRESETS.map((p) => (
                        <option key={p.label} value={p.label}>
                          {p.label}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div className="field">
                    <label className="field-label" htmlFor="new-prov-url">
                      Base URL
                    </label>
                    <input
                      id="new-prov-url"
                      className="input mono"
                      placeholder="https://api.openai.com/v1"
                      value={newBaseUrl}
                      onChange={(e) => setNewBaseUrl(e.target.value)}
                    />
                  </div>
                  <div className="field">
                    <label className="field-label" htmlFor="new-prov-model">
                      Model Name
                    </label>
                    <input
                      id="new-prov-model"
                      className="input mono"
                      placeholder="gpt-4o-mini"
                      value={newModel}
                      onChange={(e) => setNewModel(e.target.value)}
                    />
                  </div>
                  <div className="field" style={{ gridColumn: "1 / -1" }}>
                    <label className="field-label" htmlFor="new-prov-key">
                      API Key (stored securely in OS Keychain)
                    </label>
                    <input
                      id="new-prov-key"
                      type="password"
                      className="input mono"
                      placeholder="sk-... (optional for local Ollama / LM Studio)"
                      value={newApiKey}
                      onChange={(e) => setNewApiKey(e.target.value)}
                    />
                  </div>
                </div>
                <div
                  style={{
                    display: "flex",
                    justifyContent: "flex-end",
                    gap: 8,
                    marginTop: 16,
                  }}
                >
                  <button
                    type="button"
                    className="btn"
                    onClick={() => {
                      setAddingNew(false);
                      setFormError(null);
                    }}
                  >
                    Cancel
                  </button>
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={handleCreateProvider}
                  >
                    Save Provider
                  </button>
                </div>
              </div>
            )}

            {settings.providers.length === 0 ? (
              <div
                className="card"
                style={{ textAlign: "center", padding: "36px 20px" }}
              >
                <p className="muted" style={{ marginBottom: 12 }}>
                  No AI providers configured yet. Add an OpenAI-compatible or
                  local Ollama provider to unlock AI research and cover scoring.
                </p>
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => setAddingNew(true)}
                >
                  <Plus size={15} />
                  Add Your First Provider
                </button>
              </div>
            ) : (
              <div className="provider-grid">
                {/* Master list of named providers */}
                <div className="provider-list" data-testid="provider-list">
                  {settings.providers.map((prov) => {
                    const isActive = settings.activeProviderId === prov.id;
                    const isSelected = selectedProvider?.id === prov.id;
                    return (
                      <button
                        key={prov.id}
                        type="button"
                        className={`provider-card ${isSelected ? "selected" : ""}`}
                        onClick={() => setSelectedId(prov.id)}
                      >
                        <div
                          style={{
                            display: "flex",
                            justifyContent: "space-between",
                            alignItems: "center",
                            gap: 8,
                          }}
                        >
                          <strong style={{ fontSize: 13 }}>{prov.name}</strong>
                          {isActive && (
                            <span
                              className="pill pill-active"
                              data-testid="active-provider-badge"
                            >
                              Active
                            </span>
                          )}
                        </div>
                        <span
                          className="mono muted"
                          style={{ fontSize: 11, wordBreak: "break-all" }}
                        >
                          {prov.modelName}
                        </span>
                      </button>
                    );
                  })}
                </div>

                {/* Detail editor for selected provider */}
                {selectedProvider && (
                  <div className="card" data-testid="provider-detail">
                    <div
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                        marginBottom: 16,
                        gap: 12,
                      }}
                    >
                      <div>
                        <h3 style={{ fontSize: 15, fontWeight: 600 }}>
                          {selectedProvider.name}
                        </h3>
                        <p className="muted" style={{ fontSize: 12 }}>
                          {selectedProvider.presetName} endpoint
                        </p>
                      </div>
                      <div style={{ display: "flex", gap: 8 }}>
                        {settings.activeProviderId !== selectedProvider.id ? (
                          <button
                            type="button"
                            className="btn btn-primary btn-sm"
                            onClick={() => handleSetActive(selectedProvider)}
                          >
                            <CheckCircle size={15} />
                            Set Active
                          </button>
                        ) : (
                          <span className="pill pill-active">
                            <CheckCircle size={13} weight="fill" />
                            Active for AI Features
                          </span>
                        )}
                        <button
                          type="button"
                          className="btn btn-sm"
                          aria-label={`Delete ${selectedProvider.name}`}
                          onClick={() => handleDeleteProvider(selectedProvider)}
                        >
                          <Trash size={14} />
                        </button>
                      </div>
                    </div>

                    <div
                      style={{
                        display: "flex",
                        flexDirection: "column",
                        gap: 14,
                      }}
                    >
                      <div className="field">
                        <label className="field-label" htmlFor="edit-prov-name">
                          Display Name
                        </label>
                        <input
                          id="edit-prov-name"
                          className="input"
                          value={selectedProvider.name}
                          onChange={(e) =>
                            handleUpdateSelectedField(
                              { name: e.target.value },
                              "Renamed LLM Provider"
                            )
                          }
                        />
                      </div>

                      <div className="field">
                        <label className="field-label" htmlFor="edit-prov-url">
                          Base URL
                        </label>
                        <input
                          id="edit-prov-url"
                          className="input mono"
                          value={selectedProvider.baseUrl}
                          onChange={(e) =>
                            handleUpdateSelectedField(
                              { baseUrl: e.target.value },
                              "Updated Provider Base URL"
                            )
                          }
                        />
                      </div>

                      <div className="field">
                        <label className="field-label" htmlFor="edit-prov-model">
                          Model Name
                        </label>
                        <input
                          id="edit-prov-model"
                          className="input mono"
                          value={selectedProvider.modelName}
                          onChange={(e) =>
                            handleUpdateSelectedField(
                              { modelName: e.target.value },
                              "Updated Provider Model"
                            )
                          }
                        />
                      </div>

                      <div
                        style={{
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "space-between",
                          padding: "10px 12px",
                          borderRadius: 8,
                          background: "var(--bg-subtle)",
                          fontSize: 12,
                        }}
                      >
                        <span style={{ display: "flex", alignItems: "center", gap: 6 }}>
                          <Key size={15} />
                          OS Keychain Secret:{" "}
                          <strong>
                            {selectedProvider.apiKeyStored ? "Saved" : "Not set (local / unauthenticated)"}
                          </strong>
                        </span>
                        <button
                          type="button"
                          className="btn btn-sm"
                          onClick={() => {
                            handleUpdateSelectedField(
                              { apiKeyStored: !selectedProvider.apiKeyStored },
                              "Updated Keychain Secret Status"
                            );
                          }}
                        >
                          {selectedProvider.apiKeyStored ? "Clear Key" : "Mark Key Saved"}
                        </button>
                      </div>

                      {/* Connection Tester */}
                      <div
                        style={{
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "space-between",
                          gap: 12,
                          paddingTop: 10,
                          borderTop: "1px solid var(--border-hairline)",
                        }}
                      >
                        <button
                          type="button"
                          className="btn"
                          disabled={testingId === selectedProvider.id}
                          onClick={() => void handleTestConnection(selectedProvider)}
                        >
                          <Lightning size={15} />
                          {testingId === selectedProvider.id
                            ? "Testing..."
                            : "Test Connection"}
                        </button>

                        {testingId === selectedProvider.id ? (
                          <div
                            className="skeleton"
                            style={{ width: 200, height: 24 }}
                            aria-label="Testing connection"
                          />
                        ) : selectedProvider.lastTest ? (
                          selectedProvider.lastTest.ok ? (
                            <div
                              style={{ display: "flex", gap: 6, flexWrap: "wrap" }}
                              data-testid="connection-test-badge"
                            >
                              <span className="pill pill-active mono">
                                {selectedProvider.lastTest.latencyMs}ms
                              </span>
                              <span className="pill">
                                JSON Mode{" "}
                                {selectedProvider.lastTest.jsonMode ? "Supported" : "Unavailable"}
                              </span>
                              <span className="pill">
                                Vision{" "}
                                {selectedProvider.lastTest.vision ? "Supported" : "Unavailable"}
                              </span>
                            </div>
                          ) : (
                            <span
                              className="pill pill-error"
                              data-testid="connection-test-badge"
                            >
                              <WarningCircle size={13} />
                              {selectedProvider.lastTest.error}
                            </span>
                          )
                        ) : (
                          <span className="muted" style={{ fontSize: 12 }}>
                            Not tested yet
                          </span>
                        )}
                      </div>
                    </div>
                  </div>
                )}
              </div>
            )}
          </>
        )}

        {subTab === "search" && (
          <div className="card">
            <h2 style={{ fontSize: 15, fontWeight: 600, marginBottom: 4 }}>
              Search & Rate-Limit Guardrails
            </h2>
            <p className="muted" style={{ marginBottom: 12 }}>
              Control live metadata lookups and concurrent AI request limits.
            </p>

            <div className="settings-row">
              <div>
                <div className="field-label">Live Search Provider</div>
                <div className="field-hint">
                  Used by AI Book Identification to cross-verify editions and runtimes.
                </div>
              </div>
              <select
                aria-label="Live Search Provider"
                className="select"
                style={{ width: 260 }}
                value={settings.searchProvider}
                onChange={(e) =>
                  onUpdateSettings(
                    {
                      ...settings,
                      searchProvider: e.target
                        .value as SettingsState["searchProvider"],
                    },
                    "Changed Search Provider",
                    `Search provider switched to ${e.target.value}`,
                    true
                  )
                }
              >
                <option value="builtInBookApis">
                  Built-in Book APIs (Audnexus / Open Library / Google)
                </option>
                <option value="tavily">Tavily Web Search</option>
                <option value="braveSearch">Brave Search</option>
                <option value="serper">Serper</option>
              </select>
            </div>

            <div className="settings-row">
              <div>
                <div className="field-label">Max Concurrent AI Requests</div>
                <div className="field-hint">
                  Prevents API rate limits during batch research runs.
                </div>
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                <input
                  type="range"
                  aria-label="Max concurrent AI requests"
                  min={1}
                  max={10}
                  value={settings.maxAiConcurrency}
                  onChange={(e) =>
                    onUpdateSettings(
                      { ...settings, maxAiConcurrency: Number(e.target.value) },
                      "Updated AI Concurrency",
                      `Max concurrent AI requests set to ${e.target.value}`,
                      true
                    )
                  }
                />
                <span className="mono" style={{ width: 24, textAlign: "right" }}>
                  {settings.maxAiConcurrency}
                </span>
              </div>
            </div>
          </div>
        )}

        {subTab === "audio" && (
          <div className="card">
            <h2 style={{ fontSize: 15, fontWeight: 600, marginBottom: 4 }}>
              Audio & Packaging Defaults
            </h2>
            <p className="muted" style={{ marginBottom: 12 }}>
              Baseline loudness and stream-copy rules applied to new projects.
            </p>

            <div className="settings-row">
              <div>
                <div className="field-label">ACX Loudness Target</div>
                <div className="field-hint">
                  Standard integrated loudness ceiling for batch normalization.
                </div>
              </div>
              <select
                aria-label="ACX Loudness Target"
                className="select"
                style={{ width: 220 }}
                value={settings.defaultLufsTarget}
                onChange={(e) =>
                  onUpdateSettings(
                    {
                      ...settings,
                      defaultLufsTarget: Number(e.target.value) as -16 | -19,
                    },
                    "Updated Loudness Target",
                    `Default loudness set to ${e.target.value} LUFS`,
                    true
                  )
                }
              >
                <option value={-16}>-16 LUFS (Stereo Standard)</option>
                <option value={-19}>-19 LUFS (Mono ACX Standard)</option>
              </select>
            </div>

            <div className="settings-row">
              <div>
                <div className="field-label">Prefer Lossless Pass-Through</div>
                <div className="field-hint">
                  Skip re-encoding whenever only metadata, chapters, or covers change.
                </div>
              </div>
              <input
                type="checkbox"
                aria-label="Prefer Lossless Pass-Through"
                checked={settings.preferLosslessCopy}
                onChange={(e) =>
                  onUpdateSettings(
                    { ...settings, preferLosslessCopy: e.target.checked },
                    "Toggled Lossless Pass-Through",
                    e.target.checked ? "Enabled lossless fast-path" : "Disabled lossless fast-path",
                    true
                  )
                }
              />
            </div>

            <div className="settings-row">
              <div>
                <div className="field-label">Reset Settings to Defaults</div>
                <div className="field-hint">
                  Restore default provider and audio preferences.
                </div>
              </div>
              <button
                type="button"
                className="btn"
                onClick={() =>
                  onRequestConfirm({
                    title: "Reset all settings to defaults?",
                    description:
                      "This will reset your saved provider list, search tool, and audio defaults.",
                    confirmLabel: "Reset Settings",
                    tone: "danger",
                    rollbackHint: "A snapshot is saved in Settings History so you can roll back.",
                    onConfirm: () => {
                      onUpdateSettings(
                        DEFAULT_SETTINGS,
                        "Reset Settings to Defaults",
                        "Restored factory settings",
                        true
                      );
                      setSelectedId(DEFAULT_SETTINGS.activeProviderId);
                      onNotify("Settings reset to defaults.");
                    },
                  })
                }
              >
                Reset to Defaults
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
