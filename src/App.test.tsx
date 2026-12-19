import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { describe, it, expect } from "vitest";
import App from "./App";

describe("Prodio Walking Skeleton", () => {
  it("renders all 5 primary navigation destinations and Studio drop zone", async () => {
    render(<App />);

    expect(screen.getByRole("button", { name: "Studio" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Intros & Templates" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Watch Folders" })).toBeInTheDocument();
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
});
