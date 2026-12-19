import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { describe, it, expect, vi } from "vitest";
import App from "./App";
import { ipc } from "./lib/ipc";

describe("Prodio Studio", () => {
  it("renders all 5 primary navigation destinations and Studio drop zone", async () => {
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
  });

  it("creates a new non-destructive .abproj project from the top bar", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "New .abproj" }));

    await waitFor(() => {
      expect(screen.getByTestId("active-project-name")).toHaveTextContent(
        "Untitled Audiobook Project (0 books)"
      );
    });
  });

  it("scans a folder, shows Pre-Flight Integrity Drawer on issues, and excludes broken files", async () => {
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
    fireEvent.click(screen.getByRole("button", { name: "Scan Folder" }));

    await waitFor(() => {
      expect(screen.getByTestId("preflight-drawer")).toBeInTheDocument();
      expect(screen.getByTestId("scanned-books-grid")).toHaveTextContent(
        "Dune"
      );
    });

    fireEvent.click(screen.getByRole("button", { name: "Exclude Broken" }));
    await waitFor(() => {
      expect(screen.queryByTestId("preflight-drawer")).not.toBeInTheDocument();
    });

    scanSpy.mockRestore();
  });

  it("renders Queue controls with pause/resume and CPU thread slider", async () => {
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

  it("renders BYOK Settings and displays Test Connection capability badges", async () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));

    await waitFor(() => {
      expect(screen.getByTestId("settings-panel")).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Test Connection" }));
    expect(screen.getByTestId("connection-test-badge")).toHaveTextContent(
      "JSON Mode ✓ · Vision ✓"
    );
  });
});
