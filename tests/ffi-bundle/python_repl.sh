#!/usr/bin/env bash
# Build the test bundle as the Python package antlr_test_bundle, the same as
# python/tests/conftest.py does. Then start an interactive Python session that
# has the package on the import path and its modules imported.
# The interpreter is .venv/bin/python (see python/setup_venv.sh). Set PYTHON to
# use a different interpreter that has dbt_antlr, cffi, and setuptools.
set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export WORKSPACE_ROOT

exec "${PYTHON:-$WORKSPACE_ROOT/.venv/bin/python}" -i -c '
import os
import shutil
import sys
from pathlib import Path

from dbt_antlr import build

repo = Path(os.environ["WORKSPACE_ROOT"])
output_dir = repo / "target" / "ffi-bundle-python"
package_dir = output_dir / "antlr_test_bundle"
shutil.rmtree(package_dir, ignore_errors=True)
package_dir.mkdir(parents=True)
(package_dir / "__init__.py").write_text("", encoding="utf-8")
for pattern in ("*_lexer.py", "*_parser.py"):
    for module in (repo / "tests" / "ffi-bundle" / "python" / "gen").glob(pattern):
        shutil.copy(module, package_dir / module.name)
library = build.build_staticlib(
    "dbt-antlr-ffi-test-bundle",
    manifest_path=repo / "Cargo.toml",
    features=["arena-allocation-limit"],
    cwd=repo,
)
build.compile_bundle("antlr_test_bundle._native", library, output_dir)
sys.path.insert(0, str(output_dir))

import dbt_antlr
from antlr_test_bundle import (
    _native,
    csv_lexer,
    csv_parser,
    keywords_lexer,
    keywords_parser,
    labelkinds_lexer,
    labelkinds_parser,
    labels_lexer,
    labels_parser,
)

print(f"antlr_test_bundle: {package_dir}")
'
