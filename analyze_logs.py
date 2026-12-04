#!/usr/bin/env python3
"""Phan tich log Case 1 va Case 3, tao bang so sanh."""
import re, csv, sys, os
from collections import defaultdict

def parse_log(filepath):
    """Parse log file va tra ve danh sach ket qua."""
    if not os.path.exists(filepath):
        print(f"[ERR] Khong tim thay {filepath}")
        return None
    
    with open(filepath, 'r', encoding='utf-8', errors='ignore') as f:
        content = f.read()
    
    # Xac dinh case
    case_name = "Unknown"
    if "case=1" in content:
        case_name = "Case 1 (Rust+Python UART)"
    elif "case=3 asm-replay" in content:
        case_name = "Case 3 (Rust+Assembly)"
    elif "case=2" in content:
        case_name = "Case 2 (Pure Rust)"
    
    # Parse tung luot chay
    runs = []
    pattern = re.compile(
        r'\[T5\]\[RUN\].*?seed=(\d+) sched=(\w+).*?'
        r'\[T5\]\[BA\].*?ba_new=([\d.]+).*?ba_truoc=([\d.]+).*?'
        r'ba_sau=([\d.]+).*?forget=([\d.-]+).*?'
        r'\[T5\]\[LABEL\].*?match=([\d.]+).*?'
        r'\[T5\]\[TIME\].*?p50=(\d+) p95=(\d+) max=(\d+) over=(\d+).*?steps=(\d+)',
        re.DOTALL
    )
    
    for m in pattern.finditer(content):
        runs.append({
            'seed': int(m.group(1)),
            'sched': m.group(2),
            'ba_new': float(m.group(3)),
            'ba_truoc': float(m.group(4)),
            'ba_sau': float(m.group(5)),
            'forget': float(m.group(6)),
            'match': float(m.group(7)),
            'p50': int(m.group(8)),
            'p95': int(m.group(9)),
            'max_us': int(m.group(10)),
            'over': int(m.group(11)),
            'steps': int(m.group(12)),
        })
    
    # Parse RAM
    ram_match = re.search(r'\[T5\]\[RAM\].*?peak_stack=(\d+).*?pool_static=(\d+)', content)
    ram_total = int(ram_match.group(1)) + int(ram_match.group(2)) if ram_match else 0
    
    return {
        'case': case_name,
        'runs': runs,
        'ram': ram_total,
        'n_runs': len(runs)
    }

def aggregate(runs, sched):
    """Tinh trung binh va do lech chuan cho mot lich."""
    subset = [r for r in runs if r['sched'] == sched]
    if not subset:
        return None
    
    n = len(subset)
    avg = lambda key: sum(r[key] for r in subset) / n
    std = lambda key: (sum((r[key] - avg(key))**2 for r in subset) / max(n-1, 1)) ** 0.5 if n > 1 else 0
    
    return {
        'n': n,
        'ba_new': (avg('ba_new'), std('ba_new')),
        'forget': (avg('forget'), std('forget')),
        'match': (avg('match'), std('match')),
        'p50': (avg('p50'), std('p50')),
        'p95': (avg('p95'), std('p95')),
        'max_us': (avg('max_us'), std('max_us')),
        'over_pct': (avg('over') / avg('steps') * 100 if avg('steps') > 0 else 0, 0),
    }

def print_comparison(results):
    """In bang so sanh."""
    print("\n" + "="*100)
    print("BANG 5: SO SANH HIEU NANG BA PHUONG AN")
    print("="*100)
    
    for case_name, data in results.items():
        print(f"\n{case_name}:")
        print(f"  So luot chay: {data['n_runs']}")
        print(f"  RAM dinh: {data['ram']:,} bytes")
        
        for sched in ['roi', 'dot']:
            agg = aggregate(data['runs'], sched)
            if agg:
                sched_name = "Rai (roi)" if sched == 'roi' else "Dot (dot)"
                print(f"\n  Lich {sched_name}:")
                print(f"    BA moi:      {agg['ba_new'][0]:.2f} ± {agg['ba_new'][1]:.2f} %")
                print(f"    Murc quen:   {agg['forget'][0]:.2f} ± {agg['forget'][1]:.2f} diem %")
                print(f"    Nhan khop:   {agg['match'][0]:.2f} ± {agg['match'][1]:.2f} %")
                print(f"    P50:         {agg['p50'][0]:.0f} ± {agg['p50'][1]:.0f} µs")
                print(f"    P95:         {agg['p95'][0]:.0f} ± {agg['p95'][1]:.0f} µs")
                print(f"    Max:         {agg['max_us'][0]:.0f} ± {agg['max_us'][1]:.0f} µs")
                print(f"    Qua han:     {agg['over_pct'][0]:.4f} %")

def save_csv(results, filename='bang5_results.csv'):
    """Luu ket qua ra CSV."""
    with open(filename, 'w', newline='', encoding='utf-8') as f:
        writer = csv.writer(f)
        writer.writerow(['Case', 'Lich', 'BA_moi_avg', 'BA_moi_std', 'Forget_avg', 'Forget_std',
                        'Match_avg', 'P50_avg', 'P95_avg', 'Max_avg', 'Over_pct', 'RAM_bytes'])
        
        for case_name, data in results.items():
            for sched in ['roi', 'dot']:
                agg = aggregate(data['runs'], sched)
                if agg:
                    writer.writerow([
                        case_name, sched,
                        f"{agg['ba_new'][0]:.2f}", f"{agg['ba_new'][1]:.2f}",
                        f"{agg['forget'][0]:.2f}", f"{agg['forget'][1]:.2f}",
                        f"{agg['match'][0]:.2f}",
                        f"{agg['p50'][0]:.0f}", f"{agg['p95'][0]:.0f}", f"{agg['max_us'][0]:.0f}",
                        f"{agg['over_pct'][0]:.4f}",
                        data['ram']
                    ])
    print(f"\n[OK] Da luu ket qua vao {filename}")

if __name__ == '__main__':
    if len(sys.argv) < 2:
        print("Usage: python3 analyze_logs.py <log1> [log2] ...")
        sys.exit(1)
    
    results = {}
    for filepath in sys.argv[1:]:
        data = parse_log(filepath)
        if data:
            results[data['case']] = data
            print(f"[OK] Da parse {filepath}: {data['n_runs']} luot, RAM={data['ram']:,} bytes")
    
    if results:
        print_comparison(results)
        save_csv(results)
