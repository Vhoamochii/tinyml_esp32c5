#!/usr/bin/env bash
# Phien chay tren bo ESP32-C5 cho T4/T6/T7/T9. Moi buoc: build -> flash -> chup log -> so PC.
#
#   bash scripts/board_session.sh t9            # T9: hai luot nhan trung / Q day, diff voi log PC
#   bash scripts/board_session.sh t4            # T4: trich dac trung tren bo + 4 dong ho
#   bash scripts/board_session.sh case3-config  # Case 3 tren tap chon cau hinh, so voi cfg_sweep expect
#   bash scripts/board_session.sh case1-config  # Case 1 (PC phat qua UART) tren tap chon cau hinh
#   bash scripts/board_session.sh case3-m4b-config  # T10: M4b (MLP16+reservoir) Case 3 tap cau hinh
#   bash scripts/board_session.sh case1-m4b-config  # T10: M4b Case 1 tap cau hinh
#   bash scripts/board_session.sh case2-m4b-config  # T10: M4b Case 2 Pure Rust (port nhanh nhom)
#   CONFIRM_T7=yes bash scripts/board_session.sh t7   # LUOT DUY NHAT tren 6 o kiem thu + tag
#
# Bien moi truong: PORT (mac dinh /dev/ttyUSB0), BAUD (115200),
#   ESPFLASH_RESET (vd "--before no-reset --after watchdog-reset" khi bo da o che do BOOT thu cong;
#   tranh dao DTR/RTS lam treo CH340 trong VM).
# Dung main() + return de khong dong terminal khi loi (giu cach cua run_t4.sh).

