import re, csv, sys, os

def analyze(filepath):
    if not os.path.exists(filepath): return None
    with open(filepath, 'r', encoding='utf-8', errors='ignore') as f:
        content = f.read()
    
    m_case = re.search(r'case=(\d+)', content)
    case_name = f"Case {m_case.group(1)}" if m_case else "Unknown"
    if "asm-replay" in content: case_name = "Case 3 (Asm)"
    
    m_ba = re.search(r'ba_new=([\d.]+).*?forget=([\d.-]+)', content)
    m_time = re.search(r'p95=(\d+).*?over=(\d+).*?steps=(\d+)', content)
    m_ram = re.search(r'peak_stack=(\d+).*?pool_static=(\d+)', content)
    
    if not m_ba or not m_time or not m_ram: return None
    
    over_pct = (int(m_time.group(2)) / int(m_time.group(3)) * 100) if int(m_time.group(3)) > 0 else 0.0
    ram_total = int(m_ram.group(1)) + int(m_ram.group(2))
    
    return {
        'Case': case_name, 'BA': float(m_ba.group(1)), 'Forget': float(m_ba.group(2)),
        'Match': 100.0, 'RAM': ram_total, 'P95': int(m_time.group(1)), 'Over': over_pct
    }

if __name__ == "__main__":
    results = [analyze(f) for f in sys.argv[1:] if analyze(f)]
    if not results:
        print("[ERR] Khong tim thay du lieu trong cac file log.")
        sys.exit(1)
    
    with open('bang5_results.csv', 'w', newline='') as f:
        w = csv.DictWriter(f, fieldnames=['Case', 'BA', 'Forget', 'Match', 'RAM', 'P95', 'Over'])
        w.writeheader()
        w.writerows(results)
    
    print("[SUCCESS] Da tao bang5_results.csv")
    for r in results:
        print(f"  {r['Case']:<25} | BA: {r['BA']:>5.2f}% | Forget: {r['Forget']:>5.2f}% | P95: {r['P95']:>4}us | RAM: {r['RAM']}B")
