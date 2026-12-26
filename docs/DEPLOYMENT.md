# Deployment Procedure

## Environments

- Local development
- Staging
- Production at `https://blaze.pl/slugger` (already live)

The public `https://blaze.pl/slugger` route is already deployed and serves the repository root `index.html` as a static landing page through the host's nginx configuration. BOOTSTRAP-001 does not modify hosting or public routing; the landing page must be preserved by every task.

Runtime deployment of the future browser client and authoritative server pair is a separate infrastructure task to be documented when game artifacts exist. Never guess production details.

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
