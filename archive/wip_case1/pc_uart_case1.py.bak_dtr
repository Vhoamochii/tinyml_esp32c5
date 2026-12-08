#!/usr/bin/env python3
import csv, sys, time
import serial

CSV = "pc/pc-sim/fixtures/features_paderborn.csv"
PORT = "/dev/ttyUSB0"
BAUD = 115200
SEEDS = [42, 43, 44, 45, 46]

def load_rows():
    rows = []
    with open(CSV) as f:
        for r in csv.DictReader(f):
            cond = r["condition"]; rec = int(r["record"])
            if cond == "N15_M07_F10" and rec >= 17:
                continue
            z = [int(r[f"z{i}"]) for i in range(16)]
            bi = {"K005":0,"K006":1,"KA22":2,"KA30":3,"KI18":4,"KI21":5}[r["bearing"]]
            rows.append((0 if cond == "N15_M07_F10" else 1, bi, int(r["class"]), r["bearing"], z))
    return rows

def arrive(i, burst):
    j = i % 9
    return i + (8 - j if burst else j)

def ba_from(preds):
    per = {}
    for b, y, p in preds:
        e = per.setdefault((b, y), [0, 0])
        e[1] += 1
        if y == p: e[0] += 1
    cls = {}
    for (_, y), (ok, tot) in per.items():
        cls.setdefault(y, []).append(ok / tot)
    return 100.0 * sum(sum(v)/len(v) for v in cls.values()) / len(cls)

def read_until_verbose(ser, prefix, timeout=8):
    start = time.time()
    print(f"  [DEBUG] Dang cho: '{prefix}' (timeout={timeout}s)")
    while time.time() - start < timeout:
        try:
            # readline se block toi da 'timeout' giay
            raw = ser.readline()
            elapsed = time.time() - start
            
            if not raw:
                print(f"  [DEBUG] [{elapsed:.2f}s] readline tra ve rong (co the do timeout serial)")
                continue
            
            print(f"  [DEBUG] [{elapsed:.2f}s] RAW bytes nhan duoc: {raw!r}")
            
            line = raw.decode('utf-8', errors='replace').strip()
            print(f"  [DEBUG] [{elapsed:.2f}s] Da decode: '{line}'")
            
            if line.startswith(prefix):
                print(f"  [DEBUG] => KHOP! Tra ve: '{line}'")
                return line
            
            if line and not line.startswith('[DEBUG]'):
                print(f"  [BO] {line}")
                
        except Exception as e:
            print(f"  [DEBUG] Exception: {e}")
            continue
            
    print(f"  [DEBUG] => HET TIMEOUT ({timeout}s) mà không thấy '{prefix}'")
    return None

def main():
    rows = load_rows()
    print(f"[C1] so mau stream: {len(rows)}")
    
    ser = serial.Serial()
    ser.port = PORT
    ser.baudrate = BAUD
    ser.timeout = 2  # Set timeout ngan de readline khong block qua lau
    ser.write_timeout = 2
    # Mo cong kem thu lai: CH340 tren VM doi khi bao EIO ngay sau phien flash
    for _att in range(6):
        try:
            ser.open()
            break
        except Exception as _e:
            print("[C1] mo cong lan %d loi: %s; cho 5s" % (_att + 1, _e))
            ser.close()
            time.sleep(5)
    else:
        raise SystemExit("[C1][FATAL] khong mo duoc cong sau 6 lan")
    ser.dtr = False
    ser.rts = False
    print("[C1] Da mo cong serial (DTR/RTS = False)")
    
    time.sleep(1.5)
    ser.reset_input_buffer()
    print("[C1] Da reset input buffer")
    
    out = open("pc/pc-sim/results_case1_uart.csv", "w")
    out.write("seed,sched,ba_new_pc\n")
    
    for seed in SEEDS:
        for burst in (False, True):
            sched = "dot" if burst else "roi"
            print(f"\n[C1] Bat dau: seed={seed}, sched={sched}")
            
            cmd_r = f"R {seed} {1 if burst else 0}\n"
            print(f"  [SEND] {cmd_r.strip()!r}")
            ser.write(cmd_r.encode())
            ser.flush()
            
            ack_line = read_until_verbose(ser, "K", timeout=5)
            if ack_line is None:
                print(f"[C1][FATAL] Khong nhan duoc ACK K. Dung chuong trinh.")
                sys.exit(1)
            
            print("  [OK] Da nhan K, bat dau gui stream...")
            
            # Chi chay THU 5 mau dau tien de test nhanh, khong cho chay het 54089 mau ngay
            TEST_LIMIT = 5 
            by_step = {}
            for i in range(TEST_LIMIT):
                by_step.setdefault(arrive(i, burst), []).append(i)
            
            preds = []
            t0 = time.time()
            
            for step in range(TEST_LIMIT + 9):
                if step < TEST_LIMIT:
                    cond, bi, cls, bear, z = rows[step]
                    cmd_w = "W %d %d %d " % (cond, bi, cls) + " ".join(map(str, z)) + "\n"
                    print(f"  [SEND] W ... (step {step})")
                    ser.write(cmd_w.encode())
                    ser.flush()
                    
                    pred_line = read_until_verbose(ser, "P ", timeout=5)
                    if pred_line is None:
                        print(f"[C1][FATAL] Khong nhan duoc prediction tai step {step}")
                        sys.exit(1)
                    
                    try:
                        pred_val = int(pred_line[2:].strip())
                        preds.append((bear, cls, pred_val))
                        print(f"  [OK] Prediction: {pred_val}")
                    except ValueError:
                        print(f"[C1][FATAL] Prediction sai dinh dang: '{pred_line}'")
                        sys.exit(1)
                
                for i in by_step.get(step, []):
                    cmd_l = f"L {i} {rows[i][2]}\n"
                    ser.write(cmd_l.encode())
                    ser.flush()
            
            # Ket thuc luot test nhanh
            print("  [SEND] E (Ket thuc luot)")
            ser.write(b"E\n")
            ser.flush()
            
            end_line = read_until_verbose(ser, "[T5][RUN_DONE]", timeout=5)
            
            dt = time.time() - t0
            ba = ba_from(preds)
            print(f"[C1][TEST PASS] seed={seed} sched={sched} ba_pc={ba:.2f} thoi_gian={dt:.2f}s (chi test {TEST_LIMIT} mau)")
            print("-" * 50)
            
            # NEU TEST PASS, HAY BO COMMENT DOAN DUOI DE CHAY FULL 10 LUOT
            # out.write(f"{seed},{sched},{ba:.2f}\n")
            # out.flush()

    print("\n[C1] HOAN TAT TEST NHANH. NEU OK, HAY BO COMMENT DOAN CHAY FULL TRONG CODE.")
    ser.close()

if __name__ == "__main__":
    main()
