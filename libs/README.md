# Rule libraries

Compiled rule libraries (stateful, cross-packet logic) live here as source,
under `libs/<name>/`. Each is a Zig shared library implementing the C ABI from
`give-af-core/include/gaf_plugin.h` (`gaf_plugin_init` entry point).

Build with `zig build` inside a library directory (CI does this for every
`libs/*/`). The resulting `*.so` is shipped in this bundle and covered by
the bundle's `MANIFEST`/`MANIFEST.sig` (ML-DSA-65) — give-af loads it only after
signature + hash verification.

## Example: `pktcount`

Tracks a packet counter per flow (TCP connection / UDP session) and drops the
flow after 10,000 packets — a minimal demonstration of per-flow stateful rules.
