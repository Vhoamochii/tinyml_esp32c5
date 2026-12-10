#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Hang muc B - do thi giai thich muc quen (tai lieu 3 muc 4.2-4.3), bang theo o (tai lieu 4 muc 5),
chi so phuc hoi D16 va quy tac P = lambda*d (de cuong 1 muc 3.3).

Doc pc/pc-sim/results/b_*.csv (b_analysis detail / prule). Mac dinh dung 4 fold; --sfx _test cho
ket qua tap kiem thu (chi khi da chay b_analysis detail test sau t7b-lock).
Ra: docs/figs/b/*.png va docs/B_bang_hang_muc_B{sfx}.md. Log prefix [BPLOT][...].
"""
import argparse
import os

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import matplotlib.ticker
import numpy as np
import pandas as pd
from matplotlib.colors import LinearSegmentedColormap

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RES = os.path.join(ROOT, "pc/pc-sim/results")
CLS_TXT = ["K", "KI", "KA"]
CLS_COL = ["#257de0", "#f47230", "#00b894"]  # da kiem validate_palette (PASS)
POL_COL = {"san_mem_M4b": "#257de0", "P_lambda_d95": "#f47230", "P_lambda_dtb": "#00b894"}
POL_TXT = {"san_mem_M4b": "sàn mềm (M4b)", "P_lambda_d95": "P = λ(d95+1) = 9", "P_lambda_dtb": "P = λ(dTB+1) = 5"}
HEAD = "Q3i_int"


def log(tag, msg):
    print(f"[BPLOT][{tag}] {msg}", flush=True)


def style():
    plt.rcParams.update({"font.size": 8, "axes.spines.top": False, "axes.spines.right": False,
                         "axes.edgecolor": "#888888", "axes.grid": True, "grid.color": "#e6e6e6", "grid.linewidth": 0.6})


def md_table(df, floatfmt=2):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for _, r in df.iterrows():
        out.append("| " + " | ".join(f"{v:.{floatfmt}f}" if isinstance(v, float) else str(v) for v in r) + " |")
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sfx", default="")
    a = ap.parse_args()
    sfx = a.sfx
    fig_dir = os.path.join(ROOT, "docs/figs/b")
    os.makedirs(fig_dir, exist_ok=True)
    style()
    md = [f"# Hạng mục B - bảng và đồ thị{' (tập kiểm thử)' if sfx else ' (4 fold V1/V2/V3/C)'}", "",
          f"Nguồn: `pc/pc-sim/results/b_*{sfx}.csv`, sinh bởi `b_analysis` và `scripts/b_plots.py`. "
          f"Head triển khai Q3i (Case 3/3r), M4b, 5 hạt giống × 2 lịch nhãn.", ""]

    # --- Bang 1: ket qua theo tung o (BA moi tren N09 + recall tap cham quen truoc/sau)
    pb = pd.read_csv(os.path.join(RES, f"b_per_bearing{sfx}.csv"))
    pb = pb[pb["head"] == HEAD]
    piv = pb.groupby(["fold", "bearing", "cls", "phase"]).recall.mean().unstack("phase").reset_index()
    piv["quen_diem"] = piv["quen_truoc"] - piv["quen_sau"]
    piv["lop"] = piv["cls"].map(lambda c: CLS_TXT[int(c)])
    t1 = piv[["fold", "bearing", "lop", "moi_N09", "quen_truoc", "quen_sau", "quen_diem"]].rename(columns={
        "fold": "Fold", "bearing": "Ổ", "lop": "Lớp", "moi_N09": "Recall mới 900 vòng/phút (%)", "quen_truoc": "Recall cũ trước (%)",
        "quen_sau": "Recall cũ sau (%)", "quen_diem": "Quên (điểm)"})
    md += ["## Bảng theo từng ổ", "", "Trung bình 10 lượt (5 hạt giống × 2 lịch). Recall cũ chấm trên N15, bản ghi 17-20.", "",
           md_table(t1), ""]

    # --- Hinh 1: ma tran nham lan truoc/sau (gop moi fold, hat giong, lich), chuan hoa theo hang
    cm = pd.read_csv(os.path.join(RES, f"b_confusion{sfx}.csv"))
    cm = cm[cm["head"] == HEAD]
    folds = sorted(cm.fold.unique())
    fig, ax = plt.subplots(len(folds), 2, figsize=(4.6, 2.0 * len(folds)), squeeze=False)
    cmap = LinearSegmentedColormap.from_list("xanh", ["#ffffff", "#cce3fd", "#519ced", "#1757ac", "#0e3d7e"])
    for i, f in enumerate(folds):
        for j, ph in enumerate(["truoc", "sau"]):
            m = cm[(cm.fold == f) & (cm.phase == ph)].groupby(["true", "pred"])["count"].sum().unstack().reindex(
                index=range(3), columns=range(3)).fillna(0).values
            mp = 100 * m / np.maximum(m.sum(axis=1, keepdims=True), 1)
            ax[i, j].imshow(mp, cmap=cmap, vmin=0, vmax=100)
            for t in range(3):
                for p in range(3):
                    ax[i, j].text(p, t, f"{mp[t, p]:.1f}", ha="center", va="center", fontsize=7,
                                  color="white" if mp[t, p] > 55 else "#222222")
            ax[i, j].set_xticks(range(3), CLS_TXT)
            ax[i, j].set_yticks(range(3), CLS_TXT)
            ax[i, j].grid(False)
            ax[i, j].set_title(f"{f} - {'trước' if ph == 'truoc' else 'sau'} đổi tốc độ", fontsize=8)
            if j == 0:
                ax[i, j].set_ylabel("lớp thật")
            if i == len(folds) - 1:
                ax[i, j].set_xlabel("dự đoán")
    fig.suptitle("Ma trận nhầm lẫn trên tập chấm quên (% theo hàng)", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(fig_dir, f"b_nham_lan{sfx}.png"), dpi=200)
    plt.close(fig)

    # --- Hinh 2: ghep cap theo o (recall cu truoc -> sau), moi fold mot hinh con
    fig, ax = plt.subplots(1, len(folds), figsize=(1.8 * len(folds), 2.8), sharey=True, squeeze=False)
    for i, f in enumerate(folds):
        d = piv[piv.fold == f]
        ylab, gap = [], 0.35  # tach nhan gan nhau (tranh chong chu)
        for _, r in d.sort_values("quen_sau").iterrows():
            c = int(r["cls"])
            ax[0, i].plot([0, 1], [r["quen_truoc"], r["quen_sau"]], color=CLS_COL[c], lw=1.5, marker="o", ms=4)
            y = r["quen_sau"] if not ylab or r["quen_sau"] - ylab[-1] >= gap else ylab[-1] + gap
            ylab.append(y)
            ax[0, i].text(1.05, y, r["bearing"], fontsize=6, va="center")
        ax[0, i].set_xticks([0, 1], ["trước", "sau"])
        ax[0, i].set_xlim(-0.2, 1.5)
        ax[0, i].set_title(f, fontsize=8)
    ax[0, 0].set_ylabel("recall 1.500 vòng/phút (%)")
    handles = [plt.Line2D([0], [0], color=CLS_COL[c], lw=1.5, marker="o") for c in range(3)]
    fig.legend(handles, CLS_TXT, loc="lower center", ncol=3, fontsize=7, frameon=False)
    fig.suptitle("Recall cũ theo ổ trước và sau đổi tốc độ (TB 10 lượt)", fontsize=9)
    fig.tight_layout(rect=(0, 0.06, 1, 1))
    fig.savefig(os.path.join(fig_dir, f"b_ghep_cap_o{sfx}.png"), dpi=200)
    plt.close(fig)

    # --- Hinh 3: so mau 1500 vg/ph con trong R theo so mau 900 vg/ph da den
    rt = pd.read_csv(os.path.join(RES, f"b_rtrace{sfx}.csv"))
    rt = rt[rt["head"] == HEAD]
    g = rt.groupby(["fold", "n09_seen"]).r_old_n15.agg(["mean", "min", "max"]).reset_index()
    fig, ax = plt.subplots(figsize=(4.6, 2.8))
    for k, f in enumerate(folds):
        d = g[g.fold == f]
        ax.plot(d.n09_seen, d["mean"], lw=2, color=["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac"][k % 5], label=f)
    ax.set_xlabel("số mẫu 900 vòng/phút đã đến sau đổi tốc độ")
    ax.set_ylabel("ô R còn mẫu 1.500 vòng/phút")
    ax.set_ylim(0, 85)
    ax.legend(fontsize=7, frameon=False, title="fold", title_fontsize=7)
    ax.set_title("R reservoir 80 ô: mẫu tốc độ cũ còn lại (TB 10 lượt; 4 fold trùng nhau)", fontsize=9)
    fig.tight_layout()
    fig.savefig(os.path.join(fig_dir, f"b_R_con_N15{sfx}.png"), dpi=200)
    plt.close(fig)
    tr = g.pivot(index="n09_seen", columns="fold", values="mean")
    pick = [x for x in [0, 1000, 2000, 5000, 10000, 15000] if x in tr.index]
    md += ["## Số ô R còn mẫu 1.500 vòng/phút theo số mẫu 900 vòng/phút đã đến", "",
           md_table(tr.loc[pick].reset_index().rename(columns={"n09_seen": "Mẫu 900 vòng/phút đã đến"}), 1), ""]

    # --- Bang 2: chi so phuc hoi D16
    rc = pd.read_csv(os.path.join(RES, f"b_recovery{sfx}.csv"))
    for c in ["recovery_first", "recovery_sus"]:
        rc[c] = pd.to_numeric(rc[c], errors="coerce")
    t2 = rc.groupby(["head", "fold"]).agg(
        ba_truoc=("ba_before", "mean"), quen=("forget", "mean"), ba_moi=("ba_new", "mean"),
        phuc_hoi_lan_dau=("recovery_first", "median"), phuc_hoi_ben_vung=("recovery_sus", "median"),
        luot_khong_ben_vung=("recovery_sus", lambda s: int(s.isna().sum()))).reset_index()
    md += ["## Chỉ số phục hồi sau đổi tốc độ (D16)", "",
           "Số mẫu 900 vòng/phút (trung vị 10 lượt) đến khi BA cửa sổ trượt 60 mẫu lần đầu ≥ BA cũ trước đổi tốc độ; "
           "bền vững = 10 cửa sổ liên tiếp đạt ngưỡng (định nghĩa của `stream_runner` cũ, E1b/E1e).", "",
           md_table(t2.rename(columns={"head": "Head", "fold": "Fold", "ba_truoc": "BA cũ trước (%)", "quen": "Quên (điểm)", "ba_moi": "BA mới (%)", "phuc_hoi_lan_dau": "Phục hồi lần đầu (mẫu)", "phuc_hoi_ben_vung": "Phục hồi bền vững (mẫu)", "luot_khong_ben_vung": "Lượt không bền vững"})), ""]

    # --- Quy tac P (chi khi co b_prule.csv, chi cho fold)
    pp = os.path.join(RES, "b_prule.csv")
    if not sfx and os.path.exists(pp):
        p = pd.read_csv(pp)
        t3 = p.groupby(["K", "policy"]).agg(ba_moi=("ba_new", "mean"), quen=("forget", "mean"), quen_max_fold=("forget", "max"),
                                            nhan_mat=("miss", "mean"), q_drops=("q_drops", "mean"), peak_p=("peak_p", "max")).reset_index()
        md += ["## Quy tắc chia P = λ × d (đề cương 1, mục 3.3), vùng nhớ chịu áp lực", "",
               "Chia cứng P + Q ≤ K − b, b = K − P_mục − Q (Q = max(2, K/5)), R reservoir trong b ô; λ = 1 nhãn/bước, "
               "d quan sát: P95 = 8, trung bình = 4. Trung bình 4 fold × 10 lượt.", "", md_table(t3.assign(policy=t3.policy.map(POL_TXT)).rename(columns={"policy": "Chính sách", "ba_moi": "BA mới (%)", "quen": "Quên (điểm)", "quen_max_fold": "Quên lớn nhất (điểm)", "nhan_mat": "Nhãn mất", "q_drops": "Loại ở Q", "peak_p": "P đỉnh"})), ""]
        fig, ax = plt.subplots(figsize=(4.6, 2.8))
        gg = p.groupby(["policy", "K"]).forget.mean().reset_index()
        for pol in ["san_mem_M4b", "P_lambda_d95", "P_lambda_dtb"]:
            d = gg[gg.policy == pol]
            ax.plot(d.K, d.forget, marker="o", ms=5, lw=2, color=POL_COL[pol], label=POL_TXT[pol])
        ax.set_xscale("log")
        ax.set_xticks([16, 24, 48, 100], ["16", "24", "48", "100"])
        ax.xaxis.set_minor_formatter(matplotlib.ticker.NullFormatter())
        ax.set_xlabel("K (số ô vùng nhớ)")
        ax.set_ylabel("mức quên (điểm %)")
        ax.legend(fontsize=7, frameon=False)
        ax.set_title("Mức quên theo K: sàn mềm so với P = λ × d (TB 4 fold)", fontsize=9)
        fig.tight_layout()
        fig.savefig(os.path.join(fig_dir, "b_quy_tac_P.png"), dpi=200)
        plt.close(fig)

    out = os.path.join(ROOT, f"docs/B_bang_hang_muc_B{sfx}.md")
    with open(out, "w") as fh:
        fh.write("\n".join(md) + "\n")
    log("DONE", f"hinh -> {fig_dir}; bang -> {out}")


if __name__ == "__main__":
    main()
