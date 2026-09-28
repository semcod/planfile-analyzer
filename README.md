# planfile-analyzer

Ultra-fast code analyzer, task/metric extractor and repo scanner for planfile written in Rust with PyO3 bindings.

## Features

- **Ripgrep-speed File Scanning**: Walks directories using `ignore` crate, respecting `.gitignore` and skipping excluded directories (`.venv`, `node_modules`, etc.).
- **Multithreaded Pattern Extraction**: Searches files in parallel using `rayon` and precompiled regexes.
- **Task & Issue Extraction**: Extracts `TODO`, `FIXME`, `BUG`, `HACK`, `OPTIMIZE`, `REFACTOR` with line numbers, priorities, categories.
- **Metric Extraction**: Parses `coverage`, `CC`, `complexity`, `errors`, `warnings`, `performance` and TOON files (`CC̄`).
