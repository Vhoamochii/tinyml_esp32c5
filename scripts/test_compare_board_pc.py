#!/usr/bin/env python3
"""Test doc lap compare_board_pc.py bang log bo gia sinh tu file ky vong."""
import os, re, subprocess, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
EXP = os.path.join(ROOT, "logs", "T7_expect_config_pc.txt")
ELF = os.path.join(ROOT, "fw", "fw-esp32c5", "target_local", "riscv32imac-unknown-none-elf", "release", "t7_case3")
FAILS = 0

def rep(case, exp, act):
    global FAILS
    ok = exp == act; FAILS += 0 if ok else 1
    print(f"[TEST][CMP][{case}] expected={exp} actual={act} {'PASS' if ok else 'FAIL'}")

def fake_log(path, drop=None, corrupt=None):
    with open(path, "w") as f:
        f.write("I (23) boot: ...\n[T7][START] case=3 set=config\n")
        for ln in open(EXP):
            if not ln.startswith("[EXPECT]"): continue
            d = dict(re.findall(r"(\w+)=(\S+)", ln))
            key = (d["seed"], d["sched"])
            if key == drop: continue
            pf = "deadbeef" if key == corrupt else d["pred_fnv"]
            f.write(f"[T7][RUN] case=3 set=config seed={d['seed']} sched={d['sched']} n_stream=27020 n_reserve=3026\n")
            f.write(f"[T7][BA] ba_new={d['ba_new']} ba_truoc={d['ba_truoc']} ba_sau={d['ba_sau']} ba_sau_lan2={d['ba_sau']} forget={d['forget']}\n")
            f.write(f"[T7][LABEL] match={d['match']} firsts={d['firsts']} tail_firsts={d['tail_firsts']} replays={d['replays']} miss=0 q_drops=0 wait_p50=0 wait_p95=4\n")
            f.write("[T7][TIME] du_doan_p50=20 du_doan_p95=22 cap_nhat_p50=90 cap_nhat_p95=120 vong_p50=150 vong_p95=200 vong_p99=250 vong_max=600 qua_han=0 qua_han_pct=0.0000 tran_hist=0 steps=27020\n")
            f.write(f"\x1b[0m[T7][PARITY] pred_fnv={pf} head_fnv={d['head_fnv']}\n[T7][BEAR] K004 cls=0 ok=1 tot=1\n[T7][RUN_DONE] case=3\n")
        f.write("[T7][RAM] case=3 peak_stack=9000 stack_region=200000\n[T7][DONE] case=3 set=config\n")

def run(path, extra=()):
    p = subprocess.run([sys.executable, os.path.join(HERE, "compare_board_pc.py"), "--board", path, "--expect", EXP, *extra],
                       capture_output=True, text=True)
    return p.returncode, p.stdout

with tempfile.TemporaryDirectory() as d:
    f = os.path.join(d, "ok.txt"); fake_log(f)
    md = os.path.join(d, "t.md")
    rc, out = run(f, ["--elf3", ELF, "--tables", md])
    rep("happy_rc", 0, rc)
    rep("happy_10_pass", 10, out.count("PASS\n") - 0 if "RESULT" not in out else out.count(" PASS\n") - 1)
    rep("happy_table_has_case3", True, "| Case 3 |" in open(md).read())
    rep("happy_ram_peak_number", True, bool(re.search(r"\| Case 3 \|[^|]+\|[^|]+\|[^|]+\| \d+ \|", open(md).read())))
    f2 = os.path.join(d, "miss.txt"); fake_log(f2, drop=("43", "dot"))
    rc, out = run(f2); rep("edge_missing_rc", 1, rc); rep("edge_missing_logged", True, "seed=43 sched=dot" in out and "MISSING" in out)
    f3 = os.path.join(d, "bad.txt"); fake_log(f3, corrupt=("44", "roi"))
    rc, out = run(f3); rep("error_fnv_rc", 1, rc); rep("error_fnv_logged", True, "seed=44 sched=roi bo=deadbeef" in out)
print(f"[TEST][CMP][SUMMARY] fail={FAILS} {'PASS' if FAILS == 0 else 'FAIL'}")
sys.exit(1 if FAILS else 0)
