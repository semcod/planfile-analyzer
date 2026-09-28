import tempfile
import time
from pathlib import Path
from planfile_analyzer import scan_directory, HAS_RUST_ANALYZER


def create_synthetic_codebase(root: Path, num_files: int = 500):
    for i in range(num_files):
        sub = root / f"pkg_{i % 25}"
        sub.mkdir(exist_ok=True, parents=True)
        py_file = sub / f"service_{i}.py"
        py_file.write_text(f'''
"""Service module {i} for planfile SDLC benchmark."""

import os
import sys

# TODO: Refactor endpoint validation logic for {i}
# FIXME: Memory leak under high concurrency in worker {i}
# HACK: Temporary workaround for legacy serialization

def process_item_{i}(data):
    # OPTIMIZE: Use vectorized SIMD for data transforms
    # coverage: 82.5%
    # complexity: 4.2
    if not data:
        return None
    return {{"status": "ok", "id": {i}}}
''')


def run_benchmark():
    num_files = 2000
    print("=" * 70)
    print("BENCHMARK: planfile-analyzer (Rust) vs Python FileAnalyzer")
    print(f"Creating synthetic codebase with {num_files} source files...")
    print("=" * 70)

    with tempfile.TemporaryDirectory() as tmp_dir:
        root = Path(tmp_dir)
        create_synthetic_codebase(root, num_files)

        # 1. Pure Python FileAnalyzer
        print("Running Pure Python FileAnalyzer...")
        from planfile.analysis.file_analyzer import FileAnalyzer
        t0 = time.perf_counter()
        py_res = FileAnalyzer().analyze_directory(root, patterns=['*.py'])
        py_issues, py_metrics, py_tasks = py_res['issues'], py_res['metrics'], py_res['tasks']
        py_time = (time.perf_counter() - t0) * 1000

        # 2. Rust parallel scan_directory
        print("Running planfile-analyzer (Rust parallel)...")
        rust_times = []
        for _ in range(5):
            t0 = time.perf_counter()
            rs_issues, rs_metrics, rs_tasks = scan_directory(root)
            rust_times.append((time.perf_counter() - t0) * 1000)
        rs_time = sum(rust_times) / len(rust_times)

        speedup = py_time / rs_time

        print("\n" + "=" * 70)
        print(f"{'Metoda skanowania':<42} | {'Czas [ms]':<12} | {'Przyspieszenie':<14}")
        print("-" * 72)
        print(f"{'Python FileAnalyzer (single-thread)':<42} | {py_time:>9.2f} ms | {'1.0x (baza)':<14}")
        print(f"{'planfile-analyzer Rust (Rayon + Ignore)':<42} | {rs_time:>9.2f} ms | {speedup:>10.1f}x")
        print("=" * 72)
        print(f"Znalezione issues: Python={len(py_issues)}, Rust={len(rs_issues)}")
        print(f"Znalezione metrics: Python={len(py_metrics)}, Rust={len(rs_metrics)}")
        print(f"Zysk czasowy: z {py_time:.1f} ms do {rs_time:.2f} ms ({speedup:.1f}x szybciej!)")


if __name__ == "__main__":
    run_benchmark()
