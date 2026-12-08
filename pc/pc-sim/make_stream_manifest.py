#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T2 (de cuong M2): sinh lai luong phat + luu bang anh xa ID TRUOC khi chay.

Quy tac thu tu (Phuong phap thuc nghiem muc 1): trong tung toc do (N15 truoc,
N09 sau), lan luot duyet so ban ghi, vi tri cua so, roi ma o da sap. Ban ghi
17-20 o N15 la tap cham quen: nam ngoai luong cap nhat va ngoai P/Q/R.
ID luong = thu tu phat trong cac dong KHONG thuoc tap cham, tang tu 0,
trung khop voi bien dem push tren bo (firmware dem giong het).

Dau ra (thu muc --manifest-dir):
  <tag>_stream_ids.csv   : id,bearing,class,condition,record,win,csv_row,group9,pos9
  <tag>_reserve_ids.csv  : eval_id,bearing,class,condition,record,win,csv_row
  <tag>_manifest.json    : SHA256 CSV nguon, blob, hai bang ID, so dem, duoi nhom 9
Blob nhi phan giu dinh dang cu cua make_stream_bin.py (20 byte/dong) de
firmware khong doi; neu SHA blob moi khac blob cu thi canh bao ro rang.

Log prefix [T2][...] de doi chieu tren terminal.
"""
import argparse
import csv
import hashlib
import json
import os
import struct
import sys

N_FEAT = 16
COND_ORDER = {"N15_M07_F10": 0, "N09_M07_F10": 1}
RESERVE_COND = "N15_M07_F10"
RESERVE_MIN_REC = 17
GROUP = 9


def log(tag, msg):
    print(f"[T2][{tag}] {msg}", flush=True)


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def sha256_file(path):
    with open(path, "rb") as f:
        return sha256_bytes(f.read())


def load_rows(path):
    """Doc CSV dac trung; giu chi so dong goc de truy nguoc."""
    rows = []
    with open(path, newline="") as f:
        for i, r in enumerate(csv.DictReader(f)):
            if r["condition"] not in COND_ORDER:
                raise ValueError(f"dong {i}: dieu kien la '{r['condition']}'")
            z = [int(r[f"z{k}"]) for k in range(N_FEAT)]
            if any(v < -128 or v > 127 for v in z):
                raise ValueError(f"dong {i}: z ngoai mien INT8")
            rows.append({
                "bearing": r["bearing"], "cls": int(r["class"]),
                "cond": r["condition"], "rec": int(r["record"]),
                "win": int(r["win"]), "z": z, "csv_row": i,
            })
    return rows


def is_reserve(r):
    return r["cond"] == RESERVE_COND and r["rec"] >= RESERVE_MIN_REC


def order_key(r):
    # Khoa sap dung theo quy tac: toc do -> ban ghi -> vi tri cua so -> ma o
    return (COND_ORDER[r["cond"]], r["rec"], r["win"], r["bearing"])


def check_order(rows):
    """Tra ve danh sach loi (rong = PASS). Khong sua du lieu, chi kiem."""
    issues = []
    if not rows:
        issues.append("CSV rong")
        return issues
    seen = set()
    for i in range(len(rows)):
        r = rows[i]
        k = (r["bearing"], r["cond"], r["rec"], r["win"])
        if k in seen:
            issues.append(f"dong {i}: trung cua so {k}")
        seen.add(k)
        if r["cls"] not in (0, 1, 2):
            issues.append(f"dong {i}: lop {r['cls']} ngoai 3 lop")
        if i > 0 and not (order_key(rows[i - 1]) < order_key(r)):
            issues.append(f"dong {i}: sai thu tu {order_key(rows[i-1])} -> {order_key(r)}")
        if len(issues) > 20:
            issues.append("... (cat bot, qua 20 loi)")
            break
    # Moi o chi thuoc mot lop (chia tap theo o vat ly)
    b2c = {}
    for r in rows:
        if b2c.setdefault(r["bearing"], r["cls"]) != r["cls"]:
            issues.append(f"o {r['bearing']} mang hai lop")
            break
    return issues


def class_coverage(stream):
    """Dem so khoi (toc do, ban ghi, cua so) co du ca 3 lop: kiem tra luan phien lop."""
    blocks = {}
    for r in stream:
        blocks.setdefault((r["cond"], r["rec"], r["win"]), set()).add(r["cls"])
    full = sum(1 for v in blocks.values() if len(v) == 3)
    return full, len(blocks)


def build_blob(rows):
    """Dinh dang giong make_stream_bin.py: u32 n, u32 n_names, ten, 20 byte/dong."""
    names = []
    for r in rows:
        if r["bearing"] not in names:
            names.append(r["bearing"])
    if len(names) > 255:
        raise ValueError("qua 255 ten o")
    buf = bytearray(struct.pack("<II", len(rows), len(names)))
    for n in names:
        b = n.encode()
        buf += struct.pack("<B", len(b)) + b
    for r in rows:
        if r["rec"] > 255:
            raise ValueError("record > 255 khong vua u8")
        buf += struct.pack("<16bBBBB", *r["z"], r["cls"], COND_ORDER[r["cond"]],
                           r["rec"], names.index(r["bearing"]))
    return bytes(buf), names


def build_manifest(rows):
    stream, reserve = [], []
    for r in rows:
        (reserve if is_reserve(r) else stream).append(r)
    return stream, reserve


def write_tables(stream, reserve, out_dir, tag):
    os.makedirs(out_dir, exist_ok=True)
    p_s = os.path.join(out_dir, f"{tag}_stream_ids.csv")
    p_r = os.path.join(out_dir, f"{tag}_reserve_ids.csv")
    with open(p_s, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["id", "bearing", "class", "condition", "record", "win",
                    "csv_row", "group9", "pos9"])
        for i, r in enumerate(stream):
            w.writerow([i, r["bearing"], r["cls"], r["cond"], r["rec"], r["win"],
                        r["csv_row"], i // GROUP, i % GROUP])
    with open(p_r, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["eval_id", "bearing", "class", "condition", "record", "win", "csv_row"])
        for i, r in enumerate(reserve):
            w.writerow([i, r["bearing"], r["cls"], r["cond"], r["rec"], r["win"], r["csv_row"]])
    return p_s, p_r


def run(csv_path, blob_out, manifest_dir, tag, write_blob):
    log("START", f"tag={tag} csv={csv_path}")
    rows = load_rows(csv_path)
    issues = check_order(rows)
    for s in issues:
        log("ORDER_FAIL", s)
    if issues:
        log("RESULT", "FAIL thu tu - khong ghi manifest")
        return 1
    stream, reserve = build_manifest(rows)
    if not stream:
        log("RESULT", "FAIL luong rong")
        return 1
    n_n15 = sum(1 for r in stream if r["cond"] == "N15_M07_F10")
    # N15 phai dung truoc toan bo N09 trong luong
    first_n09 = next((i for i, r in enumerate(stream) if r["cond"] != "N15_M07_F10"), len(stream))
    if first_n09 != n_n15:
        log("RESULT", f"FAIL N09 xen vao doan N15 (first_n09={first_n09} n_n15={n_n15})")
        return 1
    full, nblk = class_coverage(stream)
    tail = len(stream) % GROUP
    log("ORDER", f"PASS rows={len(rows)} stream={len(stream)} reserve={len(reserve)} "
                 f"n15_stream={n_n15} first_n09_id={first_n09}")
    log("GROUP9", f"nhom_du_9={len(stream) // GROUP} cua_so_duoi_chua_vao_nhom={tail}")
    log("CLASS", f"khoi_du_3_lop={full}/{nblk}")

    blob, names = build_blob(rows)
    sha_new = sha256_bytes(blob)
    sha_old = sha256_file(blob_out) if os.path.exists(blob_out) else None
    same = (sha_old == sha_new)
    log("BLOB", f"names={names} bytes={len(blob)} sha_new={sha_new[:16]} "
                f"sha_old={(sha_old or 'none')[:16]} trung_khop={same}")
    if not same:
        log("WARN", "blob moi khac blob cu: moi log chay truoc khong con doi chieu duoc")
    if write_blob:
        os.makedirs(os.path.dirname(blob_out) or ".", exist_ok=True)
        with open(blob_out, "wb") as f:
            f.write(blob)
        log("BLOB", f"da ghi {blob_out}")

    p_s, p_r = write_tables(stream, reserve, manifest_dir, tag)
    meta = {
        "tag": tag,
        "rule": "cond(N15->N09) > record > win > bearing; reserve = N15 record>=17",
        "csv": os.path.abspath(csv_path), "csv_sha256": sha256_file(csv_path),
        "blob": os.path.abspath(blob_out), "blob_sha256": sha_new,
        "blob_same_as_previous": same,
        "stream_ids_sha256": sha256_file(p_s), "reserve_ids_sha256": sha256_file(p_r),
        "n_rows": len(rows), "n_stream": len(stream), "n_reserve": len(reserve),
        "n15_stream": n_n15, "first_n09_id": first_n09,
        "groups9_full": len(stream) // GROUP, "tail_not_in_group9": tail,
        "bearings": names, "class_full_blocks": [full, nblk],
    }
    p_j = os.path.join(manifest_dir, f"{tag}_manifest.json")
    with open(p_j, "w") as f:
        json.dump(meta, f, indent=2)
    log("MANIFEST", f"{p_s} | {p_r} | {p_j}")
    log("RESULT", "PASS")
    return 0


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--csv", required=True)
    ap.add_argument("--blob-out", required=True)
    ap.add_argument("--manifest-dir", default="manifest")
    ap.add_argument("--tag", required=True)
    ap.add_argument("--write-blob", action="store_true",
                    help="ghi de blob; mac dinh chi so SHA")
    a = ap.parse_args()
    sys.exit(run(a.csv, a.blob_out, a.manifest_dir, a.tag, a.write_blob))
