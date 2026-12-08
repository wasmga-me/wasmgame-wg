#!/usr/bin/env python3
"""Pure-Python SWF binary header, tag, palette, and ActionScript metadata decoder.

Supports FWS (uncompressed), CWS (zlib), and ZWS (LZMA) SWF files.
"""
from __future__ import annotations

import hashlib
import json
import lzma
import re
import struct
import sys
import zlib
from collections import Counter
from pathlib import Path


TAG_NAMES = {
    0: "End",
    1: "ShowFrame",
    2: "DefineShape",
    6: "DefineBits",
    7: "DefineButton",
    9: "SetBackgroundColor",
    11: "DefineText",
    12: "DoAction",
    14: "DefineSound",
    18: "SoundStreamHead",
    20: "DefineBitsLossless",
    21: "DefineBitsJPEG2",
    22: "DefineShape2",
    26: "PlaceObject2",
    32: "DefineShape3",
    33: "DefineText2",
    34: "DefineButton2",
    35: "DefineBitsJPEG3",
    36: "DefineBitsLossless2",
    37: "DefineEditText",
    39: "DefineSprite",
    43: "FrameLabel",
    45: "SoundStreamHead2",
    59: "DoInitAction",
    69: "FileAttributes",
    70: "PlaceObject3",
    72: "DoABC",
    76: "SymbolClass",
    82: "DoABC2",
    83: "DefineShape4",
    86: "DefineSceneAndFrameLabelData",
}


class BitReader:
    def __init__(self, data: bytes, pos: int = 0) -> None:
        self.data = data
        self.pos = pos
        self.bit_buf = 0
        self.bit_cnt = 0

    def align(self) -> None:
        self.bit_buf = 0
        self.bit_cnt = 0

    def read_ub(self, n: int) -> int:
        val = 0
        while n > 0:
            if self.bit_cnt == 0:
                if self.pos >= len(self.data):
                    raise EOFError("unexpected end of SWF bits")
                self.bit_buf = self.data[self.pos]
                self.pos += 1
                self.bit_cnt = 8
            take = min(n, self.bit_cnt)
            shift = self.bit_cnt - take
            val = (val << take) | ((self.bit_buf >> shift) & ((1 << take) - 1))
            self.bit_cnt = shift
            n -= take
        return val

    def read_sb(self, n: int) -> int:
        if n == 0:
            return 0
        v = self.read_ub(n)
        if v & (1 << (n - 1)):
            v -= 1 << n
        return v

    def read_rect(self) -> tuple[int, int, int, int]:
        self.align()
        nbits = self.read_ub(5)
        xmin = self.read_sb(nbits)
        xmax = self.read_sb(nbits)
        ymin = self.read_sb(nbits)
        ymax = self.read_sb(nbits)
        self.align()
        return (xmin, xmax, ymin, ymax)


def decompress_swf(raw: bytes) -> tuple[str, int, int, bytes]:
    if len(raw) < 8:
        raise ValueError("file too short for SWF header")
    sig = raw[:3].decode("ascii", errors="replace")
    version = raw[3]
    file_len = struct.unpack_from("<I", raw, 4)[0]
    if sig == "FWS":
        body = raw[8:]
    elif sig == "CWS":
        body = zlib.decompress(raw[8:])
    elif sig == "ZWS":
        # SWF13+ LZMA: bytes 8..12 = compressed size, 12..17 = 5-byte LZMA props, 17.. = payload
        if len(raw) < 17:
            raise ValueError("truncated ZWS SWF header")
        props = raw[12:17]
        uncomp_body_len = max(0, file_len - 8)
        lzma_alone_hdr = props + struct.pack("<Q", uncomp_body_len)
        dec = lzma.LZMADecompressor(lzma.FORMAT_ALONE)
        body = dec.decompress(lzma_alone_hdr + raw[17:])
    else:
        raise ValueError(f"not an SWF signature: {sig!r}")
    return sig, version, file_len, body


def _parse_shape_fills(tag_type: int, payload: bytes, palette: Counter[str]) -> None:
    if len(payload) < 6:
        return
    br = BitReader(payload, 2)  # skip ShapeId u16
    br.read_rect()  # ShapeBounds
    if tag_type == 83:  # DefineShape4 has EdgeBounds + flags byte
        br.read_rect()
        if br.pos >= len(payload):
            return
        br.pos += 1
    if br.pos >= len(payload):
        return
    fill_cnt = payload[br.pos]
    pos = br.pos + 1
    if fill_cnt == 0xFF and pos + 2 <= len(payload):
        fill_cnt = struct.unpack_from("<H", payload, pos)[0]
        pos += 2
    has_alpha = tag_type in (32, 83)
    for _ in range(min(fill_cnt, 128)):
        if pos >= len(payload):
            break
        ftype = payload[pos]
        pos += 1
        if ftype == 0x00:  # Solid fill
            need = 4 if has_alpha else 3
            if pos + need > len(payload):
                break
            r, g, b = payload[pos], payload[pos + 1], payload[pos + 2]
            palette[f"#{r:02x}{g:02x}{b:02x}"] += 1
            pos += need
        elif ftype in (0x10, 0x12, 0x13):  # Gradient fills
            br2 = BitReader(payload, pos)
            # Matrix
            if br2.read_ub(1):
                nb = br2.read_ub(5)
                br2.read_sb(nb)
                br2.read_sb(nb)
            if br2.read_ub(1):
                nb = br2.read_ub(5)
                br2.read_sb(nb)
                br2.read_sb(nb)
            nb = br2.read_ub(5)
            br2.read_sb(nb)
            br2.read_sb(nb)
            br2.align()
            pos = br2.pos
            if pos >= len(payload):
                break
            grad_hdr = payload[pos]
            pos += 1
            n_recs = grad_hdr & 0x0F
            for _ in range(n_recs):
                if pos + (5 if has_alpha else 4) > len(payload):
                    break
                r, g, b = payload[pos + 1], payload[pos + 2], payload[pos + 3]
                palette[f"#{r:02x}{g:02x}{b:02x}"] += 1
                pos += 5 if has_alpha else 4
            if ftype == 0x13:
                pos += 2
        elif ftype in (0x40, 0x41, 0x42, 0x43):  # Bitmap fill
            if pos + 2 > len(payload):
                break
            pos += 2
            br2 = BitReader(payload, pos)
            if br2.read_ub(1):
                nb = br2.read_ub(5)
                br2.read_sb(nb)
                br2.read_sb(nb)
            if br2.read_ub(1):
                nb = br2.read_ub(5)
                br2.read_sb(nb)
                br2.read_sb(nb)
            nb = br2.read_ub(5)
            br2.read_sb(nb)
            br2.read_sb(nb)
            br2.align()
            pos = br2.pos
        else:
            break


