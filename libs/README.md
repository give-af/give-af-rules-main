# Rule libraries

Compiled rule libraries are native plugins loaded by give-af through a stable
C ABI (`give-af-core/include/gaf_plugin.h`), exported via `gaf_plugin_init`.

`pktcount/` is a minimal example written in **Rust** (`cdylib`): it drops a
flow after 10000 packets. Build it with:

```sh
cd libs/pktcount && cargo build --release   # produces libpktcount.so
```

Ship the resulting `libpktcount.so` inside a signed rules bundle (`libs/`),
or point `plugins` in the give-af config at a local path.
