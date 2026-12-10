#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T10 vong 3: tien huan luyen W0 cho MLP 16->8->3 (docs/T10_v3_dang_ky_truoc.md muc 10).
Cung du lieu nhu T3 theo fold: N15 ban ghi 1-16 cua cac o W0 (fold V: 5 o con lai; fold C: 8 o
huan luyen), 5 epoch, lr 0.05, hat 2026; khoi tao He tu default_rng(2026), bias 0.
Phep tinh FP32 tung mau giong MlpHead::step (Rust):
  a=W1 z+b1; h=relu(a); s=W2 h+b2; p=softmax(s-max); g=p-y; gh=(W2^T g)*[a>0] (W2 cu)
  W2-=lr g h^T; b2-=lr g; W1-=lr gh z^T; b1-=lr gh
Dau ra moi fold: <out>/<fold>/mlp_w0.bin (W1[8][16], b1[8], W2[3][8], b2[3], f32 LE)
va fixture doi chieu 12 buoc cho fold C (fixtures/mlp_parity12.csv). Log [MLP][...].
"""
import argparse
import hashlib
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from pretrain_head import quantize, ba_bearing_class, TRAIN_BEARINGS, SRC  # noqa: E402
from make_feature_csv import UNIFORM_SCALE  # noqa: E402
from make_val_folds import FOLDS  # noqa: E402

H = 8  # mac dinh; doi bang --hidden (vong 4: 16)
F32 = np.float32


def log(tag, msg):
    print(f"[MLP][{tag}] {msg}", flush=True)


def init(seed):
    rng = np.random.default_rng(seed)
    W1 = (rng.standard_normal((H, 16)) * np.sqrt(2 / 16)).astype(F32)
    W2 = (rng.standard_normal((3, H)) * np.sqrt(2 / H)).astype(F32)
    return {"W1": W1, "b1": np.zeros(H, F32), "W2": W2, "b2": np.zeros(3, F32)}


def step(P, z_i8, y, lr):
    z = z_i8.astype(F32) * F32(UNIFORM_SCALE)
    a = P["W1"] @ z + P["b1"]
    h = np.maximum(a, F32(0))
    s = P["W2"] @ h + P["b2"]
    e = np.exp(s - s.max())
    p = e / e.sum()
    g = p.copy()
    g[y] -= F32(1)
    gh = (P["W2"].T @ g) * (a > 0)
    P["W2"] -= F32(lr) * np.outer(g, h).astype(F32)
    P["b2"] -= F32(lr) * g
    P["W1"] -= F32(lr) * np.outer(gh, z).astype(F32)
    P["b1"] -= F32(lr) * gh


def predict(P, Z):
    z = Z.astype(F32) * F32(UNIFORM_SCALE)
    h = np.maximum(z @ P["W1"].T + P["b1"], 0)
    return np.argmax(h @ P["W2"].T + P["b2"], axis=1)


def blob(P):
    v = np.concatenate([P["W1"].ravel(), P["b1"], P["W2"].ravel(), P["b2"]]).astype("<f4")
    return v.tobytes()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--train", default=os.path.join(HERE, "..", "data", "train.npz"))
    ap.add_argument("--norm-csv", default=os.path.join(HERE, "fixtures", "feature_norm.csv"))
    ap.add_argument("--out", default=os.path.join(HERE, "fixtures_folds"))
    ap.add_argument("--epochs", type=int, default=5)
    ap.add_argument("--lr", type=float, default=0.05)
    ap.add_argument("--seed", type=int, default=2026)
    ap.add_argument("--hidden", type=int, default=8)
    ap.add_argument("--drop-feat", default="", help="T10 muc 17: chi so dac trung dat = 0 (vd 0,12)")
    a = ap.parse_args()
    global H
    H = a.hidden
    fname = "mlp_w0.bin" if H == 8 else f"mlp{H}_w0.bin"
    d = np.load(a.train)
    bear, cond, rec, y = d["bearing"].astype(str), d["condition"].astype(str), d["record"].astype(int), d["y"].astype(int)
    ref = np.loadtxt(a.norm_csv, delimiter=",", skiprows=1)
    Z = quantize(d["X"], ref[:, 1], ref[:, 2])
    for k in [int(x) for x in a.drop_feat.split(",") if x]:
        Z[:, k] = 0  # bo dac trung: dau vao 0 -> cot trong so khong dong gop, khong cap nhat
    plan = {k: [x for x in TRAIN_BEARINGS if x not in v] for k, v in FOLDS.items()}
    plan["C"] = list(TRAIN_BEARINGS)
    for name, w0b in plan.items():
        tr = np.isin(bear, w0b) & (cond == SRC) & (rec <= 16)
        mon = np.isin(bear, w0b) & (cond == SRC) & (rec >= 17)
        P = init(a.seed)
        rng = np.random.default_rng(a.seed)
        idx = np.where(tr)[0]
        for _ in range(a.epochs):
            for i in rng.permutation(idx):
                step(P, Z[i], y[i], a.lr)
        if not all(np.all(np.isfinite(v)) for v in P.values()):
            raise SystemExit("[MLP][ERROR] W0 khong huu han")
        ba = ba_bearing_class(bear[mon], y[mon], predict(P, Z[mon]))
        os.makedirs(os.path.join(a.out, name), exist_ok=True)
        b = blob(P)
        with open(os.path.join(a.out, name, fname), "wb") as f:
            f.write(b)
        log("WRITE", f"fold={name} o_w0={w0b} n={len(idx)} ba_theo_doi_N15={ba:.2f} bytes={len(b)} sha={hashlib.sha256(b).hexdigest()[:12]}")
        if name == "C" and H == 8:
            pick = []
            for c in range(3):
                pick += np.where(mon & (y == c))[0][:4].tolist()
            P2 = {k: v.copy() for k, v in P.items()}
            with open(os.path.join(HERE, "fixtures", "mlp_parity12.csv"), "w") as f:
                f.write("kind,label," + ",".join(f"v{k}" for k in range(16)) + "\n")
                for i in pick:
                    step(P2, Z[i], y[i], a.lr)
                    f.write(f"z,{y[i]}," + ",".join(str(int(v)) for v in Z[i]) + "\n")
                fin = np.frombuffer(blob(P2), dtype="<u4")
                for k in range(0, len(fin), 16):
                    f.write("p,-1," + ",".join(str(int(v)) for v in fin[k:k + 16]) + "\n")
            log("PARITY", f"12 buoc tu W0 fold C -> fixtures/mlp_parity12.csv ({len(fin)} tham so)")


if __name__ == "__main__":
    main()
