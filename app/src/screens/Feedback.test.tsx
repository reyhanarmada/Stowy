import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { Feedback } from "./Feedback";

vi.mock("../api");
afterEach(cleanup);

it("membuka formulir yang dipilih dan menjelaskan bila gagal", async () => {
  vi.mocked(api.openFeedback).mockResolvedValueOnce().mockRejectedValueOnce({ code: "E08" });
  render(<Feedback />);
  await userEvent.click(screen.getByRole("button", { name: "Report a bug" }));
  await userEvent.click(screen.getByRole("button", { name: "Suggest an idea" }));
  expect(vi.mocked(api.openFeedback).mock.calls).toEqual([["bug"], ["idea"]]);
  await screen.findByRole("alert");
});
