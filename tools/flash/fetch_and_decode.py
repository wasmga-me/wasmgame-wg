#!/usr/bin/env python3
"""Fetch 30 classic Flash SWF games from Archive.org and decode their ActionScript
sources using swf_decode.py and JPEXS Free Flash Decompiler (ffdec).
"""
from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import shutil
import subprocess
import sys
import time
import urllib.parse
from pathlib import Path

from swf_decode import decode_swf

ROOT = Path(__file__).resolve().parents[2]
SWF_DIR = ROOT / "flash" / "swfs"
DEC_DIR = ROOT / "flash" / "decoded"
MANIFEST_PATH = ROOT / "flash" / "manifest.json"
README_PATH = ROOT / "flash" / "README.md"
FFDEC_JAR = Path(os.environ.get("FFDEC_JAR", "/home/antigravity/.cache/ffdec/ffdec.jar"))

PRIMARY_GAMES = [
    ("helicopter", "Helicopter Game", "helicoptergame_flash", "helicoptergame.swf"),
    ("lunar-lander", "Lunar Lander", "flash_lunar-lander", "lunar-lander.swf"),
    ("cubefield", "Cubefield", "cubefield_flash", "cubefield.swf"),
    ("avalanche", "Avalanche", "avalanche_game", "avalanche.swf"),
    ("dont-shoot-puppy", "Don't Shoot the Puppy", "noshootpuppy_flash", "dont-shoot-the-puppy.swf"),
    ("pingu-throw", "Yeti Sports: Pingu Throw", "yetisports1_flash", "yetisports1free.swf"),
    ("cannon-launch", "Kitten Cannon", "flash_kitten_canons", "kitten_canons.swf"),
    ("bowman", "Bowman 2", "bowman2_flash", "bowman2.swf"),
    ("artillery-tanks", "Tanks", "tanks_flashgame", "tanks.swf"),
    ("line-rider", "Line Rider", "flash_Line_Rider_2", "Line_Rider_2.swf"),
    ("fishy", "Fishy!", "flash_fishy", "flash_fishy.swf"),
    ("pac-maze", "Pac-Man (Flash)", "pacman_flash_202011", "pacman.swf"),
    ("invaders", "Space Invaders (Flash)", "space_invaders_flash", "space_invaders.swf"),
    ("asteroids", "Asteroids (Flash)", "asteroids_swf", "asteroids.swf"),
    ("frogger", "Frogger (Flash)", "frogger_swf", "frogger.swf"),
    ("curveball", "Curveball", "curveball_flash", "curveball.swf"),
    ("jezzball", "JezzBall (Flash)", "jezzballSWF", "jezzball.swf"),
    ("pac-xon", "Pac-Xon", "pacxon_swf", "pacxon.swf"),
    ("sandwich-stacker", "625 Sandwich Stacker", "flash_625-sandwich-stacker", "625-sandwich-stacker.swf"),
    ("castle-defense", "Defend Your Castle", "defendyourcastle_flash", "102209_castle202c.swf"),
    ("bloxorz", "Bloxorz", "bloxors", "bloxors.swf"),
    ("cursor-ten", "Cursor*10", "cursor10_flash", "cursor10.swf"),
    ("bubble-shooter", "Bubble Shooter", "bubble-shooter_swf", "bubble-shooter.swf"),
    ("tetromino", "Flash Tetris", "flash-tetris", "Flash_Tetris.swf"),
    ("river-crossing", "Cannibals & Missionaries", "cannibals-missioneries", "Cannibals_&_Missioneries.swf"),
    ("simon-says", "Simon (Flash)", "1100_simon", "simon.swf"),
    ("hardest-game", "The World's Hardest Game", "worlds-hardest-game", "______________worlds_hardest_game.swf"),
    ("red-remover", "Red Remover", "redremover_flash", "redremover.swf"),
    ("field-td", "Desktop Tower Defense", "desktop-tower-defence_flash", "DesktopTowerDefence.swf"),
    ("balloon-td", "Bloons Tower Defense", "BTD1_flash", "bloonstd.swf"),
    ("gold-miner", "Gold Miner", "1100_gold_miner", "gold_miner.swf"),
    ("bloons-archer", "Bloons", "bloons_old", "bloons_old.swf"),
    ("gem-swap", "Bejeweled (Flash)", "flash_bejeweled", "Bejeweled.swf"),
    ("neave-pong", "Pong (Neave)", "pong-neave", "dagobah_pong_original.swf"),
    ("dolphin-olympics", "Dolphin Olympics", "dolphin_olympics_", "769.swf"),
    ("qwop", "QWOP", "qwop_flash", "qwop.swf"),
    ("shift-puzzle", "SHIFT", "shift_flash", "shift-751817f.swf"),
    ("duck-hunt", "Duck Hunt (Flash)", "1100_duck_hunt", "duck_hunt.swf"),
    ("breakout-360", "Breakout 360", "1100_break_out_360", "break_out_360.swf"),
    ("age-of-war", "Age of War", "flash_age_of_war", "age_of_war.swf"),
]

