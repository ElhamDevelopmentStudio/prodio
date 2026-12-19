import { render, screen, fireEvent, waitFor, within } from "@testing-library/react";
import { describe, it, expect, vi, beforeEach } from "vitest";
import App from "./App";
import { ipc } from "./lib/ipc";

describe("Prodio Studio", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("renders all 5 primary navigation destinations without internal version noise", async () => {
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

    // Clicking Exclude Broken opens the confirmation modal
    fireEvent.click(screen.getByRole("button", { name: "Exclude Broken" }));
    expect(screen.getByTestId("confirm-modal")).toBeInTheDocument();

    // Confirming executes the exclusion
    const confirmBtns = screen.getAllByRole("button", {
      name: "Exclude Broken",
    });
    fireEvent.click(confirmBtns[confirmBtns.length - 1]);

    await waitFor(() => {
      expect(screen.queryByTestId("preflight-drawer")).not.toBeInTheDocument();
    });

    // Open Studio History and verify rollback option is recorded
    fireEvent.click(screen.getByRole("button", { name: /History/i }));
    expect(screen.getByTestId("history-drawer")).toHaveTextContent(
      "Excluded Broken Files"
    );

    scanSpy.mockRestore();
  });

  it("supports multiple named LLM providers with strictly one active provider", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));

    await waitFor(() => {
      expect(screen.getByTestId("settings-panel")).toBeInTheDocument();
    });

    // Add a second named provider
    fireEvent.click(screen.getByRole("button", { name: "Add Provider" }));
    const addForm = within(screen.getByTestId("add-provider-form"));
    fireEvent.change(addForm.getByLabelText("Provider Name"), {
      target: { value: "Local Ollama" },
    });
    fireEvent.change(addForm.getByLabelText("Base URL"), {
      target: { value: "http://localhost:11434/v1" },
    });
    fireEvent.change(addForm.getByLabelText("Model Name"), {
      target: { value: "qwen2.5:14b" },
    });
    fireEvent.click(addForm.getByRole("button", { name: "Save Provider" }));

    // Only 1 Active badge exists
    expect(screen.getAllByTestId("active-provider-badge")).toHaveLength(1);

    // Switch active provider to Local Ollama
    fireEvent.click(screen.getByRole("button", { name: "Set Active" }));
    expect(screen.getAllByTestId("active-provider-badge")).toHaveLength(1);

    // Test Connection shows capability badges
    fireEvent.click(screen.getByRole("button", { name: "Test Connection" }));
    await waitFor(() => {
      expect(screen.getByTestId("connection-test-badge")).toHaveTextContent(
        "JSON Mode Supported"
      );
    });
  });

  it("renders Queue controls with pause/resume", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Queue" }));

    await waitFor(() => {
      expect(screen.getByTestId("queue-panel")).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Pause Queue" }));
    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: "Resume Queue" })
      ).toBeInTheDocument();
    });
  });
});
