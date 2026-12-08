#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T4 (de cuong M8): xuat mot doan rung tho ngan de bo tu trich dac trung.

Chon 12 cua so (4 moi lop) tu 3 o chon cau hinh K004/KI14/KA16, dieu kien
N09_M07_F10 ban ghi 1, cua so 0-3 (cua so 1024 mau, buoc truot 1024, 64 kHz).
Mau tho luu f32 (bo khong co FPU kep; f32 du chinh xac cho cam bien).

Doi chieu ba muc:
  ds   : ma INT8 trong CSV luong phat (trich tren tin hieu f64 goc)
  f32  : ma INT8 khi trich tren tin hieu da ep f32 (dung dau vao cua bo)
  bo   : ma INT8 bo tu trich (firmware t4_extract_probe) -> so voi f32
Dau ra:
  fw/fw-esp32c5/data/raw_seg.bin   : u32 n, u32 L, moi cua so: u8 cls, u8 bi, u16 win, L x f32
  fw/fw-esp32c5/data/feat_norm.bin : 16 mean f64 + 16 std f64 (LE)
  pc/pc-sim/fixtures/raw_seg_codes.csv : idx,bearing,cls,win,code_ds[16],code_f32[16],feat_f32[16]
"""
import csv
import hashlib
import os
import struct
import sys

import numpy as np
import scipy.io as sio

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
from data_loader_vibdata import extract_features, WINDOW_SIZE, STRIDE  # noqa: E402
from make_feature_csv import WINSOR_SIGMA, UNIFORM_SCALE, QMAX  # noqa: E402

RAW = os.path.join(HERE, "..", "data", "paderborn_vibdata", "PU_raw", "PU")
PICK = [("K004", 0), ("KI14", 1), ("KA16", 2)]
COND, REC, WINS = "N09_M07_F10", 1, [0, 1, 2, 3]
FW_DATA = os.path.join(HERE, "..", "..", "fw", "fw-esp32c5", "data")


def log(tag, msg):
    print(f"[T4][{tag}] {msg}", flush=True)


def load_vib(bearing):
    name = f"{COND}_{bearing}_{REC}"
    m = sio.loadmat(os.path.join(RAW, bearing, name + ".mat"))
    Y = m[name]["Y"][0, 0]
    for i in range(Y.shape[1]):
        if str(Y["Name"][0, i][0]) == "vibration_1":
            return np.asarray(Y["Data"][0, i], dtype=np.float64).ravel()
    raise SystemExit(f"[T4][ERROR] {name}: khong co kenh vibration_1")


def quant(f, mean, std):
    xs = (f.astype(np.float64) - mean) / std
    return np.clip(np.rint(np.clip(xs, -WINSOR_SIGMA, WINSOR_SIGMA) / UNIFORM_SCALE), -QMAX, QMAX).astype(int)


def main():
    norm = np.loadtxt(os.path.join(HERE, "fixtures", "feature_norm.csv"), delimiter=",", skiprows=1)
    mean, std = norm[:, 1], norm[:, 2]
    # Ma trong CSV tap chon cau hinh de doi chieu duong trich PC
    ds_codes = {}
    with open(os.path.join(HERE, "fixtures_val", "features_val.csv")) as f:
        for r in csv.DictReader(f):
            if r["condition"] == COND and int(r["record"]) == REC and int(r["win"]) in WINS:
                ds_codes[(r["bearing"], int(r["win"]))] = [int(r[f"z{i}"]) for i in range(16)]

    blob = bytearray(struct.pack("<II", len(PICK) * len(WINS), WINDOW_SIZE))
    rows, n_ds_ok, n_f32_ok, max_rel = [], 0, 0, 0.0
    for bi, (b, cls) in enumerate(PICK):
        sig = load_vib(b)
        for w in WINS:
            seg = sig[w * STRIDE: w * STRIDE + WINDOW_SIZE]
            f64 = extract_features(seg)
            seg32 = seg.astype(np.float32)
            f32in = extract_features(seg32.astype(np.float64))
            c_ds = quant(f64, mean, std)
            c_32 = quant(f32in, mean, std)
            ref = ds_codes.get((b, w))
            ok_ds = ref is not None and list(c_ds) == ref
            n_ds_ok += int(ok_ds)
            n_f32_ok += int(list(c_32) == list(c_ds))
            rel = np.max(np.abs(f32in - f64) / (np.abs(f64) + 1e-30))
            max_rel = max(max_rel, float(rel))
            log("WIN", f"{b} win={w} cls={cls} khop_csv={ok_ds} f32_vs_f64_codes_eq={list(c_32) == list(c_ds)} max_rel_feat={rel:.2e}")
            blob += struct.pack("<BBH", cls, bi, w) + seg32.tobytes()
            rows.append([len(rows), b, cls, w, *c_ds, *c_32, *[repr(float(x)) for x in f32in]])
    os.makedirs(FW_DATA, exist_ok=True)
    p_seg = os.path.join(FW_DATA, "raw_seg.bin")
    with open(p_seg, "wb") as f:
        f.write(blob)
    p_norm = os.path.join(FW_DATA, "feat_norm.bin")
    with open(p_norm, "wb") as f:
        f.write(struct.pack("<16d", *mean) + struct.pack("<16d", *std))
    # Ma INT8 ky vong (duong f32) de bo tu dem so cua so lech: 12 x 16 i8
    p_exp = os.path.join(FW_DATA, "raw_seg_expect.bin")
    with open(p_exp, "wb") as f:
        for r in rows:
            f.write(struct.pack("<16b", *r[4 + 16:4 + 32]))
    p_csv = os.path.join(HERE, "fixtures", "raw_seg_codes.csv")
    with open(p_csv, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["idx", "bearing", "cls", "win"] + [f"ds{i}" for i in range(16)]
                   + [f"c32_{i}" for i in range(16)] + [f"f{i}" for i in range(16)])
        w.writerows(rows)
    log("SUMMARY", f"windows={len(rows)} khop_csv={n_ds_ok}/{len(rows)} f32_codes_eq_f64={n_f32_ok}/{len(rows)} max_rel_feat={max_rel:.2e}")
    log("OUT", f"{p_seg} bytes={len(blob)} sha256={hashlib.sha256(bytes(blob)).hexdigest()[:16]}")
    log("OUT", f"{p_norm} | {p_csv}")
    if n_ds_ok != len(rows):
        raise SystemExit("[T4][ERROR] duong trich PC khong khop CSV luong phat")


if __name__ == "__main__":
    main()