RESERVE_GAMES = [
    ("multitask", "Multitask", "multitask_flash", "multitask.swf"),
    ("snake-trouble", "Snake Trouble", "snake_trouble", "snake.swf"),
    ("raft-wars", "Raft Wars 2", "miniclip_raft_wars_2", "raftwars2.swf"),
]


def is_valid_swf(path: Path) -> bool:
    if not path.is_file() or path.stat().st_size < 16:
        return False
    sig = path.read_bytes()[:3]
    return sig in (b"FWS", b"CWS", b"ZWS")


def download_one(game_id: str, archive_id: str, swf_name: str, delay: float = 0.4) -> Path:
    SWF_DIR.mkdir(parents=True, exist_ok=True)
    out = SWF_DIR / f"{game_id}.swf"
    if is_valid_swf(out):
        return out
    time.sleep(delay)
    url = f"https://archive.org/download/{archive_id}/{urllib.parse.quote(swf_name)}"
    tmp = out.with_suffix(".swf.part")
    cmd = ["curl", "-fSL", "--retry", "4", "--retry-delay", "2", "--max-time", "60", "-o", str(tmp), url]
    subprocess.run(cmd, check=True)
    if not is_valid_swf(tmp):
        raise ValueError(f"downloaded file for {game_id} is not a valid SWF")
    tmp.replace(out)
    return out


