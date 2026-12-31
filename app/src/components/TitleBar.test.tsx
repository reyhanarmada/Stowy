import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { Editor } from "../screens/Editor";
import "../testing";
import { TitleBar } from "./TitleBar";

vi.mock("../api");
beforeEach(() => {
  vi.mocked(api.goBack).mockResolvedValue();
  vi.mocked(api.scanOpen).mockResolvedValue({ items: [], incomplete: false, linked: true });
  vi.mocked(api.onCloseRequest).mockResolvedValue(() => {});
});
afterEach(cleanup);

const back = () => userEvent.click(screen.getByRole("button", { name: "Back" }));

it("kembali lewat tombol dan Alt+panah kiri", async () => {
  render(<TitleBar />);
  await back();
  await userEvent.keyboard("{Alt>}{ArrowLeft}{/Alt}");
  expect(api.goBack).toHaveBeenCalledTimes(2);
});

it("bertanya dulu bila ada draf yang belum disimpan", async () => {
  render(
    <>
      <TitleBar />
      <Editor />
    </>,
  );
  await userEvent.type(screen.getByLabelText("Workspace name"), "Riset");
  await back();
  await screen.findByText("Discard these changes?");
  expect(api.goBack).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: "Keep editing" }));
  await userEvent.clear(screen.getByLabelText("Workspace name"));
  await back();
  expect(api.goBack).toHaveBeenCalledOnce();
});
