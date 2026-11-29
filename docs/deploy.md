# Deploy na VPS com Portainer

Todo push e PR roda os testes do backend e o build do front ([ci.yml](../.github/workflows/ci.yml)). Num push na `main`, se os dois passarem, o CI publica a imagem em `ghcr.io/samueldamatta/treino-hibrido` (tags `latest` e `<sha do commit>`) e chama o webhook da stack no Portainer. A stack redeploya com o commit novo e, como o app tem `pull_policy: always`, baixa a imagem nova. Se os testes falharem, nada é publicado.

```text
internet ─► Nginx Proxy Manager (:443) ─► treino-hibrido:8080 ─► db:5432
```

A stack entra na rede Docker do Nginx Proxy Manager. O padrão é `proxy` (a da stack `proxy` do Educai); se a sua tiver outro nome, confira em **Networks** no Portainer e defina `REDE_PROXY`.

## 1. Domínio

O app fica em `treinohibridoapp.com.br`, registrado na Hostinger. No hPanel, em **Domínios → treinohibridoapp.com.br → DNS / Nameservers**:

| Tipo | Nome | Aponta para |
| --- | --- | --- |
| A | `@` | IP da VPS |
| CNAME | `www` | `treinohibridoapp.com.br` |

Apague qualquer outro registro A de `@`. Espere o DNS propagar (`ping treinohibridoapp.com.br` responde com o IP da VPS) antes do passo 5, senão o certificado falha.

## 2. Imagem pública no GHCR

O primeiro push na `main` cria o pacote como privado. Em *github.com/samueldamatta → Packages → treino-hibrido → Package settings*, mude a visibilidade para **Public**. A imagem não leva conteúdo do Programa ([ADR 0001](adr/0001-programa-fora-do-repositorio.md)).

## 3. Stack no Portainer

Portainer → **Stacks → Add stack** → nome `treino-hibrido` → **Repository**:

- Repository URL: `https://github.com/samueldamatta/treino-hibrido`
- Reference: `refs/heads/main`
- Compose path: `deploy/docker-compose.yml`
- **GitOps updates**: ligado, mecanismo **Webhook**. Copie a URL do webhook. *Re-pull image* e *Force redeployment* são da Business Edition e não fazem falta.

Em **Environment variables**:

| Variável | Exemplo |
| --- | --- |
| `SENHA_POSTGRES` | senha forte, sem `@`, `:` ou `/` (entra numa URL do Postgres) |
| `SENHA_HASH` | hash da senha de login, gerado como abaixo |
| `REDE_PROXY` | opcional, padrão `proxy`: rede do Nginx Proxy Manager |
| `IMAGE_TAG` | opcional, padrão `latest` |
| `RUST_LOG` | opcional, padrão `info` |

Para gerar o `SENHA_HASH`, rode na VPS (ou em qualquer máquina com Docker), digite a senha e copie a linha impressa:

```sh
docker run --rm -i ghcr.io/samueldamatta/treino-hibrido /app/treino-hibrido hash-senha
```

Para trocar a senha, gere outro hash, atualize a variável e clique em **Update the stack**. As sessões abertas continuam valendo até expirar (90 dias).

Não use *Load variables from .env file* com o `.env.example` da raiz: ele é do ambiente local e tem outros nomes.

**Deploy.**

Não use **Polling**: ele pode ver o commit novo antes de a imagem ficar pronta e subir a versão anterior.

## 4. Webhook no GitHub

Em *Settings → Environments*, crie o environment `production` com o secret `PORTAINER_WEBHOOK_URL` = URL copiada no passo 3.

## 5. Proxy host no Nginx Proxy Manager

Em **Hosts → Proxy Hosts → Add Proxy Host**:

| Domain | Scheme | Forward Hostname | Port |
| --- | --- | --- | --- |
| `treinohibridoapp.com.br`, `www.treinohibridoapp.com.br` | http | `treino-hibrido` | 8080 |

Marque *Block Common Exploits*. Na aba **SSL**, escolha *Request a new SSL Certificate* e marque *Force SSL* e *HTTP/2*.

Confira em `https://treinohibridoapp.com.br/api/health` (deve responder 200). O cookie de sessão é `Secure`, então o login só funciona por HTTPS (ou em `localhost`).

## Voltar uma versão

Na stack, troque `IMAGE_TAG` pelo SHA do commit desejado e clique em **Update the stack**. Enquanto ficar fixado, os deploys automáticos mantêm essa versão; volte para `latest` para seguir a `main`.
