#!/bin/sh
set -eu

: "${OPENFANG_HOME:=/data}"
: "${OPENFANG_APP_LISTEN:=127.0.0.1:4201}"
: "${OPENFANG_GENERATE_CONFIG:=1}"

mkdir -p "${OPENFANG_HOME}/data" "${OPENFANG_HOME}/workspaces"

if [ "${OPENFANG_SHARED_STATE_MODE:-}" = "fly-litefs" ]; then
  mkdir -p /litefs
  export OPENFANG_LISTEN="${OPENFANG_APP_LISTEN}"

  if [ "${OPENFANG_GENERATE_CONFIG}" = "1" ]; then
    cat > "${OPENFANG_HOME}/config.toml" <<EOF
api_listen = "${OPENFANG_LISTEN}"
data_dir = "${OPENFANG_HOME}/data"
workspaces_dir = "${OPENFANG_HOME}/workspaces"
log_level = "info"

[default_model]
provider = "openrouter"
model = "moonshotai/kimi-k2.6"
api_key_env = "OPENROUTER_API_KEY"

[memory]
decay_rate = 0.05
sqlite_path = "/litefs/openfang.db"
EOF
  fi
fi

exec openfang start
