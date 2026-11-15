#!/usr/bin/env bash
# empaquetar.sh — compila la app y deja el RPM en ../../Build/<app>/, donde lo
# recoge instalar-todo.sh con el resto de apps.
set -euo pipefail
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP=bookos-calc
SALIDA="$RAIZ/../../Build/$APP"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cargo build --release --locked -p "$APP" --manifest-path "$RAIZ/Cargo.toml"
rpmbuild -bb "$RAIZ/$APP.spec" \
  --define "_topdir $TMP" --define "raiz $RAIZ" --quiet
mkdir -p "$SALIDA"
# Uno solo: instalar-todo.sh pasa todos a un mismo `rpm -U` y dos versiones
# del mismo paquete en una transacción chocan.
rm -f "$SALIDA"/*.rpm
cp "$TMP"/RPMS/*/*.rpm "$SALIDA/"
ls "$SALIDA"/*.rpm
