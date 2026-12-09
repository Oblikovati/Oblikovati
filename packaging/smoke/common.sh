#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-2.0-only
# Shared out-of-tree native package smoke assertions across Linux, Windows, and macOS.
set -euo pipefail

resolve_host_path() {
  local raw="$1"
  if command -v cygpath >/dev/null 2>&1; then
    cygpath -m "$raw"
  else
    printf '%s' "$raw"
  fi
}

verify_bundled_resources() {
  local res_dir="$1"
  local meta_dir="$2"
  for rel in \
    "templates/Standard.opd" \
    "templates/Standard.oad" \
    "templates/Standard.odd" \
    "catalogs/00-default.yaml" \
    "fonts/Inter-Regular.ttf" \
    "NOTICES"; do
    test -s "$res_dir/$rel" || {
      echo "smoke: missing or empty resource $res_dir/$rel" >&2
      exit 1
    }
  done
  for meta in "LICENSE" "release-manifest.json"; do
    test -s "$meta_dir/$meta" || {
      echo "smoke: missing or empty metadata $meta_dir/$meta" >&2
      exit 1
    }
  done
}

verify_cli_and_headless_wire() {
  local cli_bin="$1"
  local gui_bin="$2"
  local work_dir="$3"

  local cli_ver gui_ver
  cli_ver="$("$cli_bin" --version)"
  gui_ver="$("$gui_bin" --version)"
  printf '%s\n' "$cli_ver" | grep -q "oblikovati-cli " || {
    echo "smoke: unexpected CLI --version output: $cli_ver" >&2
    exit 1
  }
  printf '%s\n' "$gui_ver" | grep -q "oblikovati " || {
    echo "smoke: unexpected GUI --version output: $gui_ver" >&2
    exit 1
  }

  local part_path copy_path
  part_path="$(resolve_host_path "$work_dir/smoke-part.opd")"
  copy_path="$(resolve_host_path "$work_dir/smoke-copy.opd")"
  "$cli_bin" new part "$part_path"
  test -s "$work_dir/smoke-part.opd"
  "$cli_bin" info "$part_path" --json | grep -q '"part"'
  "$cli_bin" save-as "$part_path" "$copy_path"
  test -s "$work_dir/smoke-copy.opd"
  "$cli_bin" update status --json | grep -q '"manifest_url"'

  local wire_out="$work_dir/wire-replies.jsonl"
  OBLIKOVATI_DISABLE_AUTO_UPDATE=1 "$gui_bin" --wire-stdio >"$wire_out" <<'EOF'
{"id":1,"method":"documents.create","params":{"type":"part","name":"SmokeCylinder"}}
{"id":2,"method":"sketch.create","params":{"plane":"xy"}}
{"id":3,"method":"sketch.addEntity","params":{"sketchIndex":3,"kind":"circle","points":[[0.0,0.0]],"radius":"10 mm"}}
{"id":4,"method":"features.add","params":{"kind":"extrude","args":{"sketch":3,"distance":"20 mm"}}}
{"id":5,"method":"body.physicalProperties","params":{"bodyIndex":0}}
{"id":6,"method":"application.updateStatus","params":{}}
{"id":7,"method":"ui.search","params":{"query":"Extrude"}}
EOF

  if grep -q '"error":' "$wire_out"; then
    echo "smoke: --wire-stdio returned an error:" >&2
    cat "$wire_out" >&2
    exit 1
  fi
  grep -q '"id":5' "$wire_out"
  grep -q '6283\.' "$wire_out" || {
    echo "smoke: expected analytic cylinder volume (~6283.185 mm^3) in wire reply:" >&2
    cat "$wire_out" >&2
    exit 1
  }
  grep -q '"id":6' "$wire_out"
  grep -q '"id":7' "$wire_out"
}
