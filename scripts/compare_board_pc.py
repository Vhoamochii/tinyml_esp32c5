#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Doi chieu log bo (Case 3, va CSV Case 1 neu co) voi ban tham chieu PC (cfg_sweep expect),
roi xuat Bang 5 (mot bang moi lich tra nhan) + Bang 4 mo rong (de cuong muc 6).

Parity: moi luot (seed, lich) phai co pred_fnv va head_fnv trung PC. Lech -> FAIL,
in luot dau tien lech de truy ID (dung --journal cua PC neu can).
RAM dinh = vung tinh (section ELF ALLOC+WRITE, bo vung .stack du tru) + stack dinh do duoc
(heap = 0, firmware khong dung bo cap phat dong).
Log prefix [CMP][...].
"""
import argparse
import re
import statistics as st
import struct
import sys


def log(tag, msg):
    print(f"[CMP][{tag}] {msg}", flush=True)


def kv(line):
    return {k: v for k, v in re.findall(r"(\w+)=([-\w.\[\], ]+?)(?=\s+\w+=|$)", line.strip())}


def parse_board(path):
    runs, cur, ram = [], None, {}
    for raw in open(path, errors="replace"):
        ln = re.sub(r"\x1b\[[0-9;]*m", "", raw).strip()
        i = ln.find("[T7][")
        if i < 0:
            continue
        ln = ln[i:]
        if ln.startswith("[T7][RUN]"):
            cur = kv(ln[len("[T7][RUN]"):])
            cur["bears"] = []
        elif cur is not None and ln.startswith("[T7][BEAR]"):
            m = re.match(r"\[T7\]\[BEAR\] (\S+) cls=(\d+) ok=(\d+) tot=(\d+)", ln)
            if m:
                cur["bears"].append((m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4))))
        elif cur is not None and ln.startswith("[T7][RUN_DONE]"):
            runs.append(cur)
            cur = None
        elif cur is not None and re.match(r"\[T7\]\[(BA|LABEL|MEM|TIME|PARITY)\]", ln):
            cur.update(kv(ln.split("]", 2)[2]))
        elif ln.startswith("[T7][RAM]"):
            ram = kv(ln[len("[T7][RAM]"):])
    return runs, ram


def parse_expect(path):
    out = {}
    for ln in open(path):
        if ln.startswith("[EXPECT]"):
            d = kv(ln[len("[EXPECT]"):])
            out[(int(d["seed"]), d["sched"])] = d
    return out


def parse_case1_csv(path):
    import csv
    rows = []
    for r in csv.DictReader(open(path)):
        r["ba_new"] = r.get("ba_new_pc", "0")
        rows.append(r)
    return rows


def elf_static_ram(path):
    """Tong kich thuoc section SHF_ALLOC|SHF_WRITE (tru .stack) cua ELF32 little-endian."""
    if not path:
        return None
    b = open(path, "rb").read()
    if b[:4] != b"\x7fELF" or b[4] != 1:
        raise SystemExit("[CMP][ERROR] khong phai ELF32")
    shoff, = struct.unpack_from("<I", b, 0x20)
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", b, 0x2E)
    secs = [struct.unpack_from("<IIIIIIIIII", b, shoff + i * shentsize) for i in range(shnum)]
    stro = secs[shstrndx][4]
    total = 0
    for s in secs:
        name = b[stro + s[0]: b.index(b"\0", stro + s[0])].decode()
        if (s[2] & 0x3) == 0x3 and name != ".stack" and s[5] > 0:
            total += s[5]
    return total


def check(runs, expect, case):
    bad = 0
    for r in runs:
        key = (int(r["seed"]), r["sched"])
        e = expect.get(key)
        ok = e is not None and e["pred_fnv"] == r.get("pred_fnv") and e["head_fnv"] == r.get("head_fnv")
        bad += 0 if ok else 1
        log("PARITY", f"case={case} seed={key[0]} sched={key[1]} bo={r.get('pred_fnv')}/{r.get('head_fnv')} "
                      f"pc={(e or {}).get('pred_fnv')}/{(e or {}).get('head_fnv')} {'PASS' if ok else 'FAIL'}")
    missing = sorted(set(expect) - {(int(r["seed"]), r["sched"]) for r in runs})
    for m in missing:
        log("MISSING", f"case={case} thieu luot seed={m[0]} sched={m[1]}")
    return bad, missing


def ms(vals):
    v = [float(x) for x in vals]
    if not v:
        return "-"
    return f"{st.mean(v):.2f} ± {st.stdev(v):.2f}" if len(v) > 1 else f"{v[0]:.2f}"


def tables(case_runs, ram_peak, out_md):
    lines = ["# T7 - Bảng 5 (mỗi lịch trả nhãn) và Bảng 4 mở rộng", "",
             "Số liệu: trung bình ± độ lệch chuẩn qua 5 hạt giống; P95 vòng đo trên bo (không gồm UART).", ""]
    for sched, title in (("roi", "Lịch trả rải"), ("dot", "Lịch trả theo đợt")):
        lines += [f"## Bảng 5 - {title}", "",
                  "| Case | BA mới (%) | Mức quên (điểm %) | Nhãn khớp (%) | RAM đỉnh (byte) | P95 vòng (µs) | Quá hạn (%) |",
                  "|---|---|---|---|---|---|---|"]
        for case, runs in sorted(case_runs.items()):
            rs = [r for r in runs if r.get("sched") == sched]
            lines.append(f"| Case {case} | {ms([r['ba_new'] for r in rs])} | {ms([r['forget'] for r in rs])} | "
                         f"{ms([r['match'] for r in rs])} | {ram_peak.get(case, '-')} | {ms([r['vong_p95'] for r in rs])} | "
                         f"{ms([r['qua_han_pct'] for r in rs])} |")
        lines.append("")
    lines += ["## Bảng 4 mở rộng", "",
              "| Case | Lịch | BA cũ trước | BA cũ sau | Học đầu | Học thêm lúc xả | Lượt ôn | Loại ở Q | Ghép trượt | Chờ P95 (bước) | P95 dự đoán (µs) | P95 cập nhật (µs) | Vòng max (µs) |",
              "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for case, runs in sorted(case_runs.items()):
        for sched in ("roi", "dot"):
            rs = [r for r in runs if r.get("sched") == sched]
            g = lambda k: ms([r.get(k, 0) for r in rs])  # noqa: E731
            lines.append(f"| {case} | {sched} | {g('ba_truoc')} | {g('ba_sau')} | {g('firsts')} | {g('tail_firsts')} | "
                         f"{g('replays')} | {g('q_drops')} | {g('miss')} | {g('wait_p95')} | {g('du_doan_p95')} | "
                         f"{g('cap_nhat_p95')} | {g('vong_max')} |")
    open(out_md, "w").write("\n".join(lines) + "\n")
    log("TABLES", f"ghi {out_md}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--board", required=True)
    ap.add_argument("--expect", required=True)
    ap.add_argument("--case", default="3")
    ap.add_argument("--case1-csv", default="")
    ap.add_argument("--elf3", default="")
    ap.add_argument("--elf1", default="")
    ap.add_argument("--tables", default="")
    a = ap.parse_args()
    runs, ram = parse_board(a.board)
    exp = parse_expect(a.expect)
    log("LOAD", f"board_runs={len(runs)} expect={len(exp)} ram={ram}")
    bad, missing = check(runs, exp, a.case)
    case_runs = {a.case: runs}
    ram_peak = {}
    s3 = elf_static_ram(a.elf3)
    if s3 is not None and "peak_stack" in ram:
        ram_peak[a.case] = s3 + int(ram["peak_stack"])
    if a.case1_csv:
        c1 = parse_case1_csv(a.case1_csv)
        b1, m1 = check(c1, exp, "1")
        bad += b1
        missing += m1
        case_runs["1"] = c1
        s1 = elf_static_ram(a.elf1)
        if s1 is not None and c1 and c1[0].get("ram_peak_stack"):
            ram_peak["1"] = s1 + int(c1[0]["ram_peak_stack"])
    if a.tables:
        tables(case_runs, ram_peak, a.tables)
    log("RESULT", f"lech={bad} thieu={len(missing)} {'PASS' if bad == 0 and not missing else 'FAIL'}")
    sys.exit(0 if bad == 0 and not missing else 1)


if __name__ == "__main__":
    main()
