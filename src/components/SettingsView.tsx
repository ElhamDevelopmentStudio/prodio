import { useState } from "react";
import {
  CheckCircle,
  Cpu,
  Globe,
  Key,
  Lightning,
  PencilSimple,
  Plus,
  SlidersHorizontal,
  Trash,
  WarningCircle,
  X,
} from "@phosphor-icons/react";
import { ipc } from "../lib/ipc";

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

  // Modal state for adding or editing a provider (no extra sidebar!)
  const [modalMode, setModalMode] = useState<"closed" | "add" | "edit">("closed");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [draftName, setDraftName] = useState("");
  const [draftPreset, setDraftPreset] = useState("OpenAI");
  const [draftBaseUrl, setDraftBaseUrl] = useState("https://api.openai.com/v1");
  const [draftModel, setDraftModel] = useState("gpt-4o-mini");
  const [draftApiKey, setDraftApiKey] = useState("");
  const [draftKeyStored, setDraftKeyStored] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [isSavingKey, setIsSavingKey] = useState(false);

  const [testingId, setTestingId] = useState<string | null>(null);

  function openAddModal() {
    setModalMode("add");
    setEditingId(null);
    setDraftName("");
    setDraftPreset("OpenAI");
    setDraftBaseUrl("https://api.openai.com/v1");
    setDraftModel("gpt-4o-mini");
    setDraftApiKey("");
    setDraftKeyStored(false);
    setFormError(null);
  }

  function openEditModal(prov: NamedLlmProvider) {
    setModalMode("edit");
    setEditingId(prov.id);
    setDraftName(prov.name);
    setDraftPreset(prov.presetName);
    setDraftBaseUrl(prov.baseUrl);
    setDraftModel(prov.modelName);
    setDraftApiKey("");
    setDraftKeyStored(prov.apiKeyStored);
    setFormError(null);
  }

  function applyPreset(presetLabel: string) {
    setDraftPreset(presetLabel);
    const found = PROVIDER_PRESETS.find((p) => p.label === presetLabel);
    if (found) {
      setDraftBaseUrl(found.baseUrl);
      setDraftModel(found.model);
      if (modalMode === "add" && !draftName.trim() && presetLabel !== "Custom") {
        setDraftName(presetLabel);
      }
    }
  }

  async function handleSaveProviderModal() {
    const trimmedName = draftName.trim();
    const trimmedUrl = draftBaseUrl.trim();
    const trimmedModel = draftModel.trim();

    if (!trimmedName) {
      setFormError("Please enter a name for this provider.");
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

    setIsSavingKey(true);
    setFormError(null);

    try {
      const targetId =
        modalMode === "edit" && editingId
          ? editingId
          : `prov-${crypto.randomUUID()}`;

      let keyStored = draftKeyStored;
      if (draftApiKey.trim().length > 0) {
        await ipc.saveProviderApiKey(targetId, draftApiKey.trim());
        keyStored = true;
      }

      if (modalMode === "add") {
        const created: NamedLlmProvider = {
          id: targetId,
          name: trimmedName,
          presetName: draftPreset,
          baseUrl: trimmedUrl,
          modelName: trimmedModel,
          apiKeyStored: keyStored,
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
        onNotify(`Provider "${created.name}" saved.`);
      } else if (modalMode === "edit" && editingId) {
        const nextProviders = settings.providers.map((p) =>
          p.id === editingId
            ? {
                ...p,
                name: trimmedName,
                presetName: draftPreset,
                baseUrl: trimmedUrl,
                modelName: trimmedModel,
                apiKeyStored: keyStored,
              }
            : p
        );
        onUpdateSettings(
          { ...settings, providers: nextProviders },
          "Updated LLM Provider",
          `Updated "${trimmedName}" (${trimmedModel})`,
          true
        );
        onNotify(`Updated "${trimmedName}".`);
      }

      setModalMode("closed");
    } catch (err) {
      setFormError(
        err instanceof Error
          ? err.message
          : "Failed to save API key to OS Keychain."
      );
    } finally {
      setIsSavingKey(false);
    }
  }

  function handleRemoveApiKey(providerId: string, providerName: string) {
    onRequestConfirm({
      title: `Remove API key for "${providerName}"?`,
      description:
        "This permanently removes the stored secret from your OS Keychain (macOS Keychain / Windows Credential Manager / Linux Secret Service). You can add a new key anytime.",
      confirmLabel: "Remove Key",
      tone: "danger",
      onConfirm: () => {
        void ipc
          .deleteProviderApiKey(providerId)
          .then(() => {
            const nextProviders = settings.providers.map((p) =>
              p.id === providerId ? { ...p, apiKeyStored: false } : p
            );
            onUpdateSettings(
              { ...settings, providers: nextProviders },
              "Removed Keychain API Key",
              `Removed API key for "${providerName}" from OS Keychain`,
              false
            );
            setDraftKeyStored(false);
            onNotify(`Removed API key for "${providerName}" from OS Keychain.`);
          })
          .catch((err) => {
            onNotify(
              err instanceof Error ? err.message : "Could not remove key."
            );
          });
      },
    });
  }

  function handleSetActive(provider: NamedLlmProvider) {
    if (settings.activeProviderId === provider.id) return;
    onUpdateSettings(
      { ...settings, activeProviderId: provider.id },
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
        "This removes the provider and deletes any API key stored for it in your OS Keychain. If it is active, another provider will become active automatically.",
      confirmLabel: "Delete Provider",
      tone: "danger",
      rollbackHint:
        "Provider configuration can be restored from Settings History (API key must be re-entered if deleted from Keychain).",
      onConfirm: () => {
        void ipc.deleteProviderApiKey(provider.id).catch(() => {});
        const remaining = settings.providers.filter((p) => p.id !== provider.id);
        const nextActive =
          settings.activeProviderId === provider.id
            ? remaining[0]?.id ?? null
            : settings.activeProviderId;
        onUpdateSettings(
          { ...settings, providers: remaining, activeProviderId: nextActive },
          "Deleted LLM Provider",
          `Removed "${provider.name}"`,
          true
        );
        onNotify(`Deleted provider "${provider.name}".`);
      },
    });
  }

  async function handleTestConnection(provider: NamedLlmProvider) {
    setTestingId(provider.id);
    try {
      const report = await ipc.testProviderConnection({
        providerId: provider.id,
        presetName: provider.presetName,
        baseUrl: provider.baseUrl,
        modelName: provider.modelName,
      });
      const result = {
        ok: report.reachable,
        latencyMs: report.latencyMs,
        jsonMode: report.supportsStructuredOutputs,
        vision: report.supportsVision,
        error: report.error ?? undefined,
      };
      const nextProviders = settings.providers.map((p) =>
        p.id === provider.id ? { ...p, lastTest: result } : p
      );
      onUpdateSettings(
        { ...settings, providers: nextProviders },
        "Tested AI Connection",
        result.ok
          ? `"${provider.name}" responded in ${result.latencyMs}ms`
          : `"${provider.name}" failed: ${result.error ?? "Unreachable"}`,
        false
      );
    } catch (err) {
      const message =
        err instanceof Error ? err.message : "Connection test failed";
      const nextProviders = settings.providers.map((p) =>
        p.id === provider.id
          ? {
              ...p,
              lastTest: {
                ok: false,
                latencyMs: 0,
                jsonMode: false,
                vision: false,
                error: message,
              },
            }
          : p
      );
      onUpdateSettings(
        { ...settings, providers: nextProviders },
        "Tested AI Connection",
        `"${provider.name}" failed: ${message}`,
        false
      );
    } finally {
      setTestingId(null);
    }
  }

  return (
    <div
      style={{ display: "flex", flexDirection: "column", gap: 22 }}
      data-testid="settings-panel"
    >
      {/* Clean Horizontal Segmented Tabs — ZERO Nested Sidebars */}
      <div className="segmented-tabs" role="tablist" aria-label="Settings sections">
        <button
          type="button"
          role="tab"
          className="segmented-tab"
          aria-selected={subTab === "providers"}
          onClick={() => setSubTab("providers")}
        >
          <Cpu size={15} />
          AI Providers
        </button>
        <button
          type="button"
          role="tab"
          className="segmented-tab"
          aria-selected={subTab === "search"}
          onClick={() => setSubTab("search")}
        >
          <Globe size={15} />
          Search & Guardrails
        </button>
        <button
          type="button"
          role="tab"
          className="segmented-tab"
          aria-selected={subTab === "audio"}
          onClick={() => setSubTab("audio")}
        >
          <SlidersHorizontal size={15} />
          Audio & Defaults
        </button>
      </div>

      {/* TAB 1: AI PROVIDERS (Single Clean Column) */}
      {subTab === "providers" && (
        <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              gap: 12,
            }}
          >
            <div>
              <h2 style={{ fontSize: 15, fontWeight: 600 }}>AI Providers</h2>
              <p className="muted">
                Add multiple named providers. Exactly one provider is active at
                a time; API keys are stored natively in your OS Keychain.
              </p>
            </div>
            <button
              type="button"
              className="btn btn-primary"
              onClick={openAddModal}
            >
              <Plus size={15} weight="bold" />
              Add Provider
            </button>
          </div>

          {settings.providers.length === 0 ? (
            <div
              className="card"
              style={{ textAlign: "center", padding: "36px 20px" }}
            >
              <p className="muted" style={{ marginBottom: 14 }}>
                No AI providers configured yet. Add an OpenAI-compatible or
                local provider to enable AI book research and cover scoring.
              </p>
              <button
                type="button"
                className="btn btn-primary"
                onClick={openAddModal}
              >
                <Plus size={15} />
                Add Your First Provider
              </button>
            </div>
          ) : (
            <div className="list-surface" data-testid="provider-list">
              {settings.providers.map((prov) => {
                const isActive = settings.activeProviderId === prov.id;
                const isTesting = testingId === prov.id;
                return (
                  <div key={prov.id} className="list-row" style={{ alignItems: "flex-start" }}>
                    <div style={{ display: "flex", flexDirection: "column", gap: 6, minWidth: 0 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                        <strong style={{ fontSize: 14 }}>{prov.name}</strong>
                        {isActive && (
                          <span
                            className="pill pill-active"
                            data-testid="active-provider-badge"
                          >
                            <CheckCircle size={12} weight="fill" />
                            Active
                          </span>
                        )}
                        <span className="pill">
                          <Key size={11} />
                          {prov.apiKeyStored ? "Keychain Key Saved" : "No API Key"}
                        </span>
                      </div>

                      <div className="mono muted" style={{ fontSize: 12 }}>
                        {prov.modelName} · {prov.baseUrl}
                      </div>

                      {isTesting && (
                        <div
                          className="skeleton"
                          style={{ width: 210, height: 22, marginTop: 2 }}
                          aria-label="Testing connection"
                        />
                      )}

                      {!isTesting && prov.lastTest && (
                        <div
                          style={{ display: "flex", gap: 6, flexWrap: "wrap", marginTop: 2 }}
                          data-testid="connection-test-badge"
                        >
                          {prov.lastTest.ok ? (
                            <>
                              <span className="pill pill-active mono">
                                {prov.lastTest.latencyMs}ms
                              </span>
                              <span className="pill">
                                JSON Mode {prov.lastTest.jsonMode ? "Supported" : "Unavailable"}
                              </span>
                              <span className="pill">
                                Vision {prov.lastTest.vision ? "Supported" : "Unavailable"}
                              </span>
                            </>
                          ) : (
                            <span className="pill pill-error">
                              <WarningCircle size={12} />
                              {prov.lastTest.error}
                            </span>
                          )}
                        </div>
                      )}
                    </div>

                    <div style={{ display: "flex", gap: 6, flexShrink: 0, alignItems: "center" }}>
                      {!isActive && (
                        <button
                          type="button"
                          className="btn btn-primary btn-sm"
                          onClick={() => handleSetActive(prov)}
                        >
                          Set Active
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn btn-sm"
                        disabled={isTesting}
                        onClick={() => void handleTestConnection(prov)}
                      >
                        <Lightning size={14} />
                        {isTesting ? "Testing..." : "Test"}
                      </button>
                      <button
                        type="button"
                        className="btn btn-sm"
                        aria-label={`Edit ${prov.name}`}
                        onClick={() => openEditModal(prov)}
                      >
                        <PencilSimple size={14} />
                        Edit
                      </button>
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        aria-label={`Delete ${prov.name}`}
                        onClick={() => handleDeleteProvider(prov)}
                      >
                        <Trash size={14} />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      )}

      {/* TAB 2: SEARCH & GUARDRAILS */}
      {subTab === "search" && (
        <div className="list-surface">
          <div className="list-row">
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

          <div className="list-row">
            <div>
              <div className="field-label">Max Concurrent AI Requests</div>
              <div className="field-hint">
                Prevents rate limits during batch research runs.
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

      {/* TAB 3: AUDIO & DEFAULTS */}
      {subTab === "audio" && (
        <div className="list-surface">
          <div className="list-row">
            <div>
              <div className="field-label">ACX Loudness Target</div>
              <div className="field-hint">
                Default loudness ceiling for batch normalization.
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

          <div className="list-row">
            <div>
              <div className="field-label">Prefer Lossless Pass-Through</div>
              <div className="field-hint">
                Use instant stream copy whenever audio DSP is untouched.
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
                  e.target.checked
                    ? "Enabled lossless fast-path"
                    : "Disabled lossless fast-path",
                  true
                )
              }
            />
          </div>

          <div className="list-row">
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
                    "This resets your provider list, search tool, and audio preferences.",
                  confirmLabel: "Reset Settings",
                  tone: "danger",
                  rollbackHint:
                    "A snapshot is saved in Settings History so you can roll back.",
                  onConfirm: () => {
                    onUpdateSettings(
                      DEFAULT_SETTINGS,
                      "Reset Settings to Defaults",
                      "Restored factory settings",
                      true
                    );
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

      {/* ADD / EDIT PROVIDER MODAL (with OS Keychain Save & Remove) */}
      {modalMode !== "closed" && (
        <div
          className="modal-backdrop"
          role="dialog"
          aria-modal="true"
          aria-label={modalMode === "add" ? "Add LLM Provider" : "Edit LLM Provider"}
          data-testid="provider-modal"
          onClick={(e) => {
            if (e.target === e.currentTarget) setModalMode("closed");
          }}
        >
          <div className="modal-card">
            <div
              style={{
                display: "flex",
                justifyContent: "space-between",
                alignItems: "center",
              }}
            >
              <h3 style={{ fontSize: 15, fontWeight: 600 }}>
                {modalMode === "add" ? "Add LLM Provider" : "Edit LLM Provider"}
              </h3>
              <button
                type="button"
                className="btn btn-ghost btn-sm"
                aria-label="Close modal"
                onClick={() => setModalMode("closed")}
              >
                <X size={16} />
              </button>
            </div>

            {formError && (
              <div className="banner banner-error">
                <span>{formError}</span>
              </div>
            )}

            <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
              <div className="field">
                <label className="field-label" htmlFor="prov-name">
                  Provider Name
                </label>
                <input
                  id="prov-name"
                  className="input"
                  placeholder="e.g. Work OpenAI, Local Ollama"
                  value={draftName}
                  onChange={(e) => setDraftName(e.target.value)}
                />
              </div>

              <div className="field">
                <label className="field-label" htmlFor="prov-preset">
                  Quick Preset
                </label>
                <select
                  id="prov-preset"
                  className="select"
                  value={draftPreset}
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
                <label className="field-label" htmlFor="prov-url">
                  Base URL
                </label>
                <input
                  id="prov-url"
                  className="input mono"
                  placeholder="https://api.openai.com/v1"
                  value={draftBaseUrl}
                  onChange={(e) => setDraftBaseUrl(e.target.value)}
                />
              </div>

              <div className="field">
                <label className="field-label" htmlFor="prov-model">
                  Model Name
                </label>
                <input
                  id="prov-model"
                  className="input mono"
                  placeholder="gpt-4o-mini"
                  value={draftModel}
                  onChange={(e) => setDraftModel(e.target.value)}
                />
              </div>

              <div className="field">
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                  }}
                >
                  <label className="field-label" htmlFor="prov-key">
                    API Key (OS Keychain)
                  </label>
                  {modalMode === "edit" && editingId && draftKeyStored && (
                    <button
                      type="button"
                      className="btn btn-ghost btn-sm"
                      style={{ color: "var(--status-err)" }}
                      onClick={() => handleRemoveApiKey(editingId, draftName)}
                    >
                      Remove Stored Key
                    </button>
                  )}
                </div>
                <input
                  id="prov-key"
                  type="password"
                  className="input mono"
                  placeholder={
                    draftKeyStored
                      ? "Stored in OS Keychain — paste new key to replace"
                      : "sk-... (optional for local Ollama / LM Studio)"
                  }
                  value={draftApiKey}
                  onChange={(e) => setDraftApiKey(e.target.value)}
                />
                <span className="field-hint">
                  Encrypted in macOS Keychain, Windows Credential Manager, or
                  Linux Secret Service. Never saved in plaintext JSON.
                </span>
              </div>
            </div>

            <div
              style={{
                display: "flex",
                justifyContent: "flex-end",
                gap: 8,
                marginTop: 4,
              }}
            >
              <button
                type="button"
                className="btn"
                onClick={() => setModalMode("closed")}
              >
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={isSavingKey}
                onClick={() => void handleSaveProviderModal()}
              >
                {isSavingKey ? "Saving..." : "Save Provider"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
