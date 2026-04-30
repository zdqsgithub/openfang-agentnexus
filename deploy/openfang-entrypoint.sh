#!/bin/sh
set -eu

if [ "${OPENFANG_SHARED_STATE_MODE:-}" = "fly-litefs" ]; then
  if [ -z "${FLY_CONSUL_URL:-}" ]; then
    echo "OPENFANG_SHARED_STATE_MODE=fly-litefs requires FLY_CONSUL_URL from fly consul attach" >&2
    exit 64
  fi

  exec litefs mount -config /etc/litefs.yml
fi

exec openfang "$@"
