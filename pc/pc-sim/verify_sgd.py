#!/usr/bin/env python3
import pandas as pd
import numpy as np

def softmax(x):
    e_x = np.exp(x - np.max(x)) # Stable softmax
    return e_x / e_x.sum(axis=0)

df = pd.read_csv('pc/pc-sim/fixtures_val/sgd_verify.csv')

# Khởi tạo W (3x16) và b (3) bằng 0.0 (giống LinearHead::zeros())
W = np.zeros((3, 16), dtype=np.float32)
b = np.zeros(3, dtype=np.float32)
lr = 0.1

print("STEP,LABEL,PRED,W0_0,W0_15,W1_0,W1_15,W2_0,W2_15,B0,B1,B2")

for idx, row in df.iterrows():
    # Lấy 16 đặc trưng INT8 và ép kiểu sang FP32 (giống Quant::identity())
    z = row[['z0','z1','z2','z3','z4','z5','z6','z7','z8','z9','z10','z11','z12','z13','z14','z15']].values.astype(np.float32)
    true_label = int(row['class'])
    
    # 1. Dự đoán
    logits = np.dot(W, z) + b
    probs = softmax(logits)
    pred_label = int(np.argmax(probs))
    
    # 2. SGD Step (Cross-Entropy Gradient)
    grad = probs.copy()
    grad[true_label] -= 1.0
    
    W -= lr * np.outer(grad, z)
    b -= lr * grad
    
    # In ra các trọng số đại diện để đối chiếu (giữ log gọn nhưng đủ để verify)
    print(f"{idx},{true_label},{pred_label},{W[0,0]:.6f},{W[0,15]:.6f},{W[1,0]:.6f},{W[1,15]:.6f},{W[2,0]:.6f},{W[2,15]:.6f},{b[0]:.6f},{b[1]:.6f},{b[2]:.6f}")

print("PYTHON_DONE")
