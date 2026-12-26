import init, { run_diff } from "./pkg/cli_diff.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const oldEl = document.getElementById("oldText");
const newEl = document.getElementById("newText");
const flagU = document.getElementById("flagU");
const diffBadge = document.getElementById("diffBadge");
const mAdd = document.getElementById("mAdd");
const mDel = document.getElementById("mDel");
const mEq = document.getElementById("mEq");
let ready = false;

const PRESETS = {
  code: { old: "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n", new: "pub fn add(a: i32, b: i32) -> i32 {\n    a.saturating_add(b)\n}\n" },
  same: { old: "alpha\nbeta\ngamma\n", new: "alpha\nbeta\ngamma\n" },
  config: { old: "host = 127.0.0.1\nport = 8080\ndebug = true\n", new: "host = 0.0.0.0\nport = 8080\ndebug = false\ntls = true\n" },
};

function run() {
  if (!ready) return;
  const res = JSON.parse(run_diff(oldEl.value, newEl.value, flagU.checked));
  diffBadge.textContent = res.changed ? "Exit 1 (Diff)" : "Exit 0 (Same)";
  mAdd.textContent = String(res.added);
  mDel.textContent = String(res.deleted);
  mEq.textContent = String(res.equal);
  terminalEl.textContent = res.output;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    oldEl.value = p.old;
    newEl.value = p.new;
    run();
  });
}
oldEl.addEventListener("input", run);
newEl.addEventListener("input", run);
flagU.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
