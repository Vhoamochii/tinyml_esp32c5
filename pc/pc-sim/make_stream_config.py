#!/usr/bin/env python3
"""Sinh stream_config.bin cho tap chon cau hinh (K004, KI14, KA16)."""
import csv, hashlib, os, struct, sys

# Duong dan den file CSV cua tap chon cau hinh
IN = "fixtures_val/features_val.csv"
OUT = "../fw/fw-esp32c5/data/stream_config.bin"

def main():
    if not os.path.exists(IN):
        print(f"[ERR] Khong tim thay {IN}")
        sys.exit(1)

    rows = list(csv.DictReader(open(IN)))
    names = []
    for r in rows:
        if r["bearing"] not in names:
            names.append(r["bearing"])

    print(f"[INFO] Tim thay {len(rows)} rows, {len(names)} bearings: {names}")
    if set(names) != {"K004", "KI14", "KA16"}:
        print(f"[WARN] Danh sach o khong khop voi tap chon cau hinh!")

    buf = bytearray(struct.pack("<I", len(rows)))
    buf += struct.pack("<I", len(names))
    for n in names:
        b = n.encode()
        buf += struct.pack("<B", len(b)) + b

    for r in rows:
        z = [int(r[f"z{i}"]) for i in range(16)]
        # N15_M07_F10 la toc do cu (cond=0), N09... la toc do moi (cond=1)
        cond = 0 if r["condition"] == "N15_M07_F10" else 1
        buf += struct.pack("<16bBBBB", *z, int(r["class"]), cond,
                           int(r["record"]), names.index(r["bearing"]))

    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    open(OUT, "wb").write(bytes(buf))
    sha = hashlib.sha256(open(OUT, "rb").read()).hexdigest()
    print(f"[OK] Da sinh {OUT}")
    print(f"[OK] Size: {len(buf)} bytes, SHA256: {sha[:16]}")

if __name__ == "__main__":
    main()
