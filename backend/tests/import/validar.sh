#!/usr/bin/env sh
# Confere o schema do import: ficticio.json passa e cada arquivo em invalidos/ é recusado.
# Uso: backend/tests/import/validar.sh [comando check-jsonschema]
set -u
dir=$(cd "$(dirname "$0")" && pwd)
schema="$dir/../../import/schema.json"
check=${1:-"uvx check-jsonschema@0.40.0"}
falhas=0

if ! $check --schemafile "$schema" "$dir/ficticio.json" >/dev/null; then
    echo "FALHOU: ficticio.json deveria ser válido"
    $check --schemafile "$schema" "$dir/ficticio.json"
    falhas=1
fi

for f in "$dir"/invalidos/*.json; do
    [ -e "$f" ] || continue
    if $check --schemafile "$schema" "$f" >/dev/null 2>&1; then
        echo "FALHOU: $(basename "$f") deveria ser recusado"
        falhas=1
    fi
done

[ "$falhas" -eq 0 ] && echo "ok: schema do import"
exit "$falhas"