main() {
    local ROOT; ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
    local FW="$ROOT/fw/fw-esp32c5" PCS="$ROOT/pc/pc-sim" LOGS="$ROOT/logs"
    local PORT="${PORT:-/dev/ttyUSB0}" BAUD="${BAUD:-115200}"
    local TS; TS="$(date +%Y%m%d_%H%M%S)"
    local ELF_DIR="$FW/target_local/riscv32imac-unknown-none-elf/release"
    mkdir -p "$LOGS"
    echo "[BOARD][START] lenh=$1 port=$PORT commit=$(git -C "$ROOT" rev-parse --short HEAD) ts=$TS"
    [ -e "$PORT" ] || { echo "[BOARD][STOP] khong thay $PORT - cam bo truoc"; return 1; }

    build() { # $1 bin, $2 features (co the rong)
        # Co dinh moc thoi gian app descriptor (esp-bootloader-esp-idf) de ELF tai lap duoc;
        # mac dinh = thoi diem commit t7b-lock, co the ghi de bang bien moi truong
        export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-1796892648}"
        # Doi duong dan tuyet doi (nam trong .rodata) thanh ten co dinh; RUSTFLAGS ghi de rustflags
        # cua .cargo/config.toml nen phai giu lai -C force-frame-pointers
        local SYSROOT; SYSROOT="$(cd "$FW" && rustc --print sysroot)" || return 1
        local RF="-C force-frame-pointers --remap-path-prefix=$ROOT=/src --remap-path-prefix=$SYSROOT=/rustc --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
        echo "[BOARD][BUILD] bin=$1 features=${2:-none} source_date_epoch=$SOURCE_DATE_EPOCH"
        ( cd "$FW" && RUSTFLAGS="$RF" CARGO_TARGET_DIR="$FW/target_local" cargo build --release \
            --target riscv32imac-unknown-none-elf --bin "$1" ${2:+--features "$2"} ) || return 1
        sha256sum "$ELF_DIR/$1" | tee -a "$LOGS/firmware_sha256.txt"
    }
    flash_capture() { # $1 bin, $2 log, $3 token ket thuc, $4 timeout giay
        echo "[BOARD][FLASH] $1 -> $2 (cho '$3', toi da $4 s)"
        # Chay nen + doi token: bo im lang sau DONE nen ong tee|grep cu treo toi het timeout.
        timeout "$4" espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET -M --non-interactive "$ELF_DIR/$1" \
            > "$2" 2>&1 &
        local pid=$! n=0
        while kill -0 "$pid" 2>/dev/null; do
            if grep -q "$3" "$2"; then sleep 2; kill "$pid" 2>/dev/null; break; fi
            n=$((n + 1)); [ $((n % 30)) -eq 0 ] && echo "[BOARD][WAIT] $((n * 2)) s, $(grep -c 'RUN_DONE' "$2") luot xong"
            sleep 2
        done
        wait "$pid" 2>/dev/null
        grep -q "$3" "$2" && echo "[BOARD][OK] thay $3" || { echo "[BOARD][FAIL] khong thay $3 trong $2"; return 1; }
    }
    build_sims() {
        ( cd "$PCS" && CARGO_TARGET_DIR="$PCS/target" cargo build --release --bin cfg_sweep --bin case1_board_sim ) || return 1
    }

    case "$1" in
        t9)
            build t9_label_cases "" || return 1
            flash_capture t9_label_cases "$LOGS/T9_label_cases_board_$TS.txt" "T9B\]\[DONE" 120 || return 1
            grep '^\[T9\]' "$LOGS/T9_label_cases_board_$TS.txt" | tr -d '\r' > "$LOGS/T9_board_only_$TS.txt"
            if diff -q "$LOGS/T9_board_only_$TS.txt" "$LOGS/T9_label_cases_pc.txt" >/dev/null; then
                echo "[BOARD][T9] PASS: log bo trung tung dong voi PC ($(wc -l < "$LOGS/T9_label_cases_pc.txt") dong)"
            else
                echo "[BOARD][T9] FAIL: lech PC-bo"; diff "$LOGS/T9_board_only_$TS.txt" "$LOGS/T9_label_cases_pc.txt" | head -20; return 1
            fi ;;
        t4)
            build t4_extract_probe "" || return 1
            flash_capture t4_extract_probe "$LOGS/T4_extract_board_$TS.txt" "T4B\]\[DONE" 300 || return 1
            grep -E "T4B\]\[(PARITY|CLOCK|DEADLINE)" "$LOGS/T4_extract_board_$TS.txt"
            grep -q "code_lech=0/12.*head_fnv=87a344d1" "$LOGS/T4_extract_board_$TS.txt" \
                && echo "[BOARD][T4] PASS: ma INT8 12/12 va trong so trung PC" || { echo "[BOARD][T4] FAIL doi chieu"; return 1; } ;;
        case3-config)
            build_sims || return 1
            ( cd "$PCS" && ./target/release/cfg_sweep expect fixtures_val/features_val.csv ) > "$LOGS/T7_expect_config_pc.txt"
            build t7_case3 cfgset || return 1
            flash_capture t7_case3 "$LOGS/T7_case3_config_board_$TS.txt" "T7\]\[DONE" 3600 || return 1
            python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T7_case3_config_board_$TS.txt" \
                --expect "$LOGS/T7_expect_config_pc.txt" --case 3 ;;
        case1-config)
            build_sims || return 1
            build t7_case1 cfgset || return 1
            espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET "$ELF_DIR/t7_case1" || return 1
            python3 "$ROOT/pc/pc_case1_v2.py" --port "$PORT" --baud "$BAUD" --pace-ms 16 \
                --csv "$PCS/fixtures_val/features_val.csv" --expect "$LOGS/T7_expect_config_pc.txt" \
                --out-csv "$PCS/results/t7_case1_config_runs.csv" 2>&1 | tee "$LOGS/T7_case1_config_board_$TS.txt" ;;
        case3-m4b-config)
            # T10: M4b (MLP16 + reservoir) tren tap chon cau hinh, so voi cfg_sweep expect HEAD=mlp16
            build_sims || return 1
            ( cd "$PCS" && HEAD=mlp16 RESERVOIR=1 MLP16_W0_PATH=fixtures_folds/C/mlp16_w0.bin \
                ./target/release/cfg_sweep expect fixtures_val/features_val.csv ) > "$LOGS/T10_expect_m4b_config_pc.txt"
            build t7_case3 "cfgset,m4b" || return 1
            flash_capture t7_case3 "$LOGS/T10_case3_m4b_config_board_$TS.txt" "T7\]\[DONE" 3600 || return 1
            python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T10_case3_m4b_config_board_$TS.txt" \
                --expect "$LOGS/T10_expect_m4b_config_pc.txt" --case 3 --elf3 "$ELF_DIR/t7_case3" ;;
        case2-m4b-config)
            # T10: Case 2 Pure Rust (port firmware nhom) cung expect voi Case 3 (asm cung chuoi so)
            [ -s "$LOGS/T10_expect_m4b_config_pc.txt" ] || { echo "[BOARD][STOP] chay case3-m4b-config truoc (sinh expect)"; return 1; }
            build t7_case2 "cfgset,m4b" || return 1
            flash_capture t7_case2 "$LOGS/T10_case2_m4b_config_board_$TS.txt" "T7\]\[DONE" 3600 || return 1
            grep -E "C2\]\[(SELFTEST|RAM_TINH)" "$LOGS/T10_case2_m4b_config_board_$TS.txt"
            python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T10_case2_m4b_config_board_$TS.txt" \
                --expect "$LOGS/T10_expect_m4b_config_pc.txt" --case 2 --elf3 "$ELF_DIR/t7_case2" ;;
        kernel-probe)
            # T10 muc 16 kiem tra 2: nhan hop ngu trung bit ban Rust + thoi gian ns/lan goi
            build t11_kernel_probe "" || return 1
            flash_capture t11_kernel_probe "$LOGS/T11_kernel_probe_board_$TS.txt" "T11B\]\[DONE" 300 || return 1
            grep -E "T11\]\[(PARITY|BENCH)" "$LOGS/T11_kernel_probe_board_$TS.txt"
            grep -q "T11\]\[PARITY\].*PASS" "$LOGS/T11_kernel_probe_board_$TS.txt" || { echo "[BOARD][T11] FAIL trung bit"; return 1; } ;;
        case2-q3-config|case3r-q3i-config|case3-q3i-config)
            # T10 muc 16: Case 2 (q3), Case 3r (q3i Rust), Case 3 (q3i hop ngu) tu chay tren tap cau hinh
            local bin feat exp
            case "$1" in
                case2-q3-config)   bin=t7_case2; feat="cfgset,q3";      exp=q3 ;;
                case3r-q3i-config) bin=t7_case3; feat="cfgset,q3i";     exp=q3i ;;
                case3-q3i-config)  bin=t7_case3; feat="cfgset,q3i_asm"; exp=q3i ;;
            esac
            build "$bin" "$feat" || return 1
            flash_capture "$bin" "$LOGS/T10_${1}_board_$TS.txt" "T7\]\[DONE" 3600 || return 1
            python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T10_${1}_board_$TS.txt" \
                --expect "$LOGS/T10_expect_${exp}_config_pc.txt" --case 3 --elf3 "$ELF_DIR/$bin" ;;
        case1-q3-config)
            build_sims || return 1
            build t7_case1 "cfgset,q3" || return 1
            espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET "$ELF_DIR/t7_case1" || return 1
            python3 "$ROOT/pc/pc_case1_v2.py" --port "$PORT" --baud "$BAUD" --pace-ms 16 \
                --csv "$PCS/fixtures_val/features_val.csv" --expect "$LOGS/T10_expect_q3_config_pc.txt" \
                --out-csv "$PCS/results/t10_case1_q3_config_runs.csv" 2>&1 | tee "$LOGS/T10_case1_q3_config_board_$TS.txt" ;;
        int-all)
            # Chay tuan tu: probe -> Case 3 -> Case 3r -> Case 2 -> Case 1 (dung o buoc loi dau tien)
            local c
            for c in kernel-probe case3-q3i-config case3r-q3i-config case2-q3-config case1-q3-config; do
                bash "${BASH_SOURCE[0]}" "$c" || { echo "[BOARD][STOP] int-all dung o $c"; return 1; }
            done ;;
        case1-m4b-config)
            build_sims || return 1
            [ -s "$LOGS/T10_expect_m4b_config_pc.txt" ] || { echo "[BOARD][STOP] chay case3-m4b-config truoc (sinh expect)"; return 1; }
            build t7_case1 "cfgset,m4b" || return 1
            espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET "$ELF_DIR/t7_case1" || return 1
            python3 "$ROOT/pc/pc_case1_v2.py" --port "$PORT" --baud "$BAUD" --pace-ms 16 \
                --csv "$PCS/fixtures_val/features_val.csv" --expect "$LOGS/T10_expect_m4b_config_pc.txt" \
                --out-csv "$PCS/results/t10_case1_m4b_config_runs.csv" 2>&1 | tee "$LOGS/T10_case1_m4b_config_board_$TS.txt" ;;
        t7)
            [ "$CONFIRM_T7" = "yes" ] || { echo "[BOARD][STOP] T7 la luot duy nhat tren tap kiem thu: dat CONFIRM_T7=yes"; return 1; }
            [ -z "$(git -C "$ROOT" status --porcelain -- shared pc/pc-sim/src fw/fw-esp32c5/src pc/config_lock.json)" ] \
                || { echo "[BOARD][STOP] cay git chua sach o ma nguon/cau hinh"; return 1; }
            ( cd "$ROOT/pc" && sha256sum -c config_lock.sha256 ) || { echo "[BOARD][STOP] config_lock.json bi doi"; return 1; }
            grep -q '"approved": true' "$ROOT/pc/config_lock.json" || { echo "[BOARD][STOP] nguong chon phuong an chua duoc duyet (lock_config.py --approve)"; return 1; }
            git -C "$ROOT" tag -l | grep -q '^t7-lock$' && { echo "[BOARD][STOP] tag t7-lock da ton tai: T7 da chay"; return 1; }
            git -C "$ROOT" tag -a t7-lock -m "T7: khoa cau hinh truoc khi mo tap kiem thu" || return 1
            build_sims || return 1
            ( cd "$PCS" && ./target/release/cfg_sweep expect fixtures/features_paderborn.csv ) > "$LOGS/T7_expect_test_pc.txt"
            build t7_case1 "" || return 1
            espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET "$ELF_DIR/t7_case1" || return 1
            python3 "$ROOT/pc/pc_case1_v2.py" --port "$PORT" --baud "$BAUD" --pace-ms 16 \
                --csv "$PCS/fixtures/features_paderborn.csv" --expect "$LOGS/T7_expect_test_pc.txt" \
                --out-csv "$PCS/results/t7_case1_test_runs.csv" 2>&1 | tee "$LOGS/T7_case1_test_board_$TS.txt"
            build t7_case3 "" || return 1
            flash_capture t7_case3 "$LOGS/T7_case3_test_board_$TS.txt" "T7\]\[DONE" 7200 || return 1
            python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T7_case3_test_board_$TS.txt" \
                --expect "$LOGS/T7_expect_test_pc.txt" --case 3 \
                --case1-csv "$PCS/results/t7_case1_test_runs.csv" --tables "$ROOT/docs/T7_bang4_bang5.md" \
                --elf3 "$ELF_DIR/t7_case3" --elf1 "$ELF_DIR/t7_case1"
            git -C "$ROOT" tag -a t7-done -m "T7: hoan tat luot duy nhat tren 6 o kiem thu" && echo "[BOARD][T7] tag t7-done" ;;
        t7b)
            # T10 muc 5: lan mo thu hai tap kiem thu (D18), 4 case v3.0.0. Khoa + tag mot lan; neu CH340 treo
            # giua chung, chay lai dung case do (T7B_ONLY=case2...) - cau hinh da khoa, ket qua tat dinh.
            [ "$CONFIRM_T7B" = "yes" ] || { echo "[BOARD][STOP] T7b mo tap kiem thu: dat CONFIRM_T7B=yes"; return 1; }
            git -C "$ROOT" tag -l | grep -q '^t7b-done$' && { echo "[BOARD][STOP] tag t7b-done da ton tai"; return 1; }
            [ -z "$(git -C "$ROOT" status --porcelain -- shared pc/pc-sim/src fw/fw-esp32c5/src pc/config_lock.json)" ] \
                || { echo "[BOARD][STOP] cay git chua sach o ma nguon/cau hinh"; return 1; }
            ( cd "$ROOT/pc" && sha256sum -c config_lock.sha256 ) || { echo "[BOARD][STOP] config_lock.json bi doi"; return 1; }
            grep -q '"version": "v3.0.0"' "$ROOT/pc/config_lock.json" && grep -q '"approved": true' "$ROOT/pc/config_lock.json" \
                || { echo "[BOARD][STOP] chua khoa v3.0.0 (lock_config.py --v3 --approve)"; return 1; }
            git -C "$ROOT" tag -l | grep -q '^t7b-lock$' || git -C "$ROOT" tag -a t7b-lock -m "T7b: khoa v3.0.0 truoc lan mo thu hai tap kiem thu" || return 1
            build_sims || return 1
            local h c bin feat exp
            for h in q3 q3i; do
                [ -s "$LOGS/T7b_expect_${h}_test_pc.txt" ] || ( cd "$PCS" && HEAD=$h RESERVOIR=1 MLP16_W0_PATH=fixtures_folds/C/mlp16_w0.bin \
                    ./target/release/cfg_sweep expect fixtures/features_paderborn.csv ) > "$LOGS/T7b_expect_${h}_test_pc.txt" || return 1
            done
            for c in ${T7B_ONLY:-case3 case3r case2 case1}; do
                case "$c" in
                    case3) bin=t7_case3; feat=q3i_asm; exp=q3i ;; case3r) bin=t7_case3; feat=q3i; exp=q3i ;;
                    case2) bin=t7_case2; feat=q3; exp=q3 ;;       case1) bin=t7_case1; feat=q3; exp=q3 ;;
                esac
                build "$bin" "$feat" || return 1
                if [ "$c" = case1 ]; then
                    espflash flash --chip esp32c5 -p "$PORT" $ESPFLASH_RESET "$ELF_DIR/$bin" || return 1
                    python3 "$ROOT/pc/pc_case1_v2.py" --port "$PORT" --baud "$BAUD" --pace-ms 16 \
                        --csv "$PCS/fixtures/features_paderborn.csv" --expect "$LOGS/T7b_expect_q3_test_pc.txt" \
                        --out-csv "$PCS/results/t7b_case1_test_runs.csv" 2>&1 | tee "$LOGS/T7b_case1_test_board_$TS.txt"
                    grep -q "C1\]\[DONE\].*lech=0 " "$LOGS/T7b_case1_test_board_$TS.txt" || { echo "[BOARD][STOP] t7b dung o case1"; return 1; }
                else
                    flash_capture "$bin" "$LOGS/T7b_${c}_test_board_$TS.txt" "T7\]\[DONE" 7200 || return 1
                    python3 "$ROOT/scripts/compare_board_pc.py" --board "$LOGS/T7b_${c}_test_board_$TS.txt" \
                        --expect "$LOGS/T7b_expect_${exp}_test_pc.txt" --case 3 --elf3 "$ELF_DIR/$bin" || { echo "[BOARD][STOP] t7b dung o $c"; return 1; }
                fi
            done
            [ -z "$T7B_ONLY" ] && git -C "$ROOT" tag -a t7b-done -m "T7b: xong 4 case tren tap kiem thu" && echo "[BOARD][T7b] tag t7b-done" ;;
        *) echo "[BOARD][STOP] lenh khong ho tro: $1"; return 1 ;;
    esac
    echo "[BOARD][DONE] lenh=$1"
}

main "$@"
