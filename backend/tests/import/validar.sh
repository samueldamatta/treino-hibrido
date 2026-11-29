#!/usr/bin/env sh
# Confere o schema do import: ficticio.json passa e cada invalidos/*.json é recusado pelo schema.
# Argumento opcional: o comando check-jsonschema a usar (padrão: uvx).
set -u
dir=$(cd "$(dirname "$0")" && pwd)
schema="$dir/../../import/schema.json"
check=${1:-"uvx check-jsonschema@0.40.0"}
falhas=0

validar() { $check --schemafile "$schema" "$1" 2>&1; }

if ! saida=$(validar "$dir/ficticio.json"); then
    echo "FALHOU: ficticio.json deveria ser válido"
    echo "$saida"
    falhas=1
fi

for f in "$dir"/invalidos/*.json; do
    [ -e "$f" ] || continue
    # Só conta recusa do schema; JSON quebrado ou checker ausente também saem com 1.
    if validar "$f" | grep -q "Schema validation errors"; then
        continue
    fi
    echo "FALHOU: $(basename "$f") deveria ser recusado pelo schema"
    falhas=1
done

[ "$falhas" -eq 0 ] && echo "ok: schema do import"
exit "$falhas"
