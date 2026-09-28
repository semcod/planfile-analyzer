import tempfile
from pathlib import Path
from planfile_analyzer import scan_directory, analyze_file, HAS_RUST_ANALYZER


def test_has_rust_analyzer():
    assert HAS_RUST_ANALYZER is True


def test_analyze_file_extracts_todos():
    with tempfile.TemporaryDirectory() as tmp_dir:
        f = Path(tmp_dir) / "sample.py"
        f.write_text(
            '# TODO: Add authentication token support\n'
            '# FIXME: Fix null pointer exception in user lookup\n'
            '# BUG: Race condition on write\n'
            'coverage = 85.5%\n'
            'def hello():\n'
            '    return "world"\n'
        )

        issues, metrics, tasks = analyze_file(f)
        assert len(issues) == 3
        # Check issues extracted
        tags = [i["tags"][0] for i in issues]
        assert "todo" in tags
        assert "fixme" in tags
        assert "bug" in tags

        # Check metrics extracted
        cov = [m for m in metrics if m["name"] == "coverage"]
        assert len(cov) == 1
        assert cov[0]["value"] == 85.5


def test_scan_directory_parallel():
    with tempfile.TemporaryDirectory() as tmp_dir:
        d = Path(tmp_dir)
        (d / "sub").mkdir()
        (d / "sub" / "a.py").write_text("# TODO: task a\n")
        (d / "sub" / "b.py").write_text("# HACK: quick workaround\n")

        issues, metrics, tasks = scan_directory(d)
        assert len(issues) == 2
