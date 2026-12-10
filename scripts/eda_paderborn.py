#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Hang muc B - kham pha du lieu (tai lieu 3 muc 4.1): dang song, RMS va he so dinh, pho Welch,
ban do nhiet 16 dac trung.

CHI doc 8 o train + 3 o chon cau hinh (pc/config_lock.json "splits"); 6 o kiem thu bi loai
ngay tu dau (assert), de EDA khong mo tap kiem thu.

Dung:  python3 -I scripts/eda_paderborn.py [--records 1-20]
Ra:    docs/figs/eda/eda_{dang_song,rms_he_so_dinh,welch,nhiet_dac_trung}.png
       logs/B_eda_tom_tat.csv (bang so cho moi hinh: o, dieu kien, lop, so cua so, RMS, he so dinh)
Log prefix [EDA][...].
"""
import argparse
import csv
import json
import os

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import scipy.io as sio
from matplotlib.colors import LinearSegmentedColormap
from scipy.signal import welch

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RAW = os.path.join(ROOT, "pc/data/paderborn_vibdata/PU_raw/PU")
FIG = os.path.join(ROOT, "docs/figs/eda")
FS, WIN = 64000, 1024
CONDS = ["N15_M07_F10", "N09_M07_F10"]
COND_TXT = {"N15_M07_F10": "1500 vg/ph", "N09_M07_F10": "900 vg/ph"}
CLS_TXT = ["K (lanh)", "KI (vong trong)", "KA (vong ngoai)"]
# Bang mau phan loai da kiem (validate_palette: CVD dE 12.6, PASS); thu tu co dinh K, KI, KA
CLS_COL = ["#257de0", "#f47230", "#00b894"]
FEAT = ["mean", "std", "rms", "peak", "p2p", "skew", "kurt", "crest", "band0", "band1", "band2", "band3",
        "rms/mean", "peak/|x|", "peak/rms2", "entropy"]


def log(tag, msg):
    print(f"[EDA][{tag}] {msg}", flush=True)


def cls_of(b):
    return 0 if b.startswith("K0") else (1 if b.startswith("KI") else 2)


def load_vib(bearing, cond, rec):
    stem = f"{cond}_{bearing}_{rec}"
    m = sio.loadmat(os.path.join(RAW, bearing, stem + ".mat"))
    s = m[stem][0, 0]
    for ch in s["Y"][0]:
        if ch["Name"][0] == "vibration_1":
            return ch["Data"].ravel().astype(np.float64)
    raise SystemExit(f"[EDA][ERROR] khong co vibration_1 trong {stem}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--records", default="1-20")
    a = ap.parse_args()
    lo, hi = (int(x) for x in a.records.split("-"))
    sp = json.load(open(os.path.join(ROOT, "pc/config_lock.json")))["splits"]
    bearings = sp["train"] + sp["config"]
    assert not set(bearings) & set(sp["test"]), "EDA khong duoc cham o kiem thu"
    log("START", f"o={bearings} ban_ghi={lo}-{hi} (loai {sp['test']})")
    os.makedirs(FIG, exist_ok=True)

    stats, psd, wave = [], {}, {}
    for b in bearings:
        c = cls_of(b)
        for cond in CONDS:
            rms_l, cr_l, p_l = [], [], []
            for r in range(lo, hi + 1):
                try:
                    x = load_vib(b, cond, r)
                except FileNotFoundError:
                    continue
                n = len(x) // WIN
                w = x[: n * WIN].reshape(n, WIN)
                w = w[w.var(axis=1) > 1e-12]
                rms = np.sqrt((w ** 2).mean(axis=1))
                rms_l.append(rms)
                cr_l.append(np.abs(w).max(axis=1) / rms)
                f, p = welch(x, fs=FS, nperseg=4096)
                p_l.append(p)
                if r == lo and (c, cond) not in wave:
                    wave[(c, cond)] = (b, x[: FS // 10])
            if not rms_l:
                log("WARN", f"thieu du lieu {b} {cond}")
                continue
            rms, cr = np.concatenate(rms_l), np.concatenate(cr_l)
            psd.setdefault((c, cond), []).append(np.mean(p_l, axis=0))
            stats.append((b, cond, c, len(rms), rms, cr))
            log("O", f"{b} {cond} lop={c} cua_so={len(rms)} rms={rms.mean():.4f} he_so_dinh={cr.mean():.2f}")

    with open(os.path.join(ROOT, "logs/B_eda_tom_tat.csv"), "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(["bearing", "condition", "class", "n_windows", "rms_mean", "rms_sd", "crest_mean", "crest_sd"])
        for b, cond, c, n, rms, cr in stats:
            wr.writerow([b, cond, c, n, f"{rms.mean():.5f}", f"{rms.std():.5f}", f"{cr.mean():.3f}", f"{cr.std():.3f}"])

    plt.rcParams.update({"font.size": 8, "axes.spines.top": False, "axes.spines.right": False,
                         "axes.edgecolor": "#888888", "axes.grid": True, "grid.color": "#e6e6e6", "grid.linewidth": 0.6})

    # 1. Dang song 0,1 s: hang = lop, cot = toc do
    fig, ax = plt.subplots(3, 2, figsize=(7, 5), sharex=True, sharey=True)
    t = np.arange(FS // 10) / FS * 1000
    for c in range(3):
        for j, cond in enumerate(CONDS):
            b, x = wave[(c, cond)]
            ax[c, j].plot(t, x, color=CLS_COL[c], lw=0.5)
            ax[c, j].set_title(f"{CLS_TXT[c]} - {b} - {COND_TXT[cond]}", fontsize=8)
    for j in range(2):
        ax[2, j].set_xlabel("thoi gian (ms)")
    for c in range(3):
        ax[c, 0].set_ylabel("gia toc")
    fig.suptitle("Dang song rung 0,1 s dau ban ghi dau tien (o train/cau hinh)", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(FIG, "eda_dang_song.png"), dpi=200)
    plt.close(fig)

    # 2. RMS va he so dinh theo o (hop), hai toc do canh nhau; hai hinh con, moi hinh mot truc
    fig, ax = plt.subplots(2, 1, figsize=(7, 5), sharex=True)
    labels = [f"{b}\n{COND_TXT[cond]}" for b, cond, *_ in stats]
    for k, (name, idx) in enumerate([("RMS cua so", 4), ("He so dinh (peak/RMS)", 5)]):
        bp = ax[k].boxplot([s[idx] for s in stats], showfliers=False, widths=0.6, patch_artist=True)
        for patch, s in zip(bp["boxes"], stats):
            patch.set_facecolor(CLS_COL[s[2]])
            patch.set_alpha(0.85 if s[1] == CONDS[0] else 0.45)
            patch.set_edgecolor("white")
        for med in bp["medians"]:
            med.set_color("#333333")
        ax[k].set_ylabel(name)
    ax[1].set_xticks(range(1, len(stats) + 1), labels, rotation=90, fontsize=6)
    handles = [plt.Rectangle((0, 0), 1, 1, color=CLS_COL[c]) for c in range(3)]
    ax[0].legend(handles, CLS_TXT, loc="lower left", bbox_to_anchor=(0, 1.0), ncol=3, fontsize=7, frameon=False)
    fig.suptitle("RMS va he so dinh theo o va toc do (dam = 1500, nhat = 900 vg/ph; cua so 1024 mau)", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(FIG, "eda_rms_he_so_dinh.png"), dpi=200)
    plt.close(fig)

    # 3. Pho Welch trung binh theo lop, mot hinh con moi toc do
    fig, ax = plt.subplots(1, 2, figsize=(7, 3), sharey=True)
    for j, cond in enumerate(CONDS):
        for c in range(3):
            p = np.mean(psd[(c, cond)], axis=0)
            ax[j].semilogy(f / 1000, p, color=CLS_COL[c], lw=1.0, label=CLS_TXT[c])
        ax[j].set_title(COND_TXT[cond], fontsize=8)
        ax[j].set_xlabel("tan so (kHz)")
    ax[0].set_ylabel("PSD (Welch, nperseg 4096)")
    ax[1].legend(fontsize=7, frameon=False)
    fig.suptitle("Pho Welch trung binh theo lop (o train/cau hinh)", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(FIG, "eda_welch.png"), dpi=200)
    plt.close(fig)

    # 4. Ban do nhiet 16 dac trung (INT8 da chuan hoa, z-score theo cot) theo o x toc do
    rows = []
    for p in ["fixtures_folds/V1/features.csv", "fixtures_folds/V2/features.csv", "fixtures_folds/V3/features.csv",
              "fixtures_val/features_val.csv"]:
        with open(os.path.join(ROOT, "pc/pc-sim", p)) as fh:
            for r in csv.DictReader(fh):
                if r["bearing"] in bearings:
                    rows.append((r["bearing"], r["condition"], [int(r[f"z{i}"]) for i in range(16)]))
    keys = sorted({(b, c) for b, c, _ in rows}, key=lambda k: (cls_of(k[0]), k[0], CONDS.index(k[1])))
    M = np.array([np.mean([z for b, c, z in rows if (b, c) == k], axis=0) for k in keys])
    Mz = (M - M.mean(axis=0)) / (M.std(axis=0) + 1e-9)
    cmap = LinearSegmentedColormap.from_list("xanh_do", ["#1757ac", "#efefef", "#c4314b"])
    fig, ax = plt.subplots(figsize=(7, 4.5))
    im = ax.imshow(Mz, cmap=cmap, vmin=-2.5, vmax=2.5, aspect="auto")
    ax.set_xticks(range(16), FEAT, rotation=60, fontsize=7)
    ax.set_yticks(range(len(keys)), [f"{b} {COND_TXT[c]}" for b, c in keys], fontsize=6)
    ax.grid(False)
    fig.colorbar(im, ax=ax, label="z-score theo dac trung (trung binh o)")
    fig.suptitle("16 dac trung INT8: trung binh theo o x toc do, chuan hoa theo cot", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(FIG, "eda_nhiet_dac_trung.png"), dpi=200)
    plt.close(fig)
    with open(os.path.join(ROOT, "logs/B_eda_nhiet_dac_trung.csv"), "w", newline="") as fh:
        wr = csv.writer(fh)
        wr.writerow(["bearing", "condition"] + FEAT)
        for k, v in zip(keys, M):
            wr.writerow(list(k) + [f"{x:.3f}" for x in v])
    log("DONE", f"4 hinh -> {FIG}; bang -> logs/B_eda_tom_tat.csv, logs/B_eda_nhiet_dac_trung.csv")


if __name__ == "__main__":
    main()
