#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Test doc lap T2: happy / edge / error cho make_stream_manifest.py (du lieu gia)."""
import csv
import os
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_stream_manifest as m  # noqa: E402

HDR = ["bearing", "class", "condition", "record", "win"] + [f"z{i}" for i in range(16)]
FAILS = 0


def report(case, expected, actual):
    global FAILS
    ok = expected == actual
    FAILS += 0 if ok else 1
    print(f"[TEST][T2_manifest][{case}] expected={expected} actual={actual} {'PASS' if ok else 'FAIL'}")


def make_rows(shuffle=False):
    rows = []
    for cond in ("N15_M07_F10", "N09_M07_F10"):
        for rec in (1, 2, 17):
            for win in (0, 1):
                for b, c in (("K0", 0), ("KA", 2), ("KI", 1)):
                    rows.append([b, c, cond, rec, win] + [win] * 16)
    if shuffle:
        rows[3], rows[4] = rows[4], rows[3]
    return rows


def write_csv(path, rows):
    with open(path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(HDR)
        w.writerows(rows)


def main():
    with tempfile.TemporaryDirectory() as d:
        # Happy: dung thu tu -> PASS, reserve = N15 rec 17 (2 cua so x 3 o = 6)
        p = os.path.join(d, "a.csv")
        write_csv(p, make_rows())
        rc = m.run(p, os.path.join(d, "a.bin"), d, "happy", True)
        report("happy_rc", 0, rc)
        s, r = m.build_manifest(m.load_rows(p))
        report("happy_reserve", 6, len(r))
        report("happy_stream", 30, len(s))
        report("happy_first_id_cond", "N15_M07_F10", s[0]["cond"])
        # Tai lap: chay lai cho cung SHA blob
        sha1 = m.sha256_file(os.path.join(d, "a.bin"))
        m.run(p, os.path.join(d, "a.bin"), d, "happy", True)
        report("happy_reproducible", sha1, m.sha256_file(os.path.join(d, "a.bin")))

        # Edge: CSV chi co header -> FAIL, khong crash
        p2 = os.path.join(d, "empty.csv")
        write_csv(p2, [])
        report("edge_empty_rc", 1, m.run(p2, os.path.join(d, "e.bin"), d, "empty", False))
        # Edge: mot dong duy nhat la reserve -> luong rong -> FAIL
        p3 = os.path.join(d, "one.csv")
        write_csv(p3, [["K0", 0, "N15_M07_F10", 18, 0] + [0] * 16])
        report("edge_only_reserve_rc", 1, m.run(p3, os.path.join(d, "o.bin"), d, "one", False))

        # Error: dao hai dong -> FAIL thu tu
        p4 = os.path.join(d, "bad.csv")
        write_csv(p4, make_rows(shuffle=True))
        report("error_shuffled_rc", 1, m.run(p4, os.path.join(d, "b.bin"), d, "bad", False))
        # Error: trung cua so
        rows = make_rows()
        rows.insert(1, rows[0])
        p5 = os.path.join(d, "dup.csv")
        write_csv(p5, rows)
        report("error_duplicate_rc", 1, m.run(p5, os.path.join(d, "d.bin"), d, "dup", False))
    print(f"[TEST][T2_manifest][SUMMARY] fail={FAILS} {'PASS' if FAILS == 0 else 'FAIL'}")
    sys.exit(1 if FAILS else 0)


if __name__ == "__main__":
    main()
