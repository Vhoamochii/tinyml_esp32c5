#!/usr/bin/env python3
"""Orchestrator Case 1 - ESP32-C5 qua USB Serial JTAG."""

import argparse
import os
import struct
import sys
import time
import serial


def parse_blob(path):
    with open(path, "rb") as f:
        blob = f.read()
    n_rows = struct.unpack_from("<I", blob, 0)[0]
    n_names = struct.unpack_from("<I", blob, 4)[0]
    off = 8
    names = []
    for _ in range(n_names):
        ln = blob[off]
        off += 1
        names.append(blob[off:off + ln].decode("utf-8", errors="replace"))
        off += ln
    data_off = off
    rows = []
    for i in range(n_rows):
        p = data_off + i * 20
        z = struct.unpack_from("16b", blob, p)
        cls, cond, rec, bi = struct.unpack_from("4B", blob, p + 16)
        rows.append((z, cls, cond, rec, bi))
    return rows, names


def build_due(n_stream, sched):
    due = {}
    for i in range(n_stream):
        g, j = divmod(i, 9)
        d = i + j if sched == 0 else g * 9 + 8
        due.setdefault(d, []).append(i)
    for k in due:
        due[k].sort()
    return due


class Board:
    def __init__(self, port, baud, timeout, logf):
        self.ser = serial.Serial(port, baud, timeout=timeout)
        self.logf = logf

    def log(self, line):
        self.logf.write(line + "\n")
        self.logf.flush()

    def send(self, cmd):
        self.ser.write(cmd.encode("ascii"))

    def read_line(self, timeout=None):
        old = self.ser.timeout
        if timeout is not None:
            self.ser.timeout = timeout
        try:
            raw = self.ser.readline()
        finally:
            self.ser.timeout = old
        if not raw:
            return None
        s = raw.decode("utf-8", errors="ignore").strip()
        if s:
            self.log("BO >>> " + s)
        return s

    def reset_and_sync(self, hard_timeout=30.0):
        try:
            self.ser.setDTR(False)
            self.ser.setRTS(True)
            time.sleep(0.15)
            self.ser.setRTS(False)
        except Exception as e:
            print("[WARN] Khong dieu khien duoc DTR/RTS: %s" % e)
        print("[ORCH] Cho bo khoi dong lai...")
        end = time.time() + hard_timeout
        while time.time() < end:
            s = self.read_line(0.5)
            if s is None:
                continue
            print("  BOOT >>> %s" % s)
            if s == "READY":
                return True
        return False

    def collect_until(self, marker, timeout):
        end = time.time() + timeout
        while time.time() < end:
            s = self.read_line(1.0)
            if s is None:
                continue
            print("  BO >>> %s" % s)
            if s.startswith(marker):
                return True
        return False

    def close(self):
        self.ser.close()


def run_one(bd, stream, seed, sched, tag):
    n = len(stream)
    due = build_due(n, sched)
    sname = "roi" if sched == 0 else "dot"
    print("[ORCH] Luot %s: seed=%d sched=%s n_stream=%d" % (tag, seed, sname, n))

    bd.send("R %d %d\n" % (seed, sched))
    if not bd.collect_until("K", 15.0):
        raise RuntimeError("Khong nhan duoc K")

    t_start = time.time()
    for step in range(n):
        z, cls, cond, rec, bi = stream[step]
        bd.send("W %d %d %d %s\n" % (cond, bi, cls, " ".join(str(v) for v in z)))
        for wid in due.get(step, ()):
            bd.send("L %d %d\n" % (wid, stream[wid][1]))
        bd.send("S\n")
        resp = bd.read_line(3.0)
        if resp is None or not resp.startswith("P"):
            raise RuntimeError("Mat handshake tai buoc %d" % step)
        if (step + 1) % 5000 == 0:
            el = time.time() - t_start
            rate = (step + 1) / el if el > 0 else 0.0
            print(f"  => {step + 1}/{n} buoc | {el:.1f}s | {rate:.0f} buoc/s")

    tail = sorted(wid for d, ids in due.items() if d >= n for wid in ids)
    if tail:
        print("[ORCH] Tra not %d nhan con cho" % len(tail))
        for wid in tail:
            bd.send("L %d %d\n" % (wid, stream[wid][1]))
        bd.send("S\n")
        bd.read_line(3.0)

    bd.send("E\n")
    if not bd.collect_until("[T5][RUN_DONE]", 30.0):
        raise RuntimeError("Khong thay RUN_DONE")
    print("[ORCH] Xong luot %s trong %.1fs" % (tag, time.time() - t_start))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", default="/dev/ttyACM0")
    ap.add_argument("--baud", type=int, default=115200)
    ap.add_argument("--blob", default="fw/fw-esp32c5/data/stream.bin")
    ap.add_argument("--log", default="log_case1_usb.txt")
    ap.add_argument("--seeds", default="42,43,44,45,46")
    ap.add_argument("--scheds", default="0,1")
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()

    if not os.path.exists(args.blob):
        print("[ERR] Khong tim thay %s" % args.blob)
        return 1

    rows, names = parse_blob(args.blob)
    stream = [r for r in rows if not (r[2] == 0 and r[3] >= 17)]
    trans = next((i for i, r in enumerate(stream) if r[2] == 1), -1)
    print("[ORCH] Buoc doi toc do = %d" % trans)

    if args.limit > 0:
        stream = stream[:args.limit]

    seeds = [int(s) for s in args.seeds.split(",") if s.strip()]
    scheds = [int(s) for s in args.scheds.split(",") if s.strip()]

    print("[ORCH] Mo cong %s ..." % args.port)
    with open(args.log, "w", encoding="utf-8") as logf:
        try:
            bd = Board(args.port, args.baud, 1.0, logf)
        except Exception as e:
            print("[ERR] Khong mo duoc %s: %s" % (args.port, e))
            return 1
        logf.write("# port=%s seeds=%s scheds=%s n_stream=%d\n" % (args.port, seeds, scheds, len(stream)))
        logf.write("# transition_step=%d\n" % trans)
        bd.reset_and_sync()
        t0 = time.time()
        try:
            for seed in seeds:
                for sched in scheds:
                    run_one(bd, stream, seed, sched, "s%d-%s" % (seed, "roi" if sched == 0 else "dot"))
            bd.send("X\n")
            bd.collect_until("[T5][DONE]", 15.0)
        except Exception as e:
            print("[ERR] %s" % e)
            bd.close()
            return 1
        bd.close()
    print("\n[SUCCESS] Tong %.1fs. Log: %s" % (time.time() - t0, args.log))
    return 0


if __name__ == "__main__":
    sys.exit(main())
