import { render, screen, fireEvent, waitFor, within } from "@testing-library/react";
import { describe, it, expect, vi, beforeEach } from "vitest";
import App from "./App";
import { ipc } from "./lib/ipc";

describe("Prodio Studio", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("renders all 5 primary navigation destinations with clean empty sidebar bottom", async () => {
    render(<App />);

    expect(screen.getByRole("button", { name: "Studio" })).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Intros & Templates" })
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Watch Folders" })
    ).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Queue" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Settings" })).toBeInTheDocument();
    expect(screen.getByTestId("studio-drop-zone")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Choose Folder" })
    ).toBeInTheDocument();
    expect(screen.queryByText(/abproj v1/i)).not.toBeInTheDocument();
    expect(screen.queryByText("OpenAI Default")).not.toBeInTheDocument();
  });

  it("creates a new non-destructive project from the top bar", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "New Project" }));

    await waitFor(() => {
      expect(screen.getByTestId("active-project-name")).toHaveTextContent(
        "Untitled Audiobook Project (0 books)"
      );
    });
  });

  it("requires confirmation before excluding broken files and supports rollback via History", async () => {
    const scanSpy = vi.spyOn(ipc, "scanInputs").mockResolvedValueOnce({
      grouping: "singleBook",
      issues: [],
      books: [
        {
          id: "b1",
          title: "Dune",
          grouping: "singleBook",
          tracks: [
            {
              path: "/books/Dune/Chapter 1.wav",
              title: "Chapter 1",
              sizeBytes: 2048,
              durationMs: 60000,
            },
          ],
          issues: [
            {
              kind: "zeroByteFile",
              path: "/books/Dune/Chapter 2.wav",
              message: "Zero-byte audio file",
              isFatal: true,
            },
          ],
        },
      ],
    });

    render(<App />);
    fireEvent.change(screen.getByLabelText("Folder or archive path"), {
      target: { value: "/books/Dune" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Scan Path" }));

    await waitFor(() => {
      expect(screen.getByTestId("preflight-drawer")).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Exclude Broken" }));
    expect(screen.getByTestId("confirm-modal")).toBeInTheDocument();

    const confirmBtns = screen.getAllByRole("button", {
      name: "Exclude Broken",
    });
    fireEvent.click(confirmBtns[confirmBtns.length - 1]);

    await waitFor(() => {
      expect(screen.queryByTestId("preflight-drawer")).not.toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: /History/i }));
    expect(screen.getByTestId("history-drawer")).toHaveTextContent(
      "Excluded Broken Files"
    );

    scanSpy.mockRestore();
  });

  it("supports multiple named LLM providers in a single column, OS Keychain save/remove, and strictly one active provider", async () => {
    const saveKeySpy = vi.spyOn(ipc, "saveProviderApiKey").mockResolvedValue();
    const deleteKeySpy = vi
      .spyOn(ipc, "deleteProviderApiKey")
      .mockResolvedValue();

    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));

    await waitFor(() => {
      expect(screen.getByTestId("settings-panel")).toBeInTheDocument();
    });

    // Open Add Provider modal
    fireEvent.click(screen.getByRole("button", { name: "Add Provider" }));
    const modal = within(screen.getByTestId("provider-modal"));
    fireEvent.change(modal.getByLabelText("Provider Name"), {
      target: { value: "Work OpenRouter" },
    });
    fireEvent.change(modal.getByLabelText("Base URL"), {
      target: { value: "https://openrouter.ai/api/v1" },
    });
    fireEvent.change(modal.getByLabelText("Model Name"), {
      target: { value: "anthropic/claude-3.5-sonnet" },
    });
    fireEvent.change(modal.getByLabelText("API Key (OS Keychain)"), {
      target: { value: "sk-or-secret-key" },
    });
    fireEvent.click(modal.getByRole("button", { name: "Save Provider" }));

    await waitFor(() => {
      expect(saveKeySpy).toHaveBeenCalledWith(
        expect.any(String),
        "sk-or-secret-key"
      );
      expect(screen.getByText("Work OpenRouter")).toBeInTheDocument();
    });

    // Strictly one Active badge exists
    expect(screen.getAllByTestId("active-provider-badge")).toHaveLength(1);

    // Switch active provider to Work OpenRouter
    fireEvent.click(screen.getByRole("button", { name: "Set Active" }));
    expect(screen.getAllByTestId("active-provider-badge")).toHaveLength(1);

    // Open Edit modal for Work OpenRouter and remove its stored Keychain key
    fireEvent.click(
      screen.getByRole("button", { name: "Edit Work OpenRouter" })
    );
    const editModal = within(screen.getByTestId("provider-modal"));
    fireEvent.click(
      editModal.getByRole("button", { name: "Remove Stored Key" })
    );
    expect(screen.getByTestId("confirm-modal")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Remove Key" }));

    await waitFor(() => {
      expect(deleteKeySpy).toHaveBeenCalled();
    });

    saveKeySpy.mockRestore();
    deleteKeySpy.mockRestore();
  });

  it("renders Queue controls with pause/resume, live progress bar, ETA, and Reveal in Finder", async () => {
    const queueSpy = vi.spyOn(ipc, "getQueueSnapshot").mockResolvedValue({
      maxThreads: 4,
      paused: false,
      jobs: [
        {
          id: "job-running",
          label: "Dune — M4b",
          state: "running",
          progress: {
            stage: "Encoding M4B",
            percent: 62.5,
            outTimeMs: 60000,
            etaSecs: 14,
          },
          error: null,
          outputDir: "/tmp/out/dune",
        },
        {
          id: "job-done",
          label: "Foundation — M4b",
          state: "completed",
          progress: {
            stage: "Done",
            percent: 100,
            outTimeMs: 120000,
            etaSecs: 0,
          },
          error: null,
          outputDir: "/tmp/out/foundation",
        },
      ],
    });
    const revealSpy = vi.spyOn(ipc, "revealInFinder").mockResolvedValue(undefined);

    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Queue" }));

    await waitFor(() => {
      expect(screen.getByTestId("queue-panel")).toBeInTheDocument();
      expect(screen.getByText("Dune — M4b")).toBeInTheDocument();
      expect(screen.getByText(/63%/)).toBeInTheDocument();
      expect(screen.getByText(/ETA 14s/)).toBeInTheDocument();
      expect(screen.getByRole("button", { name: /Reveal in Finder/i })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: /Reveal in Finder/i }));
    await waitFor(() => {
      expect(revealSpy).toHaveBeenCalledWith("/tmp/out/foundation");
    });

    fireEvent.click(screen.getByRole("button", { name: "Pause Queue" }));
    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: "Resume Queue" })
      ).toBeInTheDocument();
    });

    queueSpy.mockRestore();
    revealSpy.mockRestore();
  });

  it("opens a scanned book in the 5-tab Book Inspector and navigates back to Studio", async () => {
    render(<App />);
    fireEvent.change(screen.getByLabelText("Folder or archive path"), {
      target: { value: "/books/Dune" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Scan Path" }));

    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Open Inspector" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Open Inspector" }));
    expect(screen.getByTestId("book-inspector")).toBeInTheDocument();
    expect(screen.getByTestId("inspector-tab-tracks")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("tab", { name: /Chapters & Timeline/i }));
    await waitFor(() => {
      expect(screen.getByTestId("inspector-tab-chapters")).toBeInTheDocument();
      expect(screen.getByTestId("waveform-canvas")).toBeInTheDocument();
    });

    // Split a chapter at the waveform cursor and merge it back
    fireEvent.click(screen.getByRole("button", { name: /Split at Cursor/i }));
    await waitFor(() => {
      expect(screen.getByLabelText("Chapter 2 title")).toBeInTheDocument();
    });
    fireEvent.click(screen.getByRole("button", { name: /Merge/i }));
    await waitFor(() => {
      expect(screen.queryByLabelText("Chapter 2 title")).not.toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("tab", { name: /Metadata & AI/i }));
    expect(screen.getByTestId("inspector-tab-metadata")).toBeInTheDocument();

    // Run AI Research Book and confirm side-by-side diff table + selective apply
    fireEvent.click(screen.getByRole("button", { name: /AI Research Book/i }));
    await waitFor(() => {
      expect(screen.getByTestId("ai-diff-panel")).toBeInTheDocument();
    });
    fireEvent.click(screen.getByRole("button", { name: /Apply Selected/i }));
    await waitFor(() => {
      expect(screen.getByLabelText("Author")).toHaveValue("Frank Herbert");
    });

    fireEvent.click(screen.getByRole("button", { name: "Back to Studio" }));
    expect(screen.getByTestId("studio-drop-zone")).toBeInTheDocument();
  });
});
