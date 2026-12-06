#!/usr/bin/env python3
"""Phan tich ket qua quet r tren tap chon cau hinh."""
import re, sys

def parse_log(filepath):
    with open(filepath, 'r', encoding='utf-8', errors='ignore') as f:
        content = f.read()
    
    runs = []
    pattern = re.compile(
        r'\[T5\]\[RUN\].*?seed=(\d+) sched=(\w+).*?'
        r'\[T5\]\[BA\].*?ba_new=([\d.]+).*?forget=([\d.-]+).*?'
        r'\[T5\]\[TIME\].*?p95=(\d+).*?over=(\d+).*?steps=(\d+)',
        re.DOTALL
    )
    
    for m in pattern.finditer(content):
        runs.append({
            'seed': int(m.group(1)),
            'sched': m.group(2),
            'ba_new': float(m.group(3)),
            'forget': float(m.group(4)),
            'p95': int(m.group(5)),
            'over': int(m.group(6)),
            'steps': int(m.group(7))
        })
    
    return runs

def aggregate(runs, sched):
    subset = [r for r in runs if r['sched'] == sched]
    if not subset:
        return None
    n = len(subset)
    avg = lambda key: sum(r[key] for r in subset) / n
    return {
        'n': n,
        'ba_new': avg('ba_new'),
        'forget': avg('forget'),
        'p95': avg('p95'),
        'over_pct': avg('over') / avg('steps') * 100 if avg('steps') > 0 else 0
    }

print("="*80)
print("BANG SO SANH 3 MUC r (tap chon cau hinh: K004, KI14, KA16)")
print("="*80)

for r_val, logfile in [(0, 'log_case3_cfg_r0.txt'), (25, 'log_case3_cfg_r25.txt'), (50, 'log_case3_cfg_r50.txt')]:
    runs = parse_log(logfile)
    print(f"\n--- r = {r_val}% ({len(runs)} luot) ---")
    
    for sched in ['roi', 'dot']:
        agg = aggregate(runs, sched)
        if agg:
            sched_name = "Rai (roi)" if sched == 'roi' else "Dot (dot)"
            print(f"  {sched_name}:")
            print(f"    BA moi:   {agg['ba_new']:.2f}%")
            print(f"    Quen:     {agg['forget']:.2f} diem %")
            print(f"    P95:      {agg['p95']:.0f} us")
            print(f"    Qua han:  {agg['over_pct']:.4f}%")

print("\n" + "="*80)
print("TIEU CHI CHON r TOI UU (theo de cuong):")
print("1. Forget <= Forget tai r=0%")
print("2. BA moi cao nhat")
print("3. Neu bang nhau -> chon forget thap hon -> chon r nho hon")
print("="*80)
