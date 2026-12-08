#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T10: tao fold kiem dinh cho giao thuc v3 tu 8 o huan luyen (docs/T10_v3_dang_ky_truoc.md).
Khong doc o kiem thu. Moi fold V:
  - luong: 3 o (1 moi lop), ca N15 va N09, luong tu bang chuan hoa cua luong v2
    (fixtures/feature_norm.csv = train N15), thu tu T2: N15 -> N09; ban ghi > cua so > ma o;
  - W0: huan luyen lai nhu T3 (N15 ban ghi 1-16, 5 epoch, lr 0.05, hat 2026)
    tren cac o huan luyen KHONG thuoc fold.
Dau ra: fixtures_folds/<fold>/features.csv + w0.bin (+ meta.json).
Log prefix [FOLD][...].
"""
import argparse
import hashlib
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from pretrain_head import (quantize, sgd_step, predict, ba_bearing_class,  # noqa: E402
                           TRAIN_BEARINGS, SRC, C)
from make_feature_csv import UNIFORM_SCALE, N_FEAT  # noqa: E402

FOLDS = {"V1": ["K001", "KI04", "KA04"], "V2": ["K002", "KI16", "KA15"], "V3": ["K003", "KI17", "KA15"]}
COND_ORDER = {"N15_M07_F10": 0, "N09_M07_F10": 1}


def log(tag, msg):
    print(f"[FOLD][{tag}] {msg}", flush=True)


def train_w0(Z, y, mask, epochs, lr, seed):
    """Lap lai dung vong T3 (cung thu tu xao tron theo hat) tren tap mask."""
    scale = np.float32(UNIFORM_SCALE)
    W = np.zeros((C, N_FEAT), dtype=np.float32)
    b = np.zeros(C, dtype=np.float32)
    rng = np.random.default_rng(seed)
    idx = np.where(mask)[0]
    for _ in range(epochs):
        for i in rng.permutation(idx):
            sgd_step(W, b, Z[i], y[i], np.float32(lr), scale)
    if not (np.all(np.isfinite(W)) and np.all(np.isfinite(b))):
        raise SystemExit("[FOLD][ERROR] W0 khong huu han")
    return W, b


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--train", default=os.path.join(HERE, "..", "data", "train.npz"))
    ap.add_argument("--norm-csv", default=os.path.join(HERE, "fixtures", "feature_norm.csv"))
    ap.add_argument("--out", default=os.path.join(HERE, "fixtures_folds"))
    ap.add_argument("--epochs", type=int, default=5)
    ap.add_argument("--lr", type=float, default=0.05)
    ap.add_argument("--seed", type=int, default=2026)
    a = ap.parse_args()

    d = np.load(a.train)
    bear = d["bearing"].astype(str)
    cond = d["condition"].astype(str)
    rec = d["record"].astype(int)
    win = d["win"].astype(int)
    y = d["y"].astype(int)
    if sorted(set(bear.tolist())) != sorted(TRAIN_BEARINGS):
        raise SystemExit("[FOLD][ERROR] train.npz khong dung 8 o huan luyen")
    ref = np.loadtxt(a.norm_csv, delimiter=",", skiprows=1)
    Z = quantize(d["X"], ref[:, 1], ref[:, 2])
    scale = np.float32(UNIFORM_SCALE)

    for name, fb in FOLDS.items():
        rest = [x for x in TRAIN_BEARINGS if x not in fb]
        if set(fb) & set(rest) or len({x[:2] for x in fb}) != 3:
            raise SystemExit(f"[FOLD][ERROR] fold {name} sai cau truc")
        tr = np.isin(bear, rest) & (cond == SRC) & (rec <= 16)
        W, b = train_w0(Z, y, tr, a.epochs, a.lr, a.seed)
        inf = np.isin(bear, fb)
        old = inf & (cond == SRC) & (rec >= 17)
        ba_old = ba_bearing_class(bear[old], y[old], predict(W, b, Z[old], scale))
        n09 = inf & (cond != SRC)
        ba_n09 = ba_bearing_class(bear[n09], y[n09], predict(W, b, Z[n09], scale))
        os.makedirs(os.path.join(a.out, name), exist_ok=True)
        blob = struct.pack("<51f", *W.reshape(-1).tolist(), *b.tolist())
        with open(os.path.join(a.out, name, "w0.bin"), "wb") as f:
            f.write(blob)
        idx = np.where(inf)[0]
        idx = sorted(idx, key=lambda i: (COND_ORDER[cond[i]], rec[i], win[i], bear[i]))
        with open(os.path.join(a.out, name, "features.csv"), "w") as f:
            f.write("bearing,class,condition,record,win," + ",".join(f"z{k}" for k in range(16)) + "\n")
            for i in idx:
                f.write(f"{bear[i]},{y[i]},{cond[i]},{rec[i]},{win[i]}," + ",".join(str(int(v)) for v in Z[i]) + "\n")
        meta = {"fold": name, "stream_bearings": fb, "w0_bearings": rest, "n_w0_train": int(tr.sum()),
                "n_rows": len(idx), "w0_sha256": hashlib.sha256(blob).hexdigest(),
                "w0_ba_old_rec17_20": round(ba_old, 4), "w0_ba_n09_frozen": round(ba_n09, 4)}
        with open(os.path.join(a.out, name, "meta.json"), "w") as f:
            json.dump(meta, f, indent=2)
        log("WRITE", f"{name} luong={fb} w0_tu={rest} n_w0={int(tr.sum())} rows={len(idx)} "
                     f"ba_cu_W0={ba_old:.2f} ba_N09_dong_bang={ba_n09:.2f} sha={meta['w0_sha256'][:12]}")
    log("DONE", f"{len(FOLDS)} fold -> {a.out}")


if __name__ == "__main__":
    main()
