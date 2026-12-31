import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import * as api from "../api";
import { BrowserTabs } from "./BrowserTabs";

vi.mock("../api");

const chrome = (more: Partial<api.Chrome> = {}): api.Chrome => ({
  enabled: false,
  outdated: false,
  browsers: [],
  folder: "C:\\Stowy\\extension",
  ...more,
});

beforeEach(() => {
  vi.mocked(api.getChrome).mockResolvedValue(chrome());
  vi.mocked(api.setChrome).mockResolvedValue();
});
afterEach(cleanup);

const click = (name: string | RegExp) => userEvent.click(screen.getByRole("button", { name }));
const opened = async () => {
  render(<BrowserTabs />);
  await screen.findByRole("button", { name: /Connect browser|Disconnect/ });
};

it("menghubungkan browser dan menunjukkan folder ekstensinya", async () => {
  await opened();
  expect(screen.queryByText("C:\\Stowy\\extension")).toBeNull();
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true }));
  await click("Connect browser");
  expect(api.setChrome).toHaveBeenLastCalledWith(true);
  await screen.findByText("C:\\Stowy\\extension");
  expect(screen.getByText(/Waiting for the Stowy extension/)).toBeTruthy();
});

it("menampilkan browser yang tersambung dan bisa memutuskannya", async () => {
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true, browsers: ["Helium"] }));
  await opened();
  await screen.findByText("Connected: Helium");
  await click("Disconnect");
  expect(api.setChrome).toHaveBeenLastCalledWith(false);
});

it("menjelaskan versi ekstensi yang tidak cocok dan sambungan yang gagal", async () => {
  vi.mocked(api.getChrome).mockResolvedValue(chrome({ enabled: true, outdated: true }));
  vi.mocked(api.setChrome).mockRejectedValue({ code: "CHROME_FAILED" });
  await opened();
  await screen.findByText(/are on different versions/);
  await click("Disconnect");
  await screen.findByText(/The browser connection couldn't be set up/);
});
