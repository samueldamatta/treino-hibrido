# Deploy

Todo push e PR roda os testes do backend e o build do front ([ci.yml](../.github/workflows/ci.yml)). Num push na `main`, se os dois passarem, o CI:

1. builda a imagem e publica em `ghcr.io/samueldamatta/treino-hibrido` com as tags `latest` e `<sha do commit>`;
2. copia [deploy/docker-compose.yml](../deploy/docker-compose.yml) para o diretório do stack na VPS por SSH;
3. roda `docker compose pull && docker compose up -d` nesse diretório.

Se os testes falharem, nada é publicado nem deployado.

## 1. Preparar a VPS (uma vez)

Pressupõe Docker com o plugin compose, Portainer CE e Nginx Proxy Manager (NPM) já rodando.

1. Crie um usuário só para deploy, no grupo `docker`:

   ```sh
   sudo adduser --disabled-password deploy
   sudo usermod -aG docker deploy
   ```

2. Gere uma chave dedicada (na sua máquina, sem senha):

   ```sh
   ssh-keygen -t ed25519 -f deploy_treino -N "" -C "github-actions treino-hibrido"
   ```

   O `deploy` não tem senha, então autorize a chave pela sua conta de admin na VPS, colando o conteúdo de `deploy_treino.pub`:

   ```sh
   sudo -u deploy sh -c 'umask 077; mkdir -p ~/.ssh; cat >> ~/.ssh/authorized_keys'
   ```

3. Crie o diretório do stack e o `.env` a partir de [deploy/.env.example](../deploy/.env.example):

   ```sh
   sudo -u deploy mkdir -p /home/deploy/treino-hibrido
   sudo -u deploy nano /home/deploy/treino-hibrido/.env
   ```

4. Descubra a rede do NPM e coloque em `NPM_NETWORK` no `.env`:

   ```sh
   docker network ls   # algo como npm_default ou nginx-proxy-manager_default
   ```

O stack é gerenciado pelo compose direto no disco, então o Portainer o mostra como *Limited* (dá para ver logs e containers, mas não editar por lá).

## 2. Secrets do GitHub

Em *Settings → Environments*, crie o environment `production` e cadastre:

| Secret | Valor |
| --- | --- |
| `VPS_HOST` | IP ou hostname da VPS |
| `VPS_PORT` | porta SSH (opcional, padrão 22) |
| `VPS_USER` | `deploy` |
| `VPS_SSH_KEY` | conteúdo de `deploy_treino` (a chave privada) |
| `VPS_KNOWN_HOSTS` | saída de `ssh-keyscan -p PORTA SEU_HOST` |
| `VPS_STACK_DIR` | `/home/deploy/treino-hibrido` |

Apague a chave privada local depois de cadastrar.

## 3. Imagem pública no GHCR

O primeiro push cria o pacote como privado. Depois do primeiro deploy (que vai falhar no `pull`), abra o pacote em *github.com/samueldamatta → Packages → treino-hibrido → Package settings* e mude a visibilidade para **Public**. Rode o workflow de novo (*Re-run jobs*). A imagem não leva conteúdo do Programa ([ADR 0001](adr/0001-programa-fora-do-repositorio.md)).

## 4. Subdomínio DuckDNS

1. Entre em [duckdns.org](https://www.duckdns.org), crie um subdomínio (ex.: `treino-hibrido.duckdns.org`) e aponte para o IP público da VPS.
2. Se o IP da VPS for fixo, não precisa de mais nada. Se mudar, agende a atualização na VPS:

   ```sh
   (crontab -l 2>/dev/null; echo "*/5 * * * * curl -s 'https://www.duckdns.org/update?domains=SUBDOMINIO&token=TOKEN&ip=' >/dev/null") | crontab -
   ```

## 5. Proxy host com HTTPS no NPM

Em *Hosts → Proxy Hosts → Add Proxy Host*:

- **Details**: domínio `treino-hibrido.duckdns.org`, scheme `http`, forward hostname `treino-hibrido`, porta `8080`. Marque *Block Common Exploits* e *Websockets Support*.
- **SSL**: *Request a new SSL Certificate* (Let's Encrypt), marque *Force SSL* e *HTTP/2 Support*.

O hostname `treino-hibrido` é o alias do app na rede do NPM; o Postgres fica só na rede interna do stack. Confira em `https://treino-hibrido.duckdns.org/api/health` (deve responder 200).

## Voltar uma versão

No `.env` da VPS, troque `IMAGE_TAG=latest` pelo SHA do commit desejado e rode `docker compose up -d` no diretório do stack. O próximo deploy só volta para a última versão se `IMAGE_TAG` voltar a `latest`.
