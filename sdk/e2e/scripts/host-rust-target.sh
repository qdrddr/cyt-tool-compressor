#!/usr/bin/env bash
set -euo pipefail
rustc -vV | sed -n 's/^host: //p'
