#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const catalogPath = path.join(here, "catalog.json");
const outDir = path.join(here, "out");

const REQUIRED_EXPORTS = [
  "memory",
  "wg_init",
  "wg_frame",
  "wg_fb",
  "wg_w",
  "wg_h",
  "wg_resize",
  "wg_mouse",
  "wg_key",
  "wg_drawn",
  "wg_option",
  "wg_lang",
  "wg_over",
  "wg_won",
  "wg_stat",
  "wg_reached",
  "wg_cleared",
  "wg_level_score",
  "wg_score",
  "wg_state",
  "wg_state_size",
  "wg_state_loaded",
  "wg_wheel",
  "wg_pinch",
  "wg_dpr",
  "wg_best",
];

const BOARD_EXPORTS = [
  "wg_a11y_grid",
  "wg_a11y_arrows",
  "wg_a11y_cursor",
  "wg_a11y_focus",
  "wg_a11y_rect",
  "wg_a11y_box",
  "wg_a11y_rev",
  "wg_a11y_buf",
  "wg_a11y_text",
  "wg_a11y_act",
];

async function verifyGame(entry) {
  const wasmPath = path.join(outDir, entry.id, `${entry.id}.wasm`);
  if (!fs.existsSync(wasmPath)) {
    throw new Error(`Missing Wasm binary: ${wasmPath}`);
  }
  const bytes = fs.readFileSync(wasmPath);
  const mod = await WebAssembly.compile(bytes);
  const imports = WebAssembly.Module.imports(mod);
  for (const imp of imports) {
    if (!(imp.module === "env" && imp.name === "wg_panic")) {
      throw new Error(`Unexpected import ${imp.module}.${imp.name}`);
    }
  }

  let mem = null;
  const instance = await WebAssembly.instantiate(mod, {
    env: {
      wg_panic(ptr, len) {
        let msg = `wg_panic(${ptr}, ${len})`;
        if (mem) {
          const slice = new Uint8Array(mem.buffer, ptr, len);
          msg = new TextDecoder().decode(slice);
        }
        throw new Error(`Wasm panic: ${msg}`);
      },
    },
  });
  const ex = instance.exports;
  mem = ex.memory;

  for (const name of REQUIRED_EXPORTS) {
    if (!(name in ex)) {
      throw new Error(`Missing export ${name}`);
    }
  }
  if (entry.board) {
    for (const name of BOARD_EXPORTS) {
      if (!(name in ex)) {
        throw new Error(`Missing Board export ${name}`);
      }
    }
  }

  // Test language, options, best score, DPR, init, resize
  const lang = ex.wg_lang(0x6e65); // "en"
  if (lang !== 0x6e65) {
    throw new Error(`Unexpected wg_lang return: ${lang}`);
  }
  const setup = entry.setup || [];
  for (let i = 0; i < setup.length; i++) {
    const val = ex.wg_option(i, 0);
    if (val !== 0) {
      throw new Error(`wg_option(${i}, 0) returned ${val}`);
    }
  }
  const bestRet = ex.wg_best(9999);
  if (bestRet < 9999) {
    throw new Error(`wg_best(9999) returned ${bestRet}`);
  }
  ex.wg_dpr(200);
  ex.wg_init(42);
  ex.wg_resize(800, 600);
  ex.wg_frame(0, 16);

  const checkFrame = (expW, expH, label) => {
    const w = ex.wg_w();
    const h = ex.wg_h();
    if (w !== expW || h !== expH) {
      throw new Error(`${label}: expected ${expW}x${expH}, got ${w}x${h}`);
    }
    const ptr = ex.wg_fb();
    const view = new Uint32Array(mem.buffer, ptr, w * h);
    const colors = new Set();
    let opaque = 0;
    for (let i = 0; i < view.length; i += 7) {
      const px = view[i];
      if ((px >>> 24) === 0xff) opaque++;
      if (colors.size < 64) colors.add(px & 0x00ffffff);
    }
    if (opaque === 0) {
      throw new Error(`${label}: no opaque pixels drawn`);
    }
    if (colors.size < 8) {
      throw new Error(`${label}: only ${colors.size} distinct colors`);
    }
    return colors.size;
  };

  const landColors = checkFrame(800, 600, "landscape");

  // Portrait layout check
  ex.wg_resize(390, 844);
  ex.wg_frame(0, 16);
  const portColors = checkFrame(390, 844, "portrait");

  // Restore landscape and simulate 300 frames of input
  ex.wg_resize(800, 600);
  ex.wg_mouse(400, 300, 1);
  ex.wg_frame(16, 16); // A button + mouse down
  ex.wg_mouse(420, 290, 0);
  ex.wg_wheel(-100);
  ex.wg_key(32);
  ex.wg_key(114); // 'r'
  ex.wg_init(42);
  for (let f = 0; f < 300; f++) {
    const btn = (f % 31 === 0 ? 16 : 0) | (f % 45 < 10 ? 8 : f % 45 < 20 ? 4 : 0);
    if (f % 40 === 10) ex.wg_mouse(200 + (f % 400), 180 + (f % 200), 1);
    if (f % 40 === 15) ex.wg_mouse(220 + (f % 400), 190 + (f % 200), 0);
    ex.wg_frame(btn, 16);
  }

  // Save/restore deterministic check
  const sz = ex.wg_state_size();
  if (sz <= 0 || sz > 1024 * 1024) {
    throw new Error(`Invalid wg_state_size: ${sz}`);
  }
  const savedPtr = ex.wg_state();
  const savedCopy = new Uint8Array(mem.buffer, savedPtr, sz).slice();
  const savedScore = ex.wg_score();
  const savedOver = ex.wg_over();
  const savedWon = ex.wg_won();

  for (let f = 0; f < 60; f++) {
    ex.wg_frame(16 | 8, 16);
  }

  new Uint8Array(mem.buffer, ex.wg_state(), sz).set(savedCopy);
  const loadedOk = ex.wg_state_loaded();
  if (loadedOk !== 1) {
    throw new Error(`wg_state_loaded failed on valid save: ${loadedOk}`);
  }
  if (ex.wg_score() !== savedScore || ex.wg_over() !== savedOver || ex.wg_won() !== savedWon) {
    throw new Error(`Save restore mismatch`);
  }

  // Corrupt state rejection check
  new Uint8Array(mem.buffer, ex.wg_state(), sz).fill(0xff);
  const corruptOk = ex.wg_state_loaded();
  if (corruptOk !== 0) {
    throw new Error(`Corrupt save (0xFF) was unexpectedly accepted!`);
  }
  ex.wg_frame(0, 16);
  checkFrame(800, 600, "post-corrupt-recovery");

  if (entry.board) {
    const grid = ex.wg_a11y_grid();
    if (grid <= 0) {
      throw new Error(`Board game returned wg_a11y_grid=${grid}`);
    }
    const len = ex.wg_a11y_text(1, 0, 0); // STATUS
    if (len <= 0) {
      throw new Error(`Board game returned empty status text`);
    }
  }

  return {
    id: entry.id,
    bytes: bytes.length,
    stateSize: sz,
    colors: `${landColors}/${portColors}`,
  };
}

async function main() {
  const catalog = JSON.parse(fs.readFileSync(catalogPath, "utf8"));
  const results = [];
  for (const entry of catalog.games) {
    const res = await verifyGame(entry);
    results.push(res);
    console.log(
      `[PASS] ${res.id.padEnd(18)} | ${(res.bytes / 1024).toFixed(1).padStart(6)} KiB | state ${String(res.stateSize).padStart(6)} B | colors ${res.colors}`
    );
  }
  console.log(`\n${results.length}/${catalog.games.length} Wasm modules passed all ABI, rendering, input, and save/restore checks.`);
}

main().catch((err) => {
  console.error("VERIFICATION FAILED:", err);
  process.exit(1);
});