def decompile_scripts(swf_path: Path, scripts_dir: Path) -> tuple[int, int]:
    if scripts_dir.exists():
        existing = list(scripts_dir.rglob("*.as"))
        if existing:
            lines = sum(p.read_text(encoding="utf-8", errors="ignore").count("\n") + 1 for p in existing)
            return len(existing), lines
        shutil.rmtree(scripts_dir)
    scripts_dir.mkdir(parents=True, exist_ok=True)
    base_cmd = [
        "java",
        "-Djava.awt.headless=true",
        "-Xmx1536m",
        "-jar",
        str(FFDEC_JAR),
    ]
    attempts = [
        base_cmd + ["-config", "autoDeobfuscate=1", "-export", "script", str(scripts_dir), str(swf_path)],
        base_cmd + ["-export", "script", str(scripts_dir), str(swf_path)],
    ]
    last_err = None
    for cmd in attempts:
        try:
            subprocess.run(cmd, check=True, timeout=95, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            files = list(scripts_dir.rglob("*.as"))
            if files:
                lines = sum(p.read_text(encoding="utf-8", errors="ignore").count("\n") + 1 for p in files)
                return len(files), lines
        except Exception as exc:
            last_err = exc
            if scripts_dir.exists():
                shutil.rmtree(scripts_dir, ignore_errors=True)
                scripts_dir.mkdir(parents=True, exist_ok=True)
    raise RuntimeError(f"ffdec failed on {swf_path.name}: {last_err}")


def process_entry(entry: tuple[str, str, str, str]) -> dict:
    game_id, title, archive_id, swf_name = entry
    swf_path = download_one(game_id, archive_id, swf_name)
    meta = decode_swf(swf_path)
    out_dir = DEC_DIR / game_id
    out_dir.mkdir(parents=True, exist_ok=True)
    scripts_dir = out_dir / "scripts"
    script_count, script_lines = decompile_scripts(swf_path, scripts_dir)
    sample_files = sorted(str(p.relative_to(out_dir)) for p in scripts_dir.rglob("*.as"))[:20]
    record = {
        "id": game_id,
        "title": title,
        "archive_id": archive_id,
        "swf_url": f"https://archive.org/download/{archive_id}/{urllib.parse.quote(swf_name)}",
        "script_files": script_count,
        "script_lines": script_lines,
        "sample_scripts": sample_files,
        **meta,
    }
    (out_dir / "meta.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    return record


def write_docs(records: list[dict]) -> None:
    manifest = {
        "count": len(records),
        "games": records,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    lines = [
        "# Decoded Classic Flash Games (SWF & ActionScript)",
        "",
        f"Fetched **{len(records)}** classic Flash `.swf` files from the Internet Archive Software Library, "
        "parsed their binary SWF headers/tags (`tools/flash/swf_decode.py`), and decompiled their ActionScript "
        "sources with JPEXS Free Flash Decompiler (`ffdec`).",
        "",
        "| # | ID | Title | SWF / VM | Stage | FPS | AS Files | AS Lines | Source |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for i, r in enumerate(records, 1):
        stage = f"{int(round(r['stage_width']))}x{int(round(r['stage_height']))}"
        lines.append(
            f"| {i} | `{r['id']}` | {r['title']} | v{r['swf_version']} {r['avm']} | {stage} | "
            f"{r['fps']} | {r['script_files']} | {r['script_lines']} | "
            f"[{r['archive_id']}](https://archive.org/details/{r['archive_id']}) |"
        )
    lines.append("")
    README_PATH.write_text("\n".join(lines), encoding="utf-8")


def verify() -> int:
    if not MANIFEST_PATH.is_file():
        print("ERROR: flash/manifest.json missing", file=sys.stderr)
        return 1
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    games = manifest.get("games", [])
    ok = 0
    print(f"{'#':>2}  {'id':20s} {'vm':14s} {'stage':9s} {'fps':>5s} {'files':>6s} {'lines':>7s}  title")
    for idx, g in enumerate(games, 1):
        gid = g["id"]
        meta_p = DEC_DIR / gid / "meta.json"
        scripts_p = DEC_DIR / gid / "scripts"
        files = list(scripts_p.rglob("*.as")) if scripts_p.exists() else []
        if meta_p.is_file() and len(files) >= 1:
            ok += 1
        stage = f"{int(round(g['stage_width']))}x{int(round(g['stage_height']))}"
        print(
            f"{idx:>2}  {gid:20s} {g['avm']:14s} {stage:9s} {g['fps']:>5.1f} {len(files):>6d} {g['script_lines']:>7d}  {g['title']}"
        )
    target = len(PRIMARY_GAMES)
    print(f"\nVerified {ok}/{len(games)} decoded Flash games with ActionScript sources.")
    return 0 if ok == target and len(games) == target else 1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--verify", action="store_true", help="Verify all decoded games on disk")
    ap.add_argument("--only", nargs="*", help="Only process specific game IDs")
    args = ap.parse_args()
    if args.verify:
        return verify()
    if not FFDEC_JAR.is_file():
        sys.exit(f"ffdec.jar not found at {FFDEC_JAR}")

    entries = PRIMARY_GAMES
    if args.only:
        wanted = set(args.only)
        entries = [e for e in PRIMARY_GAMES + RESERVE_GAMES if e[0] in wanted]

    records: list[dict] = []
    failed: list[tuple[tuple[str, str, str, str], str]] = []

    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        futs = {pool.submit(process_entry, e): e for e in entries}
        for fut in concurrent.futures.as_completed(futs):
            e = futs[fut]
            try:
                rec = fut.result()
                records.append(rec)
                print(
                    f"[OK] {rec['id']:20s} ({rec['avm']}, {rec['stage_width']}x{rec['stage_height']}@{rec['fps']}fps, "
                    f"{rec['script_files']} .as files, {rec['script_lines']} lines)",
                    flush=True,
                )
            except Exception as exc:
                failed.append((e, str(exc)))
                print(f"[FAIL] {e[0]}: {exc}", file=sys.stderr, flush=True)

    if not args.only and failed:
        reserves = iter(RESERVE_GAMES)
        for bad_entry, err in failed:
            for r_entry in reserves:
                print(f"[FALLBACK] replacing {bad_entry[0]} with {r_entry[0]}...", flush=True)
                try:
                    rec = process_entry(r_entry)
                    records.append(rec)
                    print(f"[OK] {rec['id']} fallback succeeded", flush=True)
                    break
                except Exception as r_exc:
                    print(f"[FAIL] fallback {r_entry[0]}: {r_exc}", file=sys.stderr, flush=True)

    if not args.only:
        order = {e[0]: i for i, e in enumerate(PRIMARY_GAMES + RESERVE_GAMES)}
        records.sort(key=lambda r: order.get(r["id"], 999))
        write_docs(records)
    return 0 if (args.only or len(records) == len(PRIMARY_GAMES)) else 1


if __name__ == "__main__":
    raise SystemExit(main())
