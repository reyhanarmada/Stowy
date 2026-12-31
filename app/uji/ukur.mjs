// Mengukur aplikasi rilis dari luar, tanpa kode ukur di dalam aplikasi.
//   node uji/ukur.mjs latensi [jumlah=50]             panel muncul berulang; jangan mengetik
//   node uji/ukur.mjs memori [tenang=120] [sampel=600]  detik; panel tidak dibuka
// Shortcut harus Ctrl+Alt+F12 (atur di Pengaturan). Tutup Stowy yang sedang berjalan lebih dulu.
import { spawn, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const [part, a, b] = process.argv.slice(2);
const exe = fileURLToPath(new URL("../../target/release/stowy.exe", import.meta.url));
const sleep = (s) => new Promise((r) => setTimeout(r, s * 1000));
const percentile = (list, q) => [...list].sort((x, y) => x - y)[Math.ceil(q * list.length) - 1];

function powershell(script) {
  const run = spawnSync("powershell", ["-NoProfile", "-Command", script], { encoding: "utf8", maxBuffer: 1e8 });
  if (run.status) throw new Error(run.stderr);
  return run.stdout.trim();
}

async function inPanel(expression) {
  const list = () => fetch("http://127.0.0.1:9223/json");
  // Sambungan yang lama menganggur bisa sudah diputus, jadi coba sekali lagi.
  const pages = await (await list().catch(list)).json();
  const ws = new WebSocket(pages.find((p) => p.url.includes("screen=panel")).webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  const reply = new Promise((r) => (ws.onmessage = (m) => r(JSON.parse(m.data))));
  ws.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, returnByValue: true, awaitPromise: true } }));
  const { result } = await reply;
  ws.close();
  return result.result.value;
}

const env = { ...process.env };
if (part === "latensi") env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9223";
const PRESS = `Add-Type -Namespace W -Name K -MemberDefinition '[DllImport("user32.dll")] public static extern void keybd_event(byte v, byte s, uint f, UIntPtr e);'
  function Press { foreach ($k in 17,18,123) { [W.K]::keybd_event($k,0,0,[UIntPtr]::Zero) }; foreach ($k in 123,18,17) { [W.K]::keybd_event($k,0,2,[UIntPtr]::Zero) } }`;
const app = spawn(exe, { env, stdio: "ignore" });
try {
  // Panel tampil saat aplikasi dibuka. Tutup dulu.
  await sleep(4);
  powershell(`${PRESS}; Press`);
  if (part === "latensi") {
    const count = Number(a ?? 50);
    await sleep(1);
    // Siap berarti jendela fokus, kolom cari aktif, dan dua frame sudah digambar.
    await inPanel(`window.siap = []; addEventListener("focus", () => requestAnimationFrame(() => requestAnimationFrame(() => {
      if (document.activeElement?.tagName === "INPUT") siap.push(Date.now()); })))`);
    // Tekan untuk membuka, catat waktunya, lalu tekan lagi untuk menutup.
    const pressed = powershell(`${PRESS}
      foreach ($i in 1..${count}) { [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); Press; Start-Sleep -Milliseconds 600; Press; Start-Sleep -Milliseconds 500 }`)
      .split(/\s+/).map(Number);
    const ready = await inPanel("siap");
    const times = pressed.flatMap((t) => ready.find((r) => r >= t && r < t + 600) - t || []);
    console.log(`${times.length} dari ${count} terukur: median ${percentile(times, 0.5)} ms, p95 ${percentile(times, 0.95)} ms, maks ${Math.max(...times)} ms`);
  } else {
    const [settle, samples] = [Number(a ?? 120), Number(b ?? 600)];
    await sleep(settle);
    const rows = powershell(`function Tree($all, $id) { $id; $all | Where-Object ParentProcessId -eq $id | ForEach-Object { Tree $all $_.ProcessId } }
      $ids = @(Tree (Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId) ${app.pid})
      function Cpu { (Get-Process -Id $ids -ErrorAction SilentlyContinue | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum }
      $cpu = Cpu; $clock = [Diagnostics.Stopwatch]::StartNew()
      while ($clock.Elapsed.TotalSeconds -lt ${samples}) { Start-Sleep 1
        [string](Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property IDProcess,WorkingSetPrivate | Where-Object { $ids -contains $_.IDProcess } | Measure-Object WorkingSetPrivate -Sum).Sum }
      "cpu " + [string][int](1e6 * ((Cpu) - $cpu) / $clock.Elapsed.TotalMilliseconds / [Environment]::ProcessorCount) + " " + $ids.Count
      "komit " + [string](Get-Process -Id $ids -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum`).split(/\r?\n/);
    const mib = rows.filter((r) => /^\d+$/.test(r)).map((r) => r / 2 ** 20);
    const [, cpu, processes] = rows.find((r) => r.startsWith("cpu")).split(" ");
    const commit = rows.find((r) => r.startsWith("komit")).split(" ")[1] / 2 ** 20;
    console.log(`${processes} proses, ${mib.length} sampel: rata-rata ${(mib.reduce((x, y) => x + y) / mib.length).toFixed(1)} MiB (${Math.min(...mib).toFixed(1)}-${Math.max(...mib).toFixed(1)}), komit ${commit.toFixed(0)} MiB, CPU ${(cpu / 1e4).toFixed(3)}%`);
  }
} finally {
  app.kill();
}
