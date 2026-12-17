# give-af rules

**THIS PROJECT IS UNDER DEVELOPMENT AND NOT FIT FOR PRODUCTION USE!**

Curated rulesets for [give-af](https://github.com/give-af/give-af-core) — a Game Application Firewall.

The engine lives in `give-af/give-af-core`; this repo holds the **official,
curated rulesets** plus the registry index. Community rulesets do **not** need a
PR here: anyone can publish their own ruleset repo and users can point
`give-af` at it directly (signed bundles, see [SIGNING.md](SIGNING.md)).

## Layout

```
rules/<game>/<ruleset>.json   rulesets (human-readable, auditable)
schema/rules.schema.json      JSON Schema for rulesets
registry.json                 index of official rulesets
SIGNING.md                    how signed ruleset distribution works
```

## Using a ruleset

```sh
git clone https://github.com/give-af/give-af-rules-main
```

Then point `give-af` at the rules directory in your `config.json`:

```json
{ "rules_dir": "give-af-rules-main/rules" }
```

`give-af` loads every `*.json` file in `rules_dir` recursively is *not*
supported in v1 — drop rulesets into a flat directory per game
(e.g. `rules/minecraft/`) and set `rules_dir` to that directory.

## Authoring your own ruleset

Rulesets are plain JSON validated against
[schema/rules.schema.json](schema/rules.schema.json). They are human-readable on
purpose: users should be able to read exactly what a ruleset does before
installing it. No code execution.

Minimal example (`rules/minecraft/baseline.json`):

```json
{
  "name": "minecraft-baseline",
  "protocol": "minecraft",
  "max_frame_bytes": 2097152,
  "states": [
    { "name": "handshake", "max_bytes": 1024, "allowed_ids": [0] },
    { "name": "status", "max_bytes": 4096, "allowed_ids": [0, 1] },
    { "name": "login", "max_bytes": 65536, "allowed_ids": [0, 1, 2, 3] },
    { "name": "play", "max_bytes": 2097152 }
  ],
  "rate_limit_packets_per_sec": 200
}
```

A UDP ruleset (Source engine) looks the same with datagram-oriented states:

```json
{
  "name": "source-baseline",
  "protocol": "source",
  "max_frame_bytes": 65536,
  "states": [
    { "name": "query", "max_bytes": 1400, "allowed_ids": [84, 85, 86, 87] },
    { "name": "play", "max_bytes": 1400 }
  ],
  "rate_limit_packets_per_sec": 100
}
```

Meaning of the fields:

| Field | Effect |
|---|---|
| `max_frame_bytes` | Drop any frame/datagram larger than this |
| `states[]` | Per protocol-state rules: `name`, `max_bytes`, `allowed_ids` (null = allow all). State names are protocol-specific (`handshake`/`status`/`login`/`play` for Minecraft; `query`/`play` for Source) |
| `rate_limit_packets_per_sec` | Drop/close on exceeding this packet rate |
| `max_split_fragments` | Max fragments per split packet (UDP reassembly); oversized splits dropped |
| `max_reassembled_bytes` | Max reassembled split-packet size in bytes |
| `field_rules[]` | Per-packet payload field validation (typed fields, `max_len`/`max_value`, `allow_trailing`) |
| `field_rules` | Per-packet **payload field validation**: typed fields parsed sequentially from the packet body (`varint`, `string`, `bytes`, `u8`/`u16`/`u32`/`i16`/`i32`/`i64`, `boolean`), with optional `max_len` / `max_value` caps and `allow_trailing` for strict length checks. Packets with truncated or over-limit fields are dropped. Packet IDs are protocol-version specific — note the version in `packet_name`. |

Example `field_rules` entry (see `rules/minecraft/baseline.json`):

```json
"field_rules": [
  {
    "state": "play",
    "packet_id": 5,
    "packet_name": "chat_message_serverbound (protocol 767 / 1.20.x)",
    "fields": [
      { "type": "string", "max_len": 256 },
      { "type": "boolean" }
    ]
  }
]
```

For complex, stateful matching that JSON can't express, `give-af` supports
native rule plugins (stable C ABI, see `give-af-core/include/gaf_plugin.h`).
Plugins are loaded only from explicitly configured local paths.


## Rule libraries (compiled, signed)

Stateful rules that JSON can't express (tracking values across packets, flow
state) are compiled libraries in `libs/` — see [libs/README.md](libs/README.md).
They are built by CI, shipped in this bundle, and covered by the bundle's
ML-DSA-65 signature; give-af loads them only after verification.

## Publishing a community ruleset

1. Create your own repo with `rules/` + `registry.json`.
2. Sign the registry with your ML-DSA-65 key (see [SIGNING.md](SIGNING.md)).
3. Users add your repo URL + public key to their `give-af` config. No PR to
   this repo needed.

## Trademarks

All game and product names referenced in this project are trademarks of
their respective owners. give-af is an independent project, not affiliated
with, endorsed by, or sponsored by any game developer or publisher. Games and
products are referenced to state which applications are supported by a
ruleset.
