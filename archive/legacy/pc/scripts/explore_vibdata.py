#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Script khám phá dữ liệu rung (Mục 4.1 Hướng dẫn thực nghiệm).
Vẽ 3 biểu đồ: Dạng sóng, RMS/Crest Factor, Phổ Welch từ file .mat gốc qua vibdata.
"""
import os
import numpy as np
import pandas as pd
import matplotlib.pyplot as plt
from scipy.signal import welch
from vibdata.raw import PU_raw

# Cấu hình theo đề cương (Tập chọn cấu hình)
BEARINGS = ["K004", "KI14", "KA16"]
CONDITIONS = ["N15_M07_F10", "N09_M07_F10"]
RECORD = 1  # Chọn lần đo đầu tiên để minh họa
OUTPUT_DIR = "pc/docs"
ROOT_DIR = "pc/data/paderborn_vibdata"

def get_signal(bearing, condition, record):
    """Tải tín hiệu từ vibdata, trả về mảng 1D và tần số lấy mẫu."""
    try:
        # 1. Khởi tạo dataset PU_raw (không download vì đã có sẵn)
        D = PU_raw(root_dir=ROOT_DIR, download=False)
        meta = D.getMetaInfo()
        
        # 2. Lọc theo bearing, condition, record
        # vibdata thường dùng các cột này trong meta
        mask = (meta['bearing'] == bearing) & (meta['condition'] == condition) & (meta['record'] == record)
        
        if not mask.any():
            print(f"[LOI] Khong tim thay {bearing} {condition} {record} trong meta")
            return None, 64000
            
        idx = meta[mask].index[0]
        
        # 3. Lấy tín hiệu
        data = D[idx]
        if isinstance(data, dict):
            sig_array = data['signal']
            fs = data.get('sample_rate', 64000)
        else:
            sig_array = data
            fs = meta.loc[idx, 'sample_rate']
            
        return np.array(sig_array).flatten(), float(fs)
    except Exception as e:
        print(f"[LOI] Khong the doc {bearing} {condition} {record}: {e}")
        return None, 64000

def calc_rms_crest(signal):
    """Tính RMS và Crest Factor sau khi loại bỏ thành phần DC."""
    if signal is None or len(signal) == 0:
        return 0.0, 0.0
    u = signal - np.mean(signal)
    rms = np.sqrt(np.mean(u**2))
    if rms == 0:
        return 0.0, 0.0
    crest = np.max(np.abs(u)) / rms
    return float(rms), float(crest)

def main():
    print("[EXPLORE] Bat dau khoi tao du lieu...")
    
    # Đảm bảo thư mục output tồn tại
    os.makedirs(OUTPUT_DIR, exist_ok=True)
    
    # Lưu trữ kết quả để vẽ biểu đồ 2
    stats = []
    
    plt.figure(figsize=(15, 12))
    
    # ==========================================
    # HÌNH 1: Dạng sóng theo thời gian (1 giây đầu tiên = 64000 mẫu)
    # ==========================================
    print("[EXPLORE] Ve Hinh 1: Dang song theo thoi gian (K004)")
    plt.subplot(3, 1, 1)
    has_data_1 = False
    for cond in CONDITIONS:
        signal, fs = get_signal("K004", cond, RECORD)
        if signal is not None:
            has_data_1 = True
            t = np.arange(len(signal[:int(fs)])) / fs  # 1 giây đầu
            label = "1500 rpm" if "N15" in cond else "900 rpm"
            plt.plot(t, signal[:int(fs)], label=label, alpha=0.8)
    
    if has_data_1:
        plt.title("Hinh 1: Dang song 1 giay dau tien - O K004 (Khoe)")
        plt.xlabel("Thoi gian (s)")
        plt.ylabel("Bien do")
        plt.legend()
        plt.grid(True, alpha=0.3)
    else:
        plt.title("Hinh 1: Khong co du lieu")

    # ==========================================
    # HÌNH 2: Biên độ (RMS và Crest Factor) theo ổ và tốc độ
    # ==========================================
    print("[EXPLORE] Ve Hinh 2: RMS va Crest Factor theo o")
    plt.subplot(3, 1, 2)
    
    x_positions = np.arange(len(BEARINGS))
    width = 0.35
    
    rms_n15, rms_n09 = [], []
    
    for i, bearing in enumerate(BEARINGS):
        # N15
        sig_n15, _ = get_signal(bearing, "N15_M07_F10", RECORD)
        r_n15, _ = calc_rms_crest(sig_n15)
        rms_n15.append(r_n15)
        
        # N09
        sig_n09, _ = get_signal(bearing, "N09_M07_F10", RECORD)
        r_n09, _ = calc_rms_crest(sig_n09)
        rms_n09.append(r_n09)
        
        stats.append({"bearing": bearing, "rms_n15": r_n15, "rms_n09": r_n09})

    plt.bar(x_positions - width/2, rms_n15, width, label='1500 rpm (N15)', color='blue', alpha=0.7)
    plt.bar(x_positions + width/2, rms_n09, width, label='900 rpm (N09)', color='orange', alpha=0.7)
    
    plt.title("Hinh 2: Bien do RMS theo o va toc do")
    plt.xlabel("Ma o")
    plt.ylabel("RMS")
    plt.xticks(x_positions, BEARINGS)
    plt.legend()
    plt.grid(True, axis='y', alpha=0.3)

    # ==========================================
    # HÌNH 3: Phổ công suất Welch (PSD)
    # ==========================================
    print("[EXPLORE] Ve Hinh 3: Pho cong suat Welch (K004)")
    plt.subplot(3, 1, 3)
    has_data_3 = False
    for cond in CONDITIONS:
        signal, fs = get_signal("K004", cond, RECORD)
        if signal is not None:
            has_data_3 = True
            # Welch PSD: nperseg=1024 (khop voi WINDOW_SIZE cua data_loader)
            f, pxx = welch(signal, fs=fs, nperseg=1024, scaling='density')
            label = "1500 rpm" if "N15" in cond else "900 rpm"
            plt.semilogy(f, pxx, label=label, alpha=0.8)
            
    if has_data_3:
        plt.title("Hinh 3: Pho cong suat Welch (PSD) - O K004")
        plt.xlabel("Tan so (Hz)")
        plt.ylabel("Mat do pho cong suat (V^2/Hz)")
        plt.xlim(0, 5000)  # Chi hien thi den 5kHz de de quan sat
        plt.legend()
        plt.grid(True, alpha=0.3)
    else:
        plt.title("Hinh 3: Khong co du lieu")

    plt.tight_layout()
    output_path = os.path.join(OUTPUT_DIR, "explore_vibdata_3plots.png")
    plt.savefig(output_path, dpi=300)
    print(f"[EXPLORE] Da luu 3 bieu do tai: {output_path}")
    
    # In bang thong ke RMS de tra loi cau hoi de cuong
    print("\n[EXPLORE] Bang tong hop RMS:")
    print(f"{'O':<10} | {'RMS 1500rpm':<15} | {'RMS 900rpm':<15}")
    print("-" * 45)
    for s in stats:
        print(f"{s['bearing']:<10} | {s['rms_n15']:<15.4f} | {s['rms_n09']:<15.4f}")

if __name__ == "__main__":
    main()
