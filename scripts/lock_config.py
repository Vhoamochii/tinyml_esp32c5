#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
T7: khoa cau hinh truoc khi mo 6 o kiem thu (thay the pc/c5_manifest.py v1.0.0).

Ghi pc/config_lock.json (v2) + pc/config_lock.sha256. Gom:
  - tham so da chon o T1/T5 tren tap chon cau hinh;
  - phieu mo ta hai case (ten thuc, phan ma khac, phan dung chung);
  - SHA256 cac artefact (blob, manifest, W0, doan tho, Cargo.lock, toolchain) + commit + rustc;
  - nguong chon phuong an (RAM, han, ty le qua han) o trang thai cho duyet.
Dung:  python3 scripts/lock_config.py            (de xuat, approved=false)
       python3 scripts/lock_config.py --approve  (sau khi nguoi phu trach duyet nguong)
Log prefix [LOCK][...].
"""
import argparse
import hashlib
import json
import os
import subprocess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ART = [
    "fw/fw-esp32c5/data/stream.bin", "fw/fw-esp32c5/data/stream_config.bin",
    "fw/fw-esp32c5/data/head_w0.bin", "fw/fw-esp32c5/data/raw_seg.bin",
    "fw/fw-esp32c5/data/feat_norm.bin", "fw/fw-esp32c5/data/raw_seg_expect.bin",
    "pc/pc-sim/manifest/test_manifest.json", "pc/pc-sim/manifest/config_manifest.json",
    "pc/pc-sim/manifest/test_stream_ids.csv", "pc/pc-sim/manifest/config_stream_ids.csv",
    "pc/pc-sim/fixtures/feature_norm.csv", "pc/pc-sim/fixtures/feature_scales.csv",
    "fw/fw-esp32c5/Cargo.lock", "pc/pc-sim/Cargo.lock", "fw/fw-esp32c5/rust-toolchain.toml",
]


def log(tag, msg):
    print(f"[LOCK][{tag}] {msg}", flush=True)


def sha(path):
    with open(os.path.join(ROOT, path), "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def sh(cmd):
    try:
        return subprocess.check_output(cmd, cwd=ROOT, shell=True, text=True).strip()
    except subprocess.CalledProcessError:
        return "khong_doc_duoc"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--approve", action="store_true")
    ap.add_argument("--ram-limit", type=int, default=320928,
                    help="byte; vung RAM ung dung trong esp-hal 1.2.2 ld/esp32c5/memory.x (LENGTH 0x4E5A0)")
    ap.add_argument("--max-overdue-pct", type=float, default=1.0)
    ap.add_argument("--v3", action="store_true", help="khoa v3.0.0 (M4b + Q3/Q3i) truoc T7b")
    a = ap.parse_args()
    missing = [p for p in ART if not os.path.exists(os.path.join(ROOT, p))]
    if missing:
        raise SystemExit(f"[LOCK][ERROR] thieu artefact: {missing}")
    lock = {
        "version": "v2.0.0",
        "dataset": "Paderborn (kenh vibration_1, 64 kHz)",
        "operating_conditions": ["N15_M07_F10 (1500 rpm)", "N09_M07_F10 (900 rpm)"],
        "splits": {"train": ["K001", "K002", "K003", "KI04", "KI16", "KI17", "KA04", "KA15"],
                   "config": ["K004", "KI14", "KA16"],
                   "test": ["K005", "K006", "KI18", "KI21", "KA22", "KA30"]},
        "reserve_for_forgetting": "N15 ban ghi 17-20, ngoai luong va ngoai P/Q/R",
        "stream_order": "N15 -> N09; trong moi toc do: ban ghi > vi tri cua so > ma o (T2)",
        "window": 1024, "stride": 1024, "fs_hz": 64000, "deadline_us": 16000,
        "features": 16, "classes": 3, "store_type": "INT8 thang 4/127, giai luong tu truoc SGD",
        "head": "Wz+b FP32, softmax + entropy cheo, SGD 1 buoc", "learning_rate": 0.05,
        "w0": {"file": "fw/fw-esp32c5/data/head_w0.bin", "source": "8 o train, N15 ban ghi 1-16 (T3)"},
        "memory": {"K": 100, "policy": "san mem (R muon o trong)", "r_pct": 0, "b": 0, "Q_capacity": 20,
                   "reclaim": "o trong -> R cu nhat khi R > b -> P cho lau nhat; Q bao ve; Q day -> loai + ghi ID"},
        "learning": {"schedule": "xen ke", "budget_sgd_per_step": 4, "credit_cap": "K",
                     "replay_pick": "deu trong R du dieu kien, bo ID vua on"},
        "label_schedules": ["rai: tre j", "dot: tre 8-j"], "group": 9,
        "seeds": [42, 43, 44, 45, 46],
        "selection_evidence": {"T1": "docs/T1_T5_bang_chon_cau_hinh.md", "T5": "docs/T1_T5_bang_chon_cau_hinh.md"},
        "cases": {
            "case1": {"ten": "Rust tren bo + Python phat luong qua UART0 (115200 baud)",
                      "ma_rieng": ["fw/fw-esp32c5/src/bin/t7_case1.rs", "pc/pc_case1_v2.py"],
                      "khac_biet": "PC phat cua so va nhan theo lich; chon mau on bang Rust (use_asm=false)"},
            "case3": {"ten": "Rust doc lap tren bo + hop ngu RISC-V chon mau on",
                      "ma_rieng": ["fw/fw-esp32c5/src/bin/t7_case3.rs", "shared/tinyol-core/src/asm_replay.rs"],
                      "khac_biet": "bo tu phat luong tu blob; asm_select_index (xorshift32 + remu)"},
            "dung_chung": ["shared/tinyol-core (mem_pool, learner, head_linear)", "W0", "blob luong", "cau hinh tren"],
        },
        "acceptance": {"ram_limit_bytes": a.ram_limit, "ram_limit_source": "esp-hal 1.2.2 ld/esp32c5/memory.x RAM LENGTH 0x4E5A0",
                       "ram_report": "tach: vung mau (pool_bytes), do dac (histogram, bang nhan), con lai", "deadline_us": 16000, "max_overdue_pct": a.max_overdue_pct,
                       "overdue_report": "bao them so buoc qua han, P99, max; khong loai diem nao",
                       "overdue_scope": "nguong ap cho vong do tren bo; Case 1 bao rieng qua han khu hoi UART do PC (115200 baud), khong dung de loai phuong an",
                       "forget_rule": "khong vuot moc r=0 cua ban tham chieu o cung lich (tap cau hinh)",
                       "rank_rule": "BA 900 rpm o lich bat loi; chenh < 2 diem -> quen max, P95 vong, RAM",
                       "approved": bool(a.approve)},
        "artifacts_sha256": {p: sha(p) for p in ART},
        "git_commit": sh("git rev-parse HEAD"),
        "rustc": sh("rustc --version"),
        "espflash": sh("espflash --version"),
        "build": "cargo build --release --target riscv32imac-unknown-none-elf (opt-level s, lto fat, CpuClock::max)",
    }
    if a.v3:  # T10 muc 5/16: v3.0.0 = M4b + Q3/Q3i; ban v2 giu o tag t7-lock
        lock.update({"version": "v3.0.0", "store_type": lock["store_type"],
            "head": "MLP 16-16-3 (M4b), trong so INT8 Q3 (Case 1/2, so thuc mem) / Q3i (Case 3r Rust, Case 3 hop ngu), lr 0.05",
            "w0": {"file": "fw/fw-esp32c5/data/mlp16_w0.bin", "source": "8 o train, N15 ban ghi 1-16 (= fold C)"},
            "memory": dict(lock["memory"], policy="san mem + R reservoir 80 o (hat seed^0xA5A55A5A)"),
            "quant": {"q3": "thang hang 2*max|w0|/127, lam tron ngau nhien xorshift 0x20260510, bias FP32",
                      "q3i": "lop 1 nhan i8 + cap nhat fixed-point Q16 (docs/T10_v3_dang_ky_truoc.md muc 16)"},
            "selection_evidence": {"T10": "docs/T10_v3_dang_ky_truoc.md muc 13-16.1"},
            "cases": {"case1": "t7_case1 --features q3 + pc_case1_v2.py (UART)", "case2": "t7_case2 --features q3",
                      "case3r": "t7_case3 --features q3i", "case3": "t7_case3 --features q3i_asm"},
            "test_opening": "lan mo thu hai tap kiem thu (lan 1: T7 v2, tag t7-done), cong bo D18"})
        lock["artifacts_sha256"]["fw/fw-esp32c5/data/mlp16_w0.bin"] = sha("fw/fw-esp32c5/data/mlp16_w0.bin")
    p = os.path.join(ROOT, "pc", "config_lock.json")
    with open(p, "w") as f:
        json.dump(lock, f, indent=2, ensure_ascii=False)
    digest = sha("pc/config_lock.json")
    with open(os.path.join(ROOT, "pc", "config_lock.sha256"), "w") as f:
        f.write(f"{digest}  config_lock.json\n")
    log("WRITE", f"{p} sha256={digest[:16]} approved={lock['acceptance']['approved']} commit={lock['git_commit'][:8]}")
    if not a.approve:
        log("WAIT", "nguong RAM/qua han dang o muc de xuat: chay lai voi --approve sau khi duyet")


if __name__ == "__main__":
    main()
