# Deploying the API on an Ubuntu server

This runs `calculator-server` as a locked-down systemd service on `127.0.0.1:3300`, behind nginx for TLS and rate limiting.

```
internet ──443──▶ nginx (TLS, 10 req/s per IP) ──▶ 127.0.0.1:3300 calculator-server (systemd)
```

The API is available from **v0.23.0** onward. The server has no state, config files or outbound calls. Prices are compiled into the binary, so **a price update means deploying a new binary**.

Tested layout: Ubuntu 24.04 LTS. 22.04 works the same way.

## 0. Before you start

- SSH access with `sudo`.
- A DNS `A` (and/or `AAAA`) record such as `api.example.com` pointing at the server. You need it for the TLS certificate.
- Check the CPU architecture, because you need the matching binary:

  ```sh
  uname -m   # x86_64 -> x86_64-unknown-linux-gnu, aarch64 -> aarch64-unknown-linux-gnu
  ```

## 1. Get the binary

### Option A: from a GitHub release (recommended)

Releases from v0.23.0 onward include `calculator-server` in each archive. Earlier releases have only the CLI. Replace the version (v0.23.0 or later) and the target:

```sh
VERSION=v0.23.0
TARGET=x86_64-unknown-linux-gnu
cd /tmp
curl -LO https://github.com/darkmavis1980/token_calculator/releases/download/$VERSION/token_calculator-$VERSION-$TARGET.tar.gz
curl -LO https://github.com/darkmavis1980/token_calculator/releases/download/$VERSION/SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf token_calculator-$VERSION-$TARGET.tar.gz
sudo install -m 0755 calculator-server /usr/local/bin/calculator-server
```

The release binaries link against glibc from the GitHub `ubuntu-latest` runner. If the server's Ubuntu is older than the runner and the binary fails with a `GLIBC_x.yy not found` error, use option B.

### Option B: build on the server

```sh
sudo apt update && sudo apt install -y build-essential curl git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"

git clone https://github.com/darkmavis1980/token_calculator.git
cd token_calculator
cargo build --release --locked --features server --bin calculator-server
sudo install -m 0755 target/release/calculator-server /usr/local/bin/calculator-server
```

On a small instance (1 GB RAM) the first build can run out of memory. Add swap, or use option A.

## 2. Run it as a systemd service

From a checkout of this repo (or copy the file over):

```sh
sudo cp deploy/calculator-server.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now calculator-server
systemctl status calculator-server
curl -s http://127.0.0.1:3300/health    # {"status":"ok","version":"..."}
```

The unit uses `DynamicUser=yes` and a strict sandbox, because the service needs no files or privileges. To change the port, edit `Environment=BIND_ADDR=...` and keep it on `127.0.0.1`.

Logs: `journalctl -u calculator-server -f`.

## 3. nginx + TLS

```sh
sudo apt install -y nginx certbot python3-certbot-nginx
sudo cp deploy/nginx.conf.sample /etc/nginx/sites-available/token-calculator
sudo sed -i 's/api.example.com/YOUR.DOMAIN/' /etc/nginx/sites-available/token-calculator
sudo ln -s /etc/nginx/sites-available/token-calculator /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx

sudo certbot --nginx -d YOUR.DOMAIN   # gets a Let's Encrypt cert, adds the 443 block and the HTTP->HTTPS redirect
```

Certbot installs a timer that renews the certificate automatically (`systemctl list-timers | grep certbot`).

### Behind Cloudflare

If Cloudflare proxies the domain (orange cloud), nginx sees Cloudflare's address for every visitor, so they all share one rate limit. Install the snippet that restores the real address, unless another site on the server already did:

```sh
sudo cp deploy/cloudflare-real-ip.conf /etc/nginx/snippets/
```

Then add this line to the site's `listen 443` block in `/etc/nginx/sites-available/token-calculator` (it is commented out in the sample), and run `sudo nginx -t && sudo systemctl reload nginx`:

```nginx
include /etc/nginx/snippets/cloudflare-real-ip.conf;
```

## 4. Firewall

Only SSH and nginx should be reachable. Port 3300 stays private because the service binds to loopback.

```sh
sudo ufw allow OpenSSH
sudo ufw allow 'Nginx Full'
sudo ufw enable
```

If your cloud provider has its own firewall or security group, open 80 and 443 there too.

## 5. Check it from outside

Open `https://YOUR.DOMAIN/` in a browser for the web UI (from v0.24.0). From a terminal:

```sh
curl -s https://YOUR.DOMAIN/health
curl -s https://YOUR.DOMAIN/v1/providers/anthropic/models
curl -s -X POST https://YOUR.DOMAIN/v1/estimate \
  -H 'content-type: application/json' \
  -d '{"provider":"anthropic","model":"claude-opus-5-5","prompt_tokens":1000,"completion_tokens":500,"requests":1000}'
```

## Updating

Install the update script once, from a checkout of this repo (or copy the file over):

```sh
sudo install -m 0755 deploy/update.sh /usr/local/bin/update-calculator
```

Then each update is one command:

```sh
sudo update-calculator v0.25.1
```

It downloads that release, verifies the checksum, swaps the binary, restarts the service and checks that `/health` reports the new version. If it doesn't, the previous binary is restored. To roll back, run it with an older tag. Expect about a second of downtime.

If you built from source (option B), `git pull`, rebuild, install the binary as in step 1 and run `sudo systemctl restart calculator-server`.

## Automatic deploys from GitHub

`release.yml` deploys each new release by calling `.github/workflows/deploy.yml`, which connects over SSH and runs `update-calculator`. The job is skipped until `SSH_HOST` is set. To turn it on:

1. Install the update script on the server (see above).
2. Create a deploy user that can run only that script as root:

   ```sh
   sudo adduser --disabled-password --gecos "" deploy-calculator
   echo 'deploy-calculator ALL=(root) NOPASSWD: /usr/local/bin/update-calculator' | sudo tee /etc/sudoers.d/deploy-calculator
   sudo chmod 440 /etc/sudoers.d/deploy-calculator
   sudo visudo -c
   ```

3. On your computer, create a key for this purpose only (`ssh-keygen -t ed25519 -f calculator_deploy -N ""`) and add `calculator_deploy.pub` to `/home/deploy-calculator/.ssh/authorized_keys` on the server.
4. In the GitHub repo, under Settings → Secrets and variables → Actions, add:

   | Kind | Name | Value |
   |---|---|---|
   | Secret | `SSH_PRIVATE_KEY` | contents of `calculator_deploy` |
   | Secret | `SSH_USER` | `deploy-calculator` |
   | Secret | `SSH_KNOWN_HOSTS` | output of `ssh-keyscan -p <port> <host>`, with the fingerprint checked by hand |
   | Variable | `SSH_HOST` | the server's hostname or IP, exactly as used in `ssh-keyscan` |
   | Variable | `SSH_PORT` | optional, defaults to 22 |

To redeploy or roll back, run the Deploy workflow from the Actions tab with the tag. If `deploy/update.sh` changes, install it on the server again: the workflow doesn't update it.

## Not covered yet

- **CORS.** Add it (with `tower-http`'s `CorsLayer`) only if a browser front end on another origin will call the API.
- **Authentication.** The API is public and read-only. nginx rate limiting is the only abuse control.
