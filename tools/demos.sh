#!/usr/bin/env bash
# demos.sh <folder of crawrad-demos> [target dir]
#
# Tests the finished programs of https://github.com/ModernRustWorks/crawrad-demos with
# the CrawRAD of THIS tree: each one is generated again by the generator that is here,
# built with the crates that are here, and has its own tests and clippy run. So a change
# that would break a program somebody made is seen before it is merged.
#
# It writes in the folder it is given: use a clone of its own.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
command -v cygpath > /dev/null && here="$(cygpath -m "$here")"
demos="$(cd "$1" && pwd)"
target="${2:-$here/target}"
cd "$here"

for manifest in "$demos"/*/*/Cargo.toml; do
  workspace="$(dirname "$manifest")"
  name="$(basename "$workspace")"
  echo "== $name"
  if compgen -G "$workspace/$name/*.crawflow" > /dev/null; then
    cargo run -q --target-dir "$target" -p crawrad-game --example regenerate_game -- "$workspace/$name"
  elif compgen -G "$workspace/$name/src/*.crawform" > /dev/null; then
    cargo run -q --target-dir "$target" -p crawrad-codegen --example regenerate_project -- "$workspace/$name"
  fi
  mkdir -p "$workspace/.cargo"
  {
    echo '[patch."https://github.com/ModernRustWorks/crawrad"]'
    for crate in $(sed -nE 's/^([a-z0-9-]+) = \{.*ModernRustWorks\/crawrad".*/\1/p' "$workspace/$name/Cargo.toml"); do
      folder=crates
      [ -d "$here/$folder/$crate" ] || folder=components
      echo "$crate = { path = \"$here/$folder/$crate\" }"
    done
    echo '[patch.crates-io]'
    for crate in makepad-platform makepad-draw makepad-widgets; do
      echo "$crate = { path = \"$here/vendor/$crate\" }"
    done
  } > "$workspace/.cargo/config.toml"
  # From its folder: that is where cargo looks for the file above.
  (cd "$workspace" && cargo test -q --target-dir "$target" && cargo clippy -q --all-targets --target-dir "$target" -- -D warnings)
done
