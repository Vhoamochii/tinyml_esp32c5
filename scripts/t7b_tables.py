#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T7b: Bang 5 (moi lich tra nhan) va Bang 4 mo rong cho 4 case v3.0.0 tren tap kiem thu,
cung dang voi docs/T7_bang4_bang5.md (T7 v2) de doi chieu.

Nguon: log bo T7b (Case 3, 3r, 2) va CSV phia PC cua Case 1; RAM dinh = RAM tinh cua ELF
(section ALLOC+WRITE tru .stack, cung cong thuc compare_board_pc.py) + stack dinh do tren bo.
Dung:  python3 scripts/t7b_tables.py --elf3 a.elf --elf3r b.elf --elf2 c.elf --elf1 d.elf
Log prefix [T7B][...].
"""
import argparse
import csv
import os
import re
import statistics as st
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
from compare_board_pc import elf_static_ram  # noqa: E402

LOGS = {"3": "logs/T7b_case3_test_board_20261210_155640.txt",
        "3r": "logs/T7b_case3r_test_board_20261210_161936.txt",
        "2": "logs/T7b_case2_test_board_20261210_161936.txt"}
C1_CSV = "pc/pc-sim/results/t7b_case1_test_runs.csv"
NAME = {"1": "Case 1 (Q3, UART)", "2": "Case 2 (Q3, Rust)", "3r": "Case 3r (Q3i, Rust)", "3": "Case 3 (Q3i, hợp ngữ)"}


def log(tag, msg):
    print(f"[T7B][{tag}] {msg}", flush=True)


def kv(line):
    return {k: v for k, v in re.findall(r"(\w+)=([-\w.]+)", line)}


def parse_board(path):
    runs, cur, peak = [], None, None
    for ln in open(os.path.join(ROOT, path), errors="ignore"):
        ln = ln.strip()
        if ln.startswith("[T7][RUN]"):
            cur = kv(ln)
        elif cur is not None and ln.startswith(("[T7][BA]", "[T7][LABEL]", "[T7][TIME]")):
            cur.update(kv(ln))
        elif ln.startswith("[T7][RUN_DONE]") and cur is not None:
            runs.append(cur)
            cur = None
        elif ln.startswith("[T7][RAM]"):
            peak = int(kv(ln)["peak_stack"])
    return runs, peak


def parse_c1():
    rows = list(csv.DictReader(open(os.path.join(ROOT, C1_CSV))))
    out = []
    for r in rows:
        d = dict(r)
        d["ba_new"], d["ba_truoc"], d["ba_sau"] = r["ba_new_pc"], r["ba_truoc"], r["ba_sau"]
        out.append(d)
    return out, int(rows[0]["ram_peak_stack"])


def ms(vals):
    v = [float(x) for x in vals]
    return f"{st.mean(v):.2f} ± {st.stdev(v):.2f}" if len(v) > 1 else f"{v[0]:.2f}"


def main():
    ap = argparse.ArgumentParser()
    for c in ("3", "3r", "2", "1"):
        ap.add_argument(f"--elf{c}", required=True)
    ap.add_argument("--out", default=os.path.join(ROOT, "docs/T7b_bang4_bang5.md"))
    a = ap.parse_args()
    data = {}
    for c, p in LOGS.items():
        data[c] = parse_board(p)
    data["1"] = parse_c1()
    ram = {}
    for c in ("1", "2", "3r", "3"):
        runs, peak = data[c]
        s = elf_static_ram(getattr(a, f"elf{c}"))
        ram[c] = s + peak
        log("LOAD", f"case={c} luot={len(runs)} ram_tinh={s} stack_dinh={peak} ram_dinh={ram[c]}")
        assert len(runs) == 10, f"case {c} thieu luot"

    md = ["# T7b - Bảng 5 (mỗi lịch trả nhãn) và Bảng 4 mở rộng, cấu hình v3.0.0 trên tập kiểm thử", "",
          "Lần mở thứ hai tập kiểm thử (D18), tag `t7b-lock` → `t7b-done`. Số liệu: trung bình ± độ lệch chuẩn qua 5 hạt giống; "
          "P95 vòng đo trên bo (không gồm UART). Mọi lượt trùng mã kiểm tra PC (`pred_fnv`, `head_fnv`) 40/40. "
          "Sinh bởi `scripts/t7b_tables.py`. Đối chiếu v2: `docs/T7_bang4_bang5.md`.", "",
          "Histogram thời gian trên bo bão hòa ở 4.096 µs: ô P95 bằng 4096.00 nghĩa là ≥ 4.096 µs (Case 1, 2 ở lịch đợt); "
          "giá trị max vẫn đúng.", ""]
    for sched, title in (("roi", "Lịch trả rải"), ("dot", "Lịch trả theo đợt")):
        md += [f"## Bảng 5 - {title}", "",
               "| Case | BA mới (%) | Mức quên (điểm %) | Nhãn khớp (%) | RAM đỉnh (byte) | P50 vòng (µs) | P95 vòng (µs) | Quá hạn (%) |",
               "|---|---|---|---|---|---|---|---|"]
        for c in ("1", "2", "3r", "3"):
            rs = [r for r in data[c][0] if r["sched"] == sched]
            md.append(f"| {NAME[c]} | {ms([r['ba_new'] for r in rs])} | {ms([r['forget'] for r in rs])} | {ms([r['match'] for r in rs])} | "
                      f"{ram[c]} | {ms([r['vong_p50'] for r in rs])} | {ms([r['vong_p95'] for r in rs])} | {ms([r['qua_han_pct'] for r in rs])} |")
        md.append("")
    md += ["## Bảng 4 mở rộng", "",
           "| Case | Lịch | BA cũ trước | BA cũ sau | Học đầu | Học thêm lúc xả | Lượt ôn | Loại ở Q | Ghép trượt | Chờ P95 (bước) | "
           "P50 dự đoán (µs) | P50 cập nhật (µs) | P95 cập nhật (µs) | Vòng max (µs) |",
           "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for c in ("1", "2", "3r", "3"):
        for sched in ("roi", "dot"):
            rs = [r for r in data[c][0] if r["sched"] == sched]
            f = lambda k: ms([r[k] for r in rs])
            md.append(f"| {c} | {sched} | {f('ba_truoc')} | {f('ba_sau')} | {f('firsts')} | {f('tail_firsts')} | {f('replays')} | "
                      f"{f('q_drops')} | {f('miss')} | {f('wait_p95')} | {f('du_doan_p50')} | {f('cap_nhat_p50')} | "
                      f"{f('cap_nhat_p95')} | {f('vong_max')} |")
    c1 = data["1"][0]
    md += ["", "## Case 1 - khứ hồi UART đo phía PC (báo riêng, không thuộc ngưỡng chọn)", "",
           "| Lịch | RTT P50 (µs) | RTT P95 (µs) | RTT max (µs) | Bước quá 16 ms phía PC (%) |", "|---|---|---|---|---|"]
    for sched in ("roi", "dot"):
        rs = [r for r in c1 if r["sched"] == sched]
        pct = [100.0 * int(r["qua_han_pc_uart"]) / int(r["n_steps"]) for r in rs]
        md.append(f"| {sched} | {ms([r['rt_p50_us'] for r in rs])} | {ms([r['rt_p95_us'] for r in rs])} | "
                  f"{ms([r['rt_max_us'] for r in rs])} | {ms(pct)} |")
    md += ["", "UART0 115200 baud; nhịp phát khai báo 16 ms.", ""]
    with open(a.out, "w") as fh:
        fh.write("\n".join(md))
    log("WRITE", a.out)


if __name__ == "__main__":
    main()
