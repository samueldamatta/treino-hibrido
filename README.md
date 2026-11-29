# Treino Híbrido

App web pessoal (mobile-first) para acompanhar um programa de musculação de 12 semanas: registrar carga por série, marcar exercícios e treinos concluídos e ver a evolução.

- Backend: Rust (Axum + SQLx)
- Frontend: React (Vite)
- Banco: Postgres
- Deploy: Docker na VPS via GitHub Actions (guia em [docs/deploy.md](docs/deploy.md))

Vocabulário do domínio em [GLOSSARY.md](GLOSSARY.md). Decisões em [docs/adr](docs/adr).

## Rodando

```sh
cp .env.example .env   # ajuste a senha do Postgres
docker compose build
docker compose run --rm --no-deps -T app /app/treino-hibrido hash-senha   # cole o resultado em SENHA_HASH no .env
docker compose up
```

O app abre em http://localhost:8080 (porta configurável por `APP_PORT`) e pede a senha. A sessão dura 90 dias; 5 senhas erradas seguidas bloqueiam o login por 15 minutos. `GET /api/health` (público) responde 200 quando o banco está conectado; as demais rotas `/api/*` respondem 401 sem sessão.

### Desenvolvimento

- Backend: `cd backend && DATABASE_URL=postgres://... SENHA_HASH=... cargo run` (as migrations rodam na subida).
- Testes do backend: `cargo test` com `DATABASE_URL` apontando para um Postgres; cada teste cria o próprio banco.
- Import do Programa: o formato está em [backend/import/schema.json](backend/import/schema.json) e um Programa fictício em `backend/tests/import/`. `backend/tests/import/validar.sh` confere o schema (precisa de `uvx`); um arquivo real se valida com `uvx check-jsonschema@0.40.0 --schemafile backend/import/schema.json seed/programa.json`. O Programa real fica em `seed/`, fora do git (ver [ADR 0001](docs/adr/0001-programa-fora-do-repositorio.md)).
- Frontend: `cd frontend && npm install && npm run dev` (proxy de `/api` para `localhost:8080`).
