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

Para carregar o Programa (o arquivo fica fora do git, em `seed/`), com a stack no ar:

```sh
docker compose exec -T app /app/treino-hibrido import - < seed/programa.json
```

O `-` lê o arquivo da entrada padrão; dentro do container também dá para passar um caminho (`import /caminho/programa.json`). O import confere o arquivo contra o schema antes de gravar, e o Programa importado vira o único ativo. Exercícios cujo `id` já está no catálogo são reaproveitados, com nome e vídeo atualizados (um vídeo trocado no app é mantido) (mudar `com_carga` de um Exercício existente é recusado), e o histórico deles atravessa Programas. Os Programas anteriores continuam no banco, só deixam de ser o ativo.

O app abre em http://localhost:8080 (porta configurável por `APP_PORT`) e pede a senha. A sessão dura 90 dias; 5 senhas erradas seguidas bloqueiam o login por 15 minutos. `GET /api/health` (público) responde 200 quando o banco está conectado; as demais rotas `/api/*` respondem 401 sem sessão.

### Desenvolvimento

- Backend: `cd backend && DATABASE_URL=postgres://... SENHA_HASH=... cargo run` (as migrations rodam na subida).
- Testes do backend: `cargo test` com `DATABASE_URL` apontando para um Postgres; cada teste cria o próprio banco.
- Import do Programa: o formato está em [backend/import/schema.json](backend/import/schema.json) e um Programa fictício em `backend/tests/import/`. `backend/tests/import/validar.sh` confere o schema (precisa de `uvx`); um arquivo real se valida com `uvx check-jsonschema@0.40.0 --schemafile backend/import/schema.json seed/programa.json`. O Programa real fica em `seed/`, fora do git (ver [ADR 0001](docs/adr/0001-programa-fora-do-repositorio.md)).
- Frontend: `cd frontend && npm install && npm run dev` (proxy de `/api` para `localhost:8080`).
- Visual: cores, fontes e medidas saem do design system Treino Híbrido. Os tokens ficam em `frontend/src/styles/tokens.css` (tema escuro padrão, claro em `data-theme="light"`) e os componentes em `frontend/src/styles/componentes.css`; as telas só usam as variáveis, nunca valores soltos.
