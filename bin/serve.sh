#!/bin/bash
set -e

CARGO_PROFILE_RELEASE_OPT_LEVEL=s trunk build --release
python3 -m http.server 8080 --bind 0.0.0.0 --directory dist
