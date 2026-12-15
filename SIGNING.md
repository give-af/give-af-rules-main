# Signed ruleset distribution

`give-af` loads rulesets from local directories or from remote git/HTTP bundles.
Because rules decide which packets get dropped, users must be able to trust
what they install. Rulesets are therefore distributed as **signed bundles**:

## Model (v1 plan)

1. A ruleset repo contains `registry.json` and `rules/**/*.json`.
2. The publisher signs `registry.json` (and each ruleset file hash listed in
   it) with an **ed25519** private key. The signature is stored in
   `registry.json.sig` / `SIGNATURES`.
3. Users configure `give-af` with:
   - the bundle URL (git remote or HTTPS tarball),
   - the publisher's **public key** (pinned in the user's config).
4. On load, `give-af` verifies every signature before parsing any rule.
   Unsigned or wrongly-signed bundles are rejected.

## Why this matters

- Users can read the rules (human-readable JSON) *and* verify they come from
  the claimed author — the same trust model as signed package registries.
- Community authors self-publish; the curated repo stays PR-light.
- Native plugin binaries are never fetched implicitly — plugins only load
  from local paths the user explicitly configured.

## Status

Signing verification is on the roadmap for the core engine; the schema and
registry format in this repo are already designed for it
(`registry.json` carries a `version` field for forward compatibility).