def _extract_ascii_strings(data: bytes, limit: int = 80) -> list[str]:
    found: list[str] = []
    seen: set[str] = set()
    for m in re.finditer(rb"[A-Za-z0-9][A-Za-z0-9 _.,:!?\-/+'()%]{3,60}", data):
        s = m.group(0).decode("ascii", errors="ignore").strip()
        if s and s not in seen and not s.startswith(("http", "schemas", "adobe")):
            seen.add(s)
            found.append(s)
            if len(found) >= limit:
                break
    return found


def decode_swf(path: str | Path) -> dict:
    p = Path(path)
    raw = p.read_bytes()
    sha256 = hashlib.sha256(raw).hexdigest()
    sig, version, file_len, body = decompress_swf(raw)
    br = BitReader(body, 0)
    xmin, xmax, ymin, ymax = br.read_rect()
    pos = br.pos
    raw_fps = struct.unpack_from("<H", body, pos)[0]
    frame_count = struct.unpack_from("<H", body, pos + 2)[0]
    pos += 4
    fps = round((raw_fps >> 8) + (raw_fps & 0xFF) / 256.0, 2)
    stage_w = round((xmax - xmin) / 20.0, 2)
    stage_h = round((ymax - ymin) / 20.0, 2)

    tag_counts: Counter[str] = Counter()
    palette: Counter[str] = Counter()
    bg_color: str | None = None
    use_as3 = False
    frame_labels: list[str] = []
    text_blobs: list[bytes] = []
    symbol_classes: list[str] = []

    while pos + 2 <= len(body):
        tag_hdr = struct.unpack_from("<H", body, pos)[0]
        pos += 2
        tag_type = tag_hdr >> 6
        tag_len = tag_hdr & 0x3F
        if tag_len == 0x3F:
            if pos + 4 > len(body):
                break
            tag_len = struct.unpack_from("<I", body, pos)[0]
            pos += 4
        payload = body[pos : pos + tag_len]
        pos += tag_len

        name = TAG_NAMES.get(tag_type, f"Tag{tag_type}")
        tag_counts[name] += 1

        if tag_type == 0:
            break
        elif tag_type == 9 and len(payload) >= 3:
            bg_color = f"#{payload[0]:02x}{payload[1]:02x}{payload[2]:02x}"
        elif tag_type == 69 and len(payload) >= 1:
            use_as3 = bool(payload[0] & 0x08)
        elif tag_type in (2, 22, 32, 83):
            try:
                _parse_shape_fills(tag_type, payload, palette)
            except Exception:
                pass
        elif tag_type == 43:
            lbl = payload.split(b"\x00", 1)[0].decode("utf-8", errors="ignore").strip()
            if lbl and lbl not in frame_labels and len(frame_labels) < 40:
                frame_labels.append(lbl)
        elif tag_type in (11, 33, 37):
            text_blobs.append(payload)
        elif tag_type == 76 and len(payload) >= 2:
            cnt = struct.unpack_from("<H", payload, 0)[0]
            tp = 2
            for _ in range(min(cnt, 40)):
                if tp + 2 > len(payload):
                    break
                tp += 2
                end = payload.find(b"\x00", tp)
                if end == -1:
                    break
                sym = payload[tp:end].decode("utf-8", errors="ignore")
                if sym:
                    symbol_classes.append(sym)
                tp = end + 1

    strings = _extract_ascii_strings(b"\n".join(text_blobs)) if text_blobs else []
    top_colors = [c for c, _ in palette.most_common(16)]

    return {
        "file": p.name,
        "sha256": sha256,
        "size_bytes": len(raw),
        "signature": sig,
        "swf_version": version,
        "avm": "AVM2 (AS3)" if use_as3 else "AVM1 (AS1/AS2)",
        "uncompressed_length": file_len,
        "stage_width": stage_w,
        "stage_height": stage_h,
        "fps": fps,
        "frame_count": frame_count,
        "bg_color": bg_color,
        "palette": top_colors,
        "frame_labels": frame_labels,
        "symbol_classes": symbol_classes[:25],
        "strings_sample": strings[:35],
        "tag_counts": dict(tag_counts.most_common(25)),
    }


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("usage: swf_decode.py <file.swf>")
    print(json.dumps(decode_swf(sys.argv[1]), indent=2))
