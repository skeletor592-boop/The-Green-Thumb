#!/usr/bin/env bash
# The four kinds of letter the guide is set in, from npm: fonts.sh <where to>
set -euo pipefail
to=$(mkdir -p "$1" && cd "$1" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
get() { # package, file in it, what the guide calls it
  local at="$work/${1//\//_}"
  if [ ! -d "$at" ]; then
    mkdir "$at"
    (cd "$at" && npm pack --silent "$1" >/dev/null && tar xzf ./*.tgz)
  fi
  cp "$at/package/files/$2" "$to/$3.woff2"
}
get @fontsource-variable/grenze-gotisch grenze-gotisch-latin-wght-normal.woff2 black
get @fontsource-variable/sofia-sans sofia-sans-latin-wght-normal.woff2 text
get @fontsource-variable/sofia-sans sofia-sans-latin-wght-italic.woff2 text-italic
get @fontsource-variable/sofia-sans-condensed sofia-sans-condensed-latin-wght-normal.woff2 slim
get @fontsource/vt323 vt323-latin-400-normal.woff2 dot
