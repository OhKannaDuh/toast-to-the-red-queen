#!/bin/bash
set -e

features_arg=()
if [ "$#" -gt 0 ]; then
    local_ifs="$IFS"
    IFS=','
    features_arg=(--features "$*")
    IFS="$local_ifs"
fi

trunk serve --address 0.0.0.0 --port 8080 "${features_arg[@]}"
