"""Ultra-fast code analyzer, task/metric extractor and repo scanner with Rust acceleration."""

from __future__ import annotations

from pathlib import Path
from typing import Any

try:
    from .planfile_analyzer_rs import (
        scan_directory as _rs_scan_directory,
        analyze_file as _rs_analyze_file,
    )
    HAS_RUST_ANALYZER = True
except ImportError:
    try:
        from planfile_analyzer_rs import (
            scan_directory as _rs_scan_directory,
            analyze_file as _rs_analyze_file,
        )
        HAS_RUST_ANALYZER = True
    except ImportError:
        HAS_RUST_ANALYZER = False


def scan_directory(root_path: str | Path = ".") -> tuple[list[dict], list[dict], list[dict]]:
    """Scan directory recursively and extract issues, metrics and tasks."""
    p = str(root_path)
    if HAS_RUST_ANALYZER:
        return _rs_scan_directory(p)
    # Python fallback using FileAnalyzer
    from planfile.analysis.file_analyzer import FileAnalyzer
    issues, metrics, tasks = FileAnalyzer().analyze_directory(Path(p))
    return (
        [i.__dict__ if hasattr(i, "__dict__") else i for i in issues],
        [m.__dict__ if hasattr(m, "__dict__") else m for m in metrics],
        [t.__dict__ if hasattr(t, "__dict__") else t for t in tasks],
    )


def analyze_file(file_path: str | Path) -> tuple[list[dict], list[dict], list[dict]]:
    """Analyze a single file and extract issues, metrics and tasks."""
    p = str(file_path)
    if HAS_RUST_ANALYZER:
        return _rs_analyze_file(p)
    from planfile.analysis.file_analyzer import FileAnalyzer
    issues, metrics, tasks = FileAnalyzer().analyze_file(Path(p))
    return (
        [i.__dict__ if hasattr(i, "__dict__") else i for i in issues],
        [m.__dict__ if hasattr(m, "__dict__") else m for m in metrics],
        [t.__dict__ if hasattr(t, "__dict__") else t for t in tasks],
    )


__all__ = ["scan_directory", "analyze_file", "HAS_RUST_ANALYZER"]
