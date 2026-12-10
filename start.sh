#!/usr/bin/env bash
# Startet den Block Webbrowser (setzt die GNU-Toolchain in den PATH).
export PATH="/c/msys64/ucrt64/bin:$PATH"
cd "$(dirname "$0")"
exec cargo run -p app "$@"
