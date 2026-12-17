# Signed ruleset distribution (post-quantum)

`give-af` loads rulesets from a local directory (trusted, unsigned) or fetches a
**signed bundle** over git. Because rules decide which packets get dropped,
users must be able to trust what they install.

## Model

1. A ruleset repo contains `registry.json` and `rules/**/*.json`.
2. The publisher runs `give-af sign <repo> --key publisher.sec.hex`, producing
   `MANIFEST` (sha256 of every file) and `MANIFEST.sig`.
3. Signatures use **ML-DSA-65 (FIPS 204)** — NIST's post-quantum digital
   signature standard (CRYSTALS-Dilithium), implemented by the RustCrypto `ml-dsa` crate.
4. Users pin the publisher's public key in their `give-af` config
   (`rules_source.pubkey`). On load, give-af clones the repo, verifies
   `MANIFEST.sig` against the pinned key, then verifies every file hash.
   Unsigned, wrongly-signed, or tampered bundles are rejected.

## Key management

```sh
give-af keygen --out publisher        # publisher.pub.hex (share) / publisher.sec.hex (secret)
give-af sign give-af-rules-main --key publisher.sec.hex
give-af verify give-af-rules-main --pubkey "$(cat publisher.pub.hex)"
```

## Why this matters

- Rules are human-readable JSON *and* cryptographically verified to come from
  the claimed author — the trust model of signed package registries, but
  post-quantum.
- Community authors self-publish; the curated repo stays PR-light.
- Native plugin binaries are never fetched implicitly — plugins only load from
  local paths the user explicitly configured.
