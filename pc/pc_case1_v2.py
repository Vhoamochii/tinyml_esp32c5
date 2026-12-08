#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T6/T7 - Case 1: PC phat luong + gui nhan theo lich toi firmware t7_case1 qua UART.

Nguyen tac (de cuong): nhan that va thoi diem tra nhan chi nam o PC; bo chi nhan
cua so va cac cap (ID, nhan) den han. Moi buoc mot dong:
    W z0..z15 [id nhan]*      (nhan den han o buoc s: id trong [s-8, s] co arrive(id)=s, ID tang dan)
PC cham BA moi tu cac dong "P <lop>" tren cua so N09 (du doan truoc cap nhat).
Nhip khai bao: --pace-ms (mac dinh 16 = buoc truot 1024 / 64 kHz). Neu khu hoi
UART + tinh vuot nhip thi buoc sau phat ngay va dem qua han phia PC (co UART).

Ket noi: --port /dev/ttyUSB0 (pyserial) hoac --sim "<lenh>" (bo gia case1_board_sim
qua stdin/stdout) de kiem thu khong can phan cung.
Ket qua: --out-csv; so pred_fnv PC (tu dong P) voi bo va voi --expect (cfg_sweep expect).
Log prefix [C1][...].
"""
import argparse
import csv
import os
import re
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "pc-sim"))
import make_stream_manifest as msm  # noqa: E402

SEEDS = [42, 43, 44, 45, 46]
MAX_DELAY = 8


def log(tag, msg):
    print(f"[C1][{tag}] {msg}", flush=True)


def arrive(i, burst):
    j = i % 9
    return i + (8 - j if burst else j)


def fnv_byte(h, b):
    return ((h ^ b) * 0x01000193) & 0xFFFFFFFF


def ba_bearing(stats):
    """stats: {bearing: [cls, ok, tot]} -> BA theo o -> lop -> trung binh lop."""
    per = {}
    for cls, ok, tot in stats.values():
        if tot > 0:
            per.setdefault(cls, []).append(ok / tot)
    return 100.0 * sum(sum(v) / len(v) for v in per.values()) / len(per) if per else 0.0


class SerialLink:
    def __init__(self, port, baud, timeout):
        import serial
        self.s = serial.Serial()
        self.s.port, self.s.baudrate, self.s.timeout, self.s.write_timeout = port, baud, timeout, timeout
        # Dat DTR/RTS truoc khi mo: khong dao duong dieu khien (CH340 trong VM treo khi bi dao)
        self.s.dtr = False
        self.s.rts = False
        for att in range(6):
            try:
                self.s.open()
                break
            except Exception as e:  # CH340 tren VM doi khi bao EIO ngay sau flash
                log("PORT", f"mo cong lan {att + 1} loi: {e}; cho 5s")
                self.s.close()
                time.sleep(5)
        else:
            raise SystemExit("[C1][FATAL] khong mo duoc cong sau 6 lan")
        time.sleep(1.5)
        self.s.reset_input_buffer()

    def write(self, line):
        try:
            self.s.write(line.encode())
        except Exception as e:
            raise SystemExit(f"[C1][FATAL] ghi UART loi: {e}")

    def readline(self):
        return self.s.readline().decode("utf-8", errors="replace").strip()

    def close(self):
        self.s.close()


class SimLink:
    def __init__(self, cmd, cwd):
        self.p = subprocess.Popen(cmd, shell=True, cwd=cwd, stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True, bufsize=1)

    def write(self, line):
        try:
            self.p.stdin.write(line)
            self.p.stdin.flush()
        except (BrokenPipeError, OSError) as e:
            raise SystemExit(f"[C1][FATAL] bo gia da dung: {e}")

    def readline(self):
        return (self.p.stdout.readline() or "").strip()

    def close(self):
        try:
            self.p.stdin.close()
            self.p.wait(timeout=5)
        except Exception:
            self.p.kill()


def expect_reply(link, prefix, max_lines=200):
    """Doc toi dong bat dau bang prefix; bo qua dong log khac. Het dong -> None."""
    for _ in range(max_lines):
        ln = link.readline()
        if ln.startswith(prefix):
            return ln
        if ln:
            log("SKIP", ln[:120])
    return None


def load_expect(path):
    out = {}
    if not path:
        return out
    pat = re.compile(r"seed=(\d+) sched=(\w+).*pred_fnv=([0-9a-f]+) head_fnv=([0-9a-f]+)")
    for ln in open(path):
        m = pat.search(ln)
        if ln.startswith("[EXPECT]") and m:
            out[(int(m.group(1)), m.group(2))] = (m.group(3), m.group(4))
    return out


SUMM_KEYS = ("match", "pred_fnv", "head_fnv", "forget")
TIME_KEYS = ("qua_han_pct", "vong_p95")  # chi bo that co dong TIME; bo gia host khong do thoi gian


def read_summary(link, seed, tries=6):
    """Lenh F chi doc trang thai (khong doi bo) nen gui lai duoc. Lay khi hai ban
    lien tiep du khoa va trung nhau: UART qua USB cua VM co the mat byte giua dong."""
    prev = None
    for att in range(tries):
        link.write("F\n")
        summ, lines = {}, []
        for _ in range(50):
            ln = link.readline()
            if ln.startswith("[T7]"):
                lines.append(ln)
                summ.update(re.findall(r"(\w+)=([-\w.]+)", ln))
            if ln.startswith("[T7][RUN_DONE]"):
                break
        need = SUMM_KEYS + (TIME_KEYS if isinstance(link, SerialLink) else ())
        ok = all(k in summ for k in need) and all(ln.count("[T7]") == 1 for ln in lines)
        if ok and summ == prev:
            for ln in lines:
                log("BOARD", ln)
            return summ
        log("SUMM", f"seed={seed} lan={att + 1} du_khoa={ok} trung_ban_truoc={summ == prev}")
        prev = summ if ok else None
    raise SystemExit(f"[C1][FATAL] seed={seed}: khong lay duoc tong ket on dinh sau {tries} lan F")


def run_one(link, stream, seed, burst, pace_s, limit):
    n = len(stream) if limit <= 0 else min(limit, len(stream))
    link.write(f"R {seed}\n")
    if expect_reply(link, "K") is None:
        raise SystemExit("[C1][FATAL] khong nhan ACK K")
    stats, pred_fnv, rts, over_pc, switched = {}, 0x811C9DC5, [], 0, False
    t_start = time.perf_counter()
    for s in range(n):
        r = stream[s]
        if r["cond"] == "N09_M07_F10" and not switched:
            switched = True
            link.write("C\n")
            if expect_reply(link, "c") is None:
                raise SystemExit("[C1][FATAL] khong nhan ACK moc doi toc do")
            t_start = time.perf_counter() - s * pace_s  # cham reserve nam ngoai nhip
        if pace_s > 0:
            t_next = t_start + s * pace_s
            while True:
                d = t_next - time.perf_counter()
                if d <= 0:
                    break
                time.sleep(d - 0.002 if d > 0.003 else 0)
        labs = [f"{i} {stream[i]['cls']}" for i in range(max(0, s - MAX_DELAY), s + 1)
                if i < n and arrive(i, burst) == s]
        line = "W " + " ".join(str(v) for v in r["z"]) + ("" if not labs else " " + " ".join(labs)) + "\n"
        t0 = time.perf_counter()
        link.write(line)
        rep = expect_reply(link, "P ")
        rt = time.perf_counter() - t0
        if rep is None or not rep[2:].strip().isdigit():
            raise SystemExit(f"[C1][FATAL] buoc {s}: tra loi hong '{rep}'")
        pred = int(rep[2:].strip())
        rts.append(rt * 1e6)
        if pace_s > 0 and rt > pace_s:
            over_pc += 1
        pred_fnv = fnv_byte(pred_fnv, pred)
        if r["cond"] == "N09_M07_F10":
            e = stats.setdefault(r["bearing"], [r["cls"], 0, 0])
            e[2] += 1
            e[1] += int(pred == r["cls"])
        if s % 5000 == 0:
            log("PROGRESS", f"seed={seed} buoc={s}/{n} rt_us={rt*1e6:.0f}")
    link.write("E\n")
    if expect_reply(link, "e") is None:
        raise SystemExit("[C1][FATAL] khong nhan ACK E")
    s, q_left, guard = n, 1, 0
    while (s < n + MAX_DELAY + 1 or q_left > 0) and guard < 10000:
        labs = [f"{i} {stream[i]['cls']}" for i in range(max(0, s - MAX_DELAY), s + 1)
                if i < n and arrive(i, burst) == s]
        link.write("T " + " ".join(labs) + "\n")
        rep = expect_reply(link, "A ")
        if rep is None:
            raise SystemExit("[C1][FATAL] khong nhan A")
        q_left = int(rep.split()[1])
        s += 1
        guard += 1
    summ = read_summary(link, seed)
    rts.sort()
    pct = lambda p: rts[max(1, (p * len(rts) + 99) // 100) - 1] if rts else 0.0  # noqa: E731
    return {"seed": seed, "sched": "dot" if burst else "roi", "n_steps": n, "ba_new_pc": ba_bearing(stats),
            "pred_fnv_pc": f"{pred_fnv:08x}", "rt_p50_us": pct(50), "rt_p95_us": pct(95),
            "rt_max_us": rts[-1] if rts else 0.0, "qua_han_pc_uart": over_pc, **summ}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--csv", default=os.path.join(HERE, "pc-sim", "fixtures_val", "features_val.csv"))
    ap.add_argument("--port")
    ap.add_argument("--baud", type=int, default=115200)
    ap.add_argument("--sim", help="lenh chay bo gia (thu muc lam viec pc/pc-sim)")
    ap.add_argument("--pace-ms", type=float, default=16.0)
    ap.add_argument("--limit", type=int, default=0, help="chi phat N buoc dau (kiem thu nhanh)")
    ap.add_argument("--seeds", default=",".join(map(str, SEEDS)))
    ap.add_argument("--expect", default="")
    ap.add_argument("--out-csv", default=os.path.join(HERE, "pc-sim", "results", "t7_case1_runs.csv"))
    a = ap.parse_args()

    rows = msm.load_rows(a.csv)
    if msm.check_order(rows):
        raise SystemExit("[C1][FATAL] CSV sai thu tu luong (T2)")
    stream, _ = msm.build_manifest(rows)
    exp = load_expect(a.expect)
    log("START", f"csv={a.csv} n_stream={len(stream)} pace_ms={a.pace_ms} limit={a.limit} "
                 f"lien_ket={'sim' if a.sim else a.port} expect={len(exp)} muc")
    if a.sim:
        link = SimLink(a.sim, os.path.join(HERE, "pc-sim"))
    elif a.port:
        link = SerialLink(a.port, a.baud, 3)
    else:
        raise SystemExit("[C1][FATAL] can --port hoac --sim")
    if expect_reply(link, "READY", max_lines=50) is None:
        log("WARN", "khong thay READY (bo co the da khoi dong truoc khi mo cong); tiep tuc")
    results, n_fail = [], 0
    for seed in [int(x) for x in a.seeds.split(",")]:
        for burst in (False, True):
            r = run_one(link, stream, seed, burst, a.pace_ms / 1000.0, a.limit)
            same_board = r.get("pred_fnv") == r["pred_fnv_pc"]
            e = exp.get((seed, r["sched"]))
            same_ref = e is not None and e == (r.get("pred_fnv"), r.get("head_fnv"))
            if not same_board or (exp and a.limit <= 0 and not same_ref):
                n_fail += 1
            r["khop_pc_bo"], r["khop_tham_chieu"] = same_board, (same_ref if e else "")
            log("RUN", f"seed={seed} sched={r['sched']} ba_new_pc={r['ba_new_pc']:.4f} forget={r.get('forget')} "
                       f"pred_fnv pc/bo={r['pred_fnv_pc']}/{r.get('pred_fnv')} tham_chieu={e} "
                       f"rt_p95_us={r['rt_p95_us']:.0f} qua_han_pc={r['qua_han_pc_uart']}")
            results.append(r)
    link.write("X\n")
    tail, ram = None, {}
    for _ in range(20):
        ln = link.readline()
        if ln.startswith("[T7][RAM]"):
            log("BOARD", ln)
            ram = {f"ram_{k}": v for k, v in re.findall(r"(\w+)=(\d+)", ln)}
        if ln.startswith("[T7][DONE]"):
            tail = ln
            break
    for r in results:
        r.update(ram)
    link.close()
    os.makedirs(os.path.dirname(a.out_csv), exist_ok=True)
    keys = sorted({k for r in results for k in r})
    with open(a.out_csv, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(results)
    log("DONE", f"luot={len(results)} lech={n_fail} csv={a.out_csv} done={tail is not None}")
    sys.exit(1 if n_fail else 0)


if __name__ == "__main__":
    main()
