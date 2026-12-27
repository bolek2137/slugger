# Deployment Procedure

## Environments

- Local development
- Staging
- Production at `https://blaze.pl/slugger` (already live)

The public `https://blaze.pl/slugger` route is already deployed and is served
by the host's nginx configuration from the repository root
(`/home/aiagent/slugger/`). nginx maps `__SLUGGER_DIR__/` to the URL path
`/slugger/` (see `blaze-server/nginx.conf.template`).

The SLUGGER game client is a Vite/TypeScript build. To (re)deploy it:

1. Build the client: `npm --prefix client run build`
   (outputs to `client/dist/` with `index.html` + `assets/`)
2. Copy the built files into the slugger project root so nginx serves them:
   `cp client/dist/index.html index.html && cp -r client/dist/assets assets/`
   This replaces the static landing page at `https://blaze.pl/slugger/` with
   the game client. The previous landing page is preserved in git history.
3. Add/keep a `location /assets/` block in
   `blaze-server/nginx.conf.template` aliasing to `__SLUGGER_DIR__/assets/`
   so the game's Vite bundle loads from `https://blaze.pl/assets/`.
4. Render and reload nginx:
   `cd blaze-server && set -a; . ./.env; set +a && python3 render_nginx_config.py && ./.nginx/sbin/nginx -s reload`
   (nginx binary needs `CAP_NET_BIND_SERVICE` for port 443 — reapply after any
   rebuild, see AGENTS.md "Privileged ports".)

The landing page must be preserved by every task unless the product owner
explicitly directs the game client to take the `/slugger` route, as done here.

## Port usage

The following ports are occupied on the host and must not be reused by the
SLUGGER game server:

| Port | Protocol | Interface | Owner |
|------|----------|-----------|-------|
| 10002 | TCP | 127.0.0.1 | `voice_server` (control port) |

Port 10001 is used by coturn for TURN fallback (TCP+UDP on `127.0.0.1` and
`192.168.1.215`).

The SLUGGER game server listens on `0.0.0.0:10003` (TCP) by default
(configured in `server/server.cfg`). For remote clients to connect,
port **10003/TCP** must be open on the host firewall. Per the host's port
policy (see `HANDOVER.md`), only ports `443`, `10000`, and `10001` are
currently allowed on the internet — port `10003` must be added before
remote clients can reach the game server.

The client's `DEFAULT_SERVER_URL` is `ws://blaze.pl:10003`, so browsers
loading `https://blaze.pl/slugger/` connect to `blaze.pl:10003` for the
authoritative WebSocket game server. Local development can override with
`?server=ws://127.0.0.1:10003` in the page URL.

## Release path update

Every client/server release (`scripts/release.sh --ship`) automatically:
1. Builds the client (`npm --prefix client run build`, part of `check.sh`).
2. Copies `client/dist/index.html` → `index.html` and `client/dist/assets/`
   → `assets/` into the slugger project root.
3. Renders and reloads the blaze-server nginx config so
   `https://blaze.pl/slugger/` serves the current build.

Do not skip this step — remote users load the game from
`https://blaze.pl/slugger/`, and stale assets would be served otherwise.

## Staging

Staging deployment is autonomous when the candidate is built from a committed, identifiable revision.

Procedure:
1. Verify clean checkout and exact commit.
2. Read root `VERSION`.
3. Build both client and server from the same commit.
4. Record artifact hashes and build metadata.
5. Deploy the complete pair to staging.
6. Run `docs/RELEASE.md` candidate test checklist.
7. Record results and logs.

## Production

Production deployment requires explicit project-owner authorization.

Before production:
- Release candidate passed staging verification.
- Client and server artifacts have the same product version and source commit.
- Rollback artifacts are available.
- Configuration/secrets are present without being committed.
- Health checks and logs are accessible.

Deploy client and server as one product release. Avoid a mixed-version window; use an atomic switch or compatible coordinated rollout.

## Rollback

Rollback restores the complete previous client/server release pair. Do not roll back only one component unless an explicitly documented emergency compatibility procedure exists.

## Security

Never put secrets in Git, task reports, build artifacts or logs. Use the deployment environment's secret mechanism.
