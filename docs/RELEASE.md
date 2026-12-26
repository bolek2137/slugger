# Release Policy

## Unified version rule

SLUGGER is one product with a browser client and server. They MUST share exactly one product release version, even if only one component changed.

- Root `VERSION` is the sole source of truth.
- Both client and server build metadata derive from it.
- Independent client/server product versioning is prohibited.
- Protocol compatibility ID is separate and does not create independent component releases.

## Release lifecycle

1. Integrate changes into `main`.
2. Run full CI and regression checks.
3. Select a committed release candidate.
4. Build both client and server from the same commit and `VERSION`.
5. Record artifact hashes/provenance.
6. Deploy the complete pair to staging.
7. Test the actual production build on Chromium and Firefox.
8. Test two-player gameplay, railgun, nailgun, respawn, pickups and network impairment.
9. Verify client/server version and protocol compatibility checks.
10. Create release notes and a version tag after checks pass.
11. Obtain project-owner authorization for production deployment/public shipping.
12. Deploy both components as one release.
13. Run production smoke tests and monitor.
14. Keep rollback pair available.

## Release candidate checklist

- [ ] Clean source commit identified.
- [ ] Root VERSION is correct.
- [ ] Client version equals root VERSION.
- [ ] Server version equals root VERSION.
- [ ] Both artifacts derive from the same commit.
- [ ] Protocol compatibility check passes.
- [ ] Automated tests pass.
- [ ] Chromium smoke test passes.
- [ ] Firefox smoke test passes.
- [ ] Two-player test passes.
- [ ] Gameplay regression suite passes.
- [ ] Performance baseline is within agreed limits.
- [ ] Staging test passes.
- [ ] Release notes prepared.
- [ ] Rollback artifacts verified.
- [ ] Production authorization received.

## Rollback

Rollback restores the previous complete client/server release. Record the incident, cause and corrective action.
