#!/usr/bin/env bash
# Creates or updates .venv/ at the repository root for Python development.
# The environment has an editable install of dbt_antlr and the `dev`
# dependency group of python/pyproject.toml. Set PYTHON to use a different
# interpreter (Python 3.10 or later).
set -euo pipefail

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
venv="$repo/.venv"

"${PYTHON:-python3}" -m venv "$venv"
# `pip install --group` needs pip 25.1 or later.
"$venv/bin/python" -m pip install --quiet --upgrade "pip>=25.1"
"$venv/bin/python" -m pip install --quiet \
    --editable "$repo/python" --group "$repo/python/pyproject.toml:dev"
echo "Python environment ready: $venv"
