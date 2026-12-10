#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T10: chan doan suc chua mo hinh truoc khi sang tiny deep learning (chi dung fold kiem dinh,
khong doc o kiem thu). Tran tren "hoc dong thoi" (offline, ca hai toc do cung luc):
  hoc: ban ghi 1-16 cua N15 va N09; danh gia: ban ghi 17-20 tung toc do.
So sanh: tuyen tinh 16->3 (nhu head hien tai) va MLP 16->H->3 (ReLU), H in {8, 16, 32}.
Neu tuyen tinh da dat BA cao o ca hai toc do -> van de nam o dong luc hoc tuan tu,
khong o suc chua; neu chi MLP dat -> co ly do sang mo hinh sau hon.
Cung SGD tung mau, lr 0.05, 5 epoch, hat 2026 (nhu T3). Log prefix [CAP][...].
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from pretrain_head import ba_bearing_class  # noqa: E402
from make_feature_csv import UNIFORM_SCALE  # noqa: E402

FOLDS = {"V1": "fixtures_folds/V1/features.csv", "V2": "fixtures_folds/V2/features.csv",
         "V3": "fixtures_folds/V3/features.csv", "C": "fixtures_val/features_val.csv"}


def load(path):
    d = np.genfromtxt(path, delimiter=",", names=True, dtype=None, encoding=None)
    Z = np.stack([d[f"z{k}"] for k in range(16)], axis=1).astype(np.float32) * np.float32(UNIFORM_SCALE)
    return Z, d["class"].astype(int), d["condition"].astype(str), d["record"].astype(int), d["bearing"].astype(str)


def train(Z, y, H, seed, epochs=5, lr=0.05):
    rng = np.random.default_rng(seed)
    if H == 0:
        P = {"W": np.zeros((3, 16), np.float32), "b": np.zeros(3, np.float32)}
    else:
        P = {"W1": (rng.standard_normal((H, 16)) * np.sqrt(2 / 16)).astype(np.float32), "b1": np.zeros(H, np.float32),
             "W2": (rng.standard_normal((3, H)) * np.sqrt(2 / H)).astype(np.float32), "b2": np.zeros(3, np.float32)}
    for _ in range(epochs):
        for i in rng.permutation(len(y)):
            x = Z[i]
            if H == 0:
                s = P["W"] @ x + P["b"]
            else:
                h = np.maximum(P["W1"] @ x + P["b1"], 0)
                s = P["W2"] @ h + P["b2"]
            p = np.exp(s - s.max())
            p /= p.sum()
            g = p.copy()
            g[y[i]] -= 1
            if H == 0:
                P["W"] -= lr * np.outer(g, x)
                P["b"] -= lr * g
            else:
                gh = (P["W2"].T @ g) * (h > 0)
                P["W2"] -= lr * np.outer(g, h)
                P["b2"] -= lr * g
                P["W1"] -= lr * np.outer(gh, x)
                P["b1"] -= lr * gh
    return P


def predict(P, Z):
    if "W" in P:
        return np.argmax(Z @ P["W"].T + P["b"], axis=1)
    h = np.maximum(Z @ P["W1"].T + P["b1"], 0)
    return np.argmax(h @ P["W2"].T + P["b2"], axis=1)


def main():
    print("[CAP][START] tran tren hoc dong thoi; hoc ban ghi 1-16 (N15+N09), danh gia ban ghi 17-20", flush=True)
    for name, path in FOLDS.items():
        Z, y, cond, rec, bear = load(os.path.join(HERE, path))
        tr = rec <= 16
        for H in (0, 8, 16, 32):
            P = train(Z[tr], y[tr], H, 2026)
            out = []
            for c in ("N15_M07_F10", "N09_M07_F10"):
                m = (~tr) & (cond == c)
                out.append(ba_bearing_class(bear[m], y[m], predict(P, Z[m])))
            npar = 51 if H == 0 else 16 * H + H + 3 * H + 3
            print(f"[CAP][RES] fold={name} mo_hinh={'tuyen_tinh' if H == 0 else f'MLP_H{H}'} tham_so={npar} "
                  f"BA_N15={out[0]:.2f} BA_N09={out[1]:.2f} trung_binh={(out[0] + out[1]) / 2:.2f}", flush=True)
    print("[CAP][DONE]")


if __name__ == "__main__":
    main()
