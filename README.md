# static-files-salvo

Salvo handler for embedding `static-files` resources.

## Usage

```toml
[dependencies]
salvo = "1.3"
static-files = "0.3.1"
static-files-salvo = "1.3"

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use salvo::Router;
use static_files_salvo::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

let router = Router::new().goal(ResourceFiles::new("/", generate()));
```

## Version compatibility

- Crate version tracks the `salvo` line (`1.3.x` for `salvo` `1.3.x`).
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Adding a new `static-files` compatibility line is an additive feature; changing the default or removing a line is a breaking version change.
- Supports `do_not_resolve_defaults()`, `resolve_not_found_to(...)`, and `resolve_not_found_to_root()` with ETag/conditional request handling.
