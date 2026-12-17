#!/usr/bin/env bash

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
fixture_root="$(mktemp -d "${TMPDIR:-/tmp}/open-web-codex-run-local-progress.XXXXXX")"
capture_file="$fixture_root/capture"
fake_command="$fixture_root/capture-env"

cleanup() {
  rm -rf "$fixture_root"
}
trap cleanup EXIT

cat >"$fake_command" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
{
  printf 'when=%s\n' "${CARGO_TERM_PROGRESS_WHEN-<unset>}"
  printf 'width=%s\n' "${CARGO_TERM_PROGRESS_WIDTH-<unset>}"
} >"${OPEN_WEB_CODEX_RUN_LOCAL_TEST_CAPTURE:?}"
EOF
chmod +x "$fake_command"

run_progress() {
  local stream="$1"
  OPEN_WEB_CODEX_RUN_LOCAL_TEST=progress \
    OPEN_WEB_CODEX_RUN_LOCAL_TEST_STREAM="$stream" \
    OPEN_WEB_CODEX_RUN_LOCAL_TEST_COMMAND="$fake_command" \
    OPEN_WEB_CODEX_RUN_LOCAL_TEST_CAPTURE="$capture_file" \
    "$repo_root/scripts/run-local.sh" >/dev/null
}

assert_capture() {
  local expected_when="$1" expected_width="$2"
  grep -Fx "when=$expected_when" "$capture_file" >/dev/null
  grep -Fx "width=$expected_width" "$capture_file" >/dev/null
}

(
  unset CARGO_TERM_PROGRESS_WHEN CARGO_TERM_PROGRESS_WIDTH
  run_progress 1
)
assert_capture always 120

(
  unset CARGO_TERM_PROGRESS_WHEN
  CARGO_TERM_PROGRESS_WIDTH=256 run_progress 1
)
assert_capture always 256

for invalid_width in 0 -1 invalid ''; do
  (
    unset CARGO_TERM_PROGRESS_WHEN
    CARGO_TERM_PROGRESS_WIDTH="$invalid_width" run_progress 1
  )
  assert_capture always 120
done

(
  CARGO_TERM_PROGRESS_WHEN=sentinel \
    CARGO_TERM_PROGRESS_WIDTH=sentinel \
    run_progress 0
)
assert_capture sentinel sentinel

# run_step invokes builds in an if-condition, where Bash disables errexit.
# Simulate a failed build with an old binary still available for stamping.
sed -n '/^build_.*_and_record() {/,/^}/p; /^build_both_codex_runtime_components() {/,/^}/p' \
  "$repo_root/scripts/run-local.sh" >"$fixture_root/builds.sh"
source "$fixture_root/builds.sh"
record_cargo_component_fingerprint() { echo stamp >>"$fixture_root/recorded"; }
for component in platform_server codex_cli codex_code_mode_host codex_runtime; do
  eval "build_${component}() { return 42; }"
  wrapper="build_${component}_and_record"
  if [[ "$component" == codex_runtime ]]; then
    wrapper=build_both_codex_runtime_components
  fi
  status=0
  (set +u; "$wrapper") || status=$?
  [[ "$status" == 42 && ! -e "$fixture_root/recorded" ]] || {
    echo "failed $component build was masked or stamped" >&2
    exit 1
  }
done

printf 'run-local progress tests passed\n'
