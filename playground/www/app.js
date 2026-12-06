import init, { Doc, formats } from "./pkg/dedup_playground.js";

const LABELS = {
  json: "JSON (serde_json)",
  msgpack: "MessagePack",
  "json+gzip-6": "JSON+gzip-6",
  "json+brotli-11": "JSON+Brotli-11",
  "json+zstd-3": "JSON+zstd-3",
  "json+zstd-19": "JSON+zstd-19",
  "dedup-l4": "deDUP L4",
};
const DEDUP = "dedup-l4";
const MIN_RUNS = 3;
const MAX_RUNS = 25;
const BUDGET_MS = 300;
const BATCH_MS = 5;
const MAX_BATCH = 1 << 20;

const $ = (id) => document.getElementById(id);
const compareBtn = $("compare");
const fileInput = $("file");
const textarea = $("json");
const statusLine = $("status");
const results = $("results");
const rows = $("rows");
const download = $("download");
const sampleButtons = [...document.querySelectorAll(".sample")];
const controls = [compareBtn, fileInput, ...sampleButtons];

// The Doc of the last comparison; freed when the next one starts.
let doc = null;
let downloadUrl = null;

function setStatus(text) {
  statusLine.textContent = text;
}

function errorText(e) {
  return e instanceof Error ? e.message : String(e);
}

function setBusy(busy) {
  for (const control of controls) control.disabled = busy;
}

function label(id) {
  return LABELS[id] ?? id;
}

function formatMs(ms) {
  if (ms < 1) return `${(ms * 1000).toPrecision(3)} µs`;
  return ms < 10 ? `${ms.toFixed(2)} ms` : `${ms.toFixed(1)} ms`;
}

function yieldToBrowser() {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = sorted.length >> 1;
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

// Time of k consecutive calls of fn, in ms.
function batchMs(fn, k) {
  const t0 = performance.now();
  for (let i = 0; i < k; i++) fn();
  return performance.now() - t0;
}

// Batch size k: doubled until one batch takes at least BATCH_MS, so that the clock resolution does not matter.
function calibrate(fn) {
  let k = 1;
  while (batchMs(fn, k) < BATCH_MS && k < MAX_BATCH) k *= 2;
  return k;
}

// Each sample is the mean time of a batch of k calls. Runs until BUDGET_MS have passed (at least MIN_RUNS samples)
// or MAX_RUNS samples are done; returns the median sample.
function medianMs(fn) {
  const k = calibrate(fn);
  const samples = [];
  const start = performance.now();
  for (;;) {
    samples.push(batchMs(fn, k) / k);
    const elapsed = performance.now() - start;
    if (samples.length >= MAX_RUNS || (samples.length >= MIN_RUNS && elapsed >= BUDGET_MS)) break;
  }
  return median(samples);
}

function measure(id) {
  const data = doc.encode(id);
  const verified = doc.verify(id, data);
  const encodeMs = medianMs(() => doc.encode(id));
  const decodeMs = medianMs(() => doc.decode(id, data));
  return { id, data, bytes: data.length, verified, encodeMs, decodeMs };
}

function clearResults() {
  results.hidden = true;
  rows.replaceChildren();
  download.hidden = true;
  if (downloadUrl) {
    URL.revokeObjectURL(downloadUrl);
    downloadUrl = null;
  }
}

function cell(text) {
  const td = document.createElement("td");
  td.textContent = text;
  return td;
}

function rowFor(m, jsonBytes, maxBytes) {
  const tr = document.createElement("tr");
  if (m.id === DEDUP) tr.className = "dedup";

  const bar = document.createElement("td");
  bar.className = "bar-cell";
  const track = document.createElement("div");
  track.className = "track";
  const fill = document.createElement("div");
  fill.className = "fill";
  fill.style.width = `${(m.bytes / maxBytes) * 100}%`;
  track.append(fill);
  bar.append(track);

  const verify = cell(m.verified ? "✓" : "✗");
  verify.setAttribute("aria-label", m.verified ? "verified" : "mismatch");

  tr.append(
    cell(label(m.id)),
    cell(m.bytes.toLocaleString("en-US")),
    cell(`${((m.bytes / jsonBytes) * 100).toFixed(1)}%`),
    bar,
    cell(formatMs(m.encodeMs)),
    cell(formatMs(m.decodeMs)),
    verify,
  );
  return tr;
}

function showResults(measured) {
  const jsonBytes = doc.jsonBytes;
  const maxBytes = Math.max(...measured.map((m) => m.bytes));
  rows.replaceChildren(...measured.map((m) => rowFor(m, jsonBytes, maxBytes)));

  const l4 = measured.find((m) => m.id === DEDUP);
  if (l4) {
    downloadUrl = URL.createObjectURL(new Blob([l4.data], { type: "application/octet-stream" }));
    download.href = downloadUrl;
    download.hidden = false;
  }
  results.hidden = false;
}

async function compare(text) {
  clearResults();
  if (doc) {
    doc.free();
    doc = null;
  }
  doc = new Doc(text);

  const measured = [];
  for (const id of formats()) {
    setStatus(`Measuring ${label(id)}…`);
    await yieldToBrowser();
    measured.push(measure(id));
  }
  showResults(measured);
  setStatus("Done.");
}

// Runs a task with the controls disabled; any error goes to the status line and hides the table.
async function busy(task) {
  setBusy(true);
  try {
    await task();
  } catch (e) {
    clearResults();
    setStatus(errorText(e));
  } finally {
    setBusy(false);
  }
}

compareBtn.addEventListener("click", () => busy(() => compare(textarea.value)));

fileInput.addEventListener("change", () =>
  busy(async () => {
    const file = fileInput.files[0];
    if (!file) return;
    const text = await file.text();
    fileInput.value = "";
    textarea.value = text;
    await compare(text);
  }),
);

for (const button of sampleButtons) {
  button.addEventListener("click", () =>
    busy(async () => {
      setStatus(`Loading ${button.textContent}…`);
      const res = await fetch(button.dataset.src);
      if (!res.ok) throw new Error(`Could not load ${button.textContent}: HTTP ${res.status}`);
      const text = await res.text();
      textarea.value = text;
      await compare(text);
    }),
  );
}

setBusy(true);
setStatus("Loading…");
try {
  await init();
  setBusy(false);
  setStatus("");
  // Start with a comparison on the first sample, so the page shows results on arrival.
  if (!textarea.value) sampleButtons[0].click();
} catch (e) {
  setStatus(`Could not load the WebAssembly module: ${errorText(e)}`);
}
