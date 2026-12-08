#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T3 (de cuong M3): huan luyen lop cuoi ban dau W0/b0 tren 8 o huan luyen o
1.500 vong/phut (N15_M07_F10), xuat blob + ma bam SHA256.

Vi sao lam lai thay vi dung trong so cu: cac trong so/832 cua so neu trong de
cuong ban dau den tu phep chia 13 o huan luyen (2/5/6), khong co danh sach ma
o hay ma bam trong repo nay nen KHONG xac minh duoc nguon. Theo de cuong
phuong phap muc 2, huan luyen lai tren 8 o huan luyen truoc phep danh gia chinh.

Tien xu ly giong het luong phat (make_feature_csv.py): chuan hoa mean/std cua
train N15 -> winsorize +/-4 sigma -> luong tu scale deu 4/127 -> INT8.
Lop cuoi tinh dung cong thuc cua LinearHead::sgd_step (Rust, FP32):
  z = z_i8 * scale; s = Wz + b; p = softmax(s - max); g = p - onehot
  b -= lr*g; W -= lr*g*z  (tung mau, theo thu tu xao tron co hat giong)
Ban ghi 1-16 de hoc, 17-20 de theo doi (cung o, khong phai o chua gap).

Blob: 51 so f32 little-endian = W[3][16] theo hang roi b[3] (204 byte).
"""
import argparse
import hashlib
import json
import os
import struct
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_feature_csv import (compute_norm, WINSOR_SIGMA, UNIFORM_SCALE,  # noqa: E402
                              QMAX, N_FEAT)

TRAIN_BEARINGS = ["K001", "K002", "K003", "KI04", "KI16", "KI17", "KA04", "KA15"]
VAL_BEARINGS = ["K004", "KI14", "KA16"]
TEST_BEARINGS = ["K005", "K006", "KI18", "KI21", "KA22", "KA30"]
SRC = "N15_M07_F10"
C = 3


def log(tag, msg):
    print(f"[T3][{tag}] {msg}", flush=True)


def quantize(X, mean, std):
    """Dung pipeline D7 cua make_feature_csv: chuan hoa, winsor, rint, clip."""
    Xs = (X.astype(np.float64) - mean) / std
    Xw = np.clip(Xs, -WINSOR_SIGMA, WINSOR_SIGMA)
    return np.clip(np.rint(Xw / UNIFORM_SCALE), -QMAX, QMAX).astype(np.int8)


def sgd_step(W, b, z_i8, y, lr, scale):
    """Ban sao FP32 cua LinearHead::sgd_step; tra loss de theo doi."""
    z = z_i8.astype(np.float32) * scale
    s = b + W @ z
    e = np.exp(s - s.max())
    p = e / e.sum()
    loss = -np.log(p[y])
    g = p.copy()
    g[y] -= np.float32(1.0)
    b -= lr * g
    W -= lr * np.outer(g, z).astype(np.float32)
    return float(loss)


def predict(W, b, Z, scale):
    s = (Z.astype(np.float32) * scale) @ W.T + b
    return np.argmax(s, axis=1)  # hoa -> lop nho nhat, giong Rust (chi doi khi '>')


def ba_bearing_class(bear, y, p):
    """BA theo de cuong: recall tung o -> trung binh trong lop -> trung binh 3 lop."""
    per_cls = {}
    for bb in sorted(set(bear.tolist())):
        m = bear == bb
        per_cls.setdefault(int(y[m][0]), []).append(float(np.mean(p[m] == y[m])))
    return 100.0 * float(np.mean([np.mean(v) for v in per_cls.values()]))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--train", default=os.path.expanduser("~/Work/Project_ESP32C5/pc/data/train.npz"))
    ap.add_argument("--norm-csv", default="fixtures/feature_norm.csv")
    ap.add_argument("--epochs", type=int, default=5)
    ap.add_argument("--lr", type=float, default=0.05)
    ap.add_argument("--seed", type=int, default=2026)
    ap.add_argument("--out-bin", default="../../fw/fw-esp32c5/data/head_w0.bin")
    ap.add_argument("--out-json", default="fixtures/head_w0.json")
    ap.add_argument("--parity-out", default="fixtures/w0_parity12.csv")
    a = ap.parse_args()

    d = np.load(a.train)
    bear = d["bearing"].astype(str)
    cond = d["condition"].astype(str)
    rec = d["record"].astype(int)
    y = d["y"].astype(int)

    # Kiem soat nguon: o huan luyen dung danh sach, khong trung tap chon/kiem thu
    got = sorted(set(bear.tolist()))
    if got != sorted(TRAIN_BEARINGS):
        raise SystemExit(f"[T3][ERROR] o trong train.npz {got} khac danh sach 8 o")
    overlap = set(got) & (set(VAL_BEARINGS) | set(TEST_BEARINGS))
    log("SOURCE", f"o_train={got} trung_val_test={sorted(overlap) or 'khong'}")
    if overlap:
        raise SystemExit("[T3][ERROR] ro ri o giua cac tap")

    # Doi chieu chuan hoa dang dung trong luong phat voi train N15 tinh lai
    mean, std = compute_norm(a.train, "n15")
    ref = np.loadtxt(a.norm_csv, delimiter=",", skiprows=1)
    dm = float(np.max(np.abs(ref[:, 1] - mean)))
    ds = float(np.max(np.abs(ref[:, 2] - std)))
    log("NORM_CHECK", f"max|mean-ref|={dm:.3e} max|std-ref|={ds:.3e} "
                      f"{'PASS' if dm < 1e-9 and ds < 1e-9 else 'FAIL'}")
    if dm >= 1e-9 or ds >= 1e-9:
        raise SystemExit("[T3][ERROR] chuan hoa cua luong khong den tu train N15")

    Z = quantize(d["X"], mean, std)
    src = cond == SRC
    tr = src & (rec <= 16)
    mon = src & (rec >= 17)
    log("SPLIT", f"train_N15_rec1-16={int(tr.sum())} monitor_N15_rec17-20={int(mon.sum())} "
                 f"N09_khong_dung={int((~src).sum())}")
    if tr.sum() == 0 or mon.sum() == 0:
        raise SystemExit("[T3][ERROR] tap hoc hoac theo doi rong")

    scale = np.float32(UNIFORM_SCALE)
    lr = np.float32(a.lr)
    W = np.zeros((C, N_FEAT), dtype=np.float32)
    b = np.zeros(C, dtype=np.float32)
    rng = np.random.default_rng(a.seed)
    idx_tr = np.where(tr)[0]
    for ep in range(a.epochs):
        order = rng.permutation(idx_tr)
        tot = 0.0
        for i in order:
            tot += sgd_step(W, b, Z[i], y[i], lr, scale)
        if not (np.all(np.isfinite(W)) and np.all(np.isfinite(b))):
            raise SystemExit("[T3][ERROR] trong so khong huu han")
        ba_tr = ba_bearing_class(bear[tr], y[tr], predict(W, b, Z[tr], scale))
        ba_mon = ba_bearing_class(bear[mon], y[mon], predict(W, b, Z[mon], scale))
        log("EPOCH", f"ep={ep+1} loss_tb={tot/len(order):.4f} ba_train={ba_tr:.2f} ba_monitor={ba_mon:.2f}")

    ba_n09 = ba_bearing_class(bear[~src], y[~src], predict(W, b, Z[~src], scale))
    log("INFO", f"ba_train_N09 (chi tham khao, khong dung chon)={ba_n09:.2f}")

    blob = struct.pack("<51f", *W.reshape(-1).tolist(), *b.tolist())
    sha = hashlib.sha256(blob).hexdigest()
    os.makedirs(os.path.dirname(a.out_bin), exist_ok=True)
    with open(a.out_bin, "wb") as f:
        f.write(blob)
    meta = {
        "sha256_w0": sha, "bytes": len(blob), "layout": "f32le W[3][16] row-major then b[3]",
        "train_bearings": TRAIN_BEARINGS, "condition": SRC, "train_records": "1-16",
        "monitor_records": "17-20", "n_train": int(tr.sum()), "n_monitor": int(mon.sum()),
        "epochs": a.epochs, "lr": a.lr, "seed": a.seed, "scale": float(UNIFORM_SCALE),
        "ba_monitor": round(ba_mon, 4), "ba_train_n09_info": round(ba_n09, 4),
        "note_832": "832 cua so cua de cuong ban dau (chia 13 o) khong co ma o/ma bam trong repo: khong xac minh duoc, khong dung",
        "W": W.tolist(), "b": b.tolist(),
    }
    with open(a.out_json, "w") as f:
        json.dump(meta, f, indent=2)

    # Bo doi chieu 12 cua so (4 moi lop, ban ghi theo doi): 12 buoc SGD lien tiep
    # tu W0, ghi z, nhan va W/b cuoi duoi dang bit f32 de Rust so khop.
    pick = []
    for c in range(C):
        pick += np.where(mon & (y == c))[0][:4].tolist()
    W2, b2 = W.copy(), b.copy()
    with open(a.parity_out, "w") as f:
        f.write("kind,idx,label," + ",".join(f"v{k}" for k in range(16)) + "\n")
        for k, i in enumerate(pick):
            sgd_step(W2, b2, Z[i], y[i], lr, scale)
            f.write(f"z,{k},{y[i]}," + ",".join(str(int(v)) for v in Z[i]) + "\n")
        for c in range(C):
            bits = [struct.unpack("<I", struct.pack("<f", float(v)))[0] for v in W2[c]]
            f.write(f"w,{c},-1," + ",".join(str(v) for v in bits) + "\n")
        bits = [struct.unpack("<I", struct.pack("<f", float(v)))[0] for v in b2] + [0] * 13
        f.write("b,0,-1," + ",".join(str(v) for v in bits) + "\n")
    log("PARITY12", f"ghi {a.parity_out} ({len(pick)} cua so, 4/lop)")
    log("W0", f"sha256={sha} bytes={len(blob)} out={a.out_bin}")
    log("DONE", f"json={a.out_json}")


if __name__ == "__main__":
    main()
