# static-files-salvo

[Salvo](https://docs.rs/salvo/1.3/salvo/) handler integration for embedding and serving [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) resources.

## Features

- Embeds static assets at compile time using `static-files` and `build.rs`.
- Implements [`salvo::Handler`](https://docs.rs/salvo/1.3/salvo/trait.Handler.html) for direct router registration.
- ETag/conditional request handling, `GET`/`HEAD`, index resolution, and SPA fallback.
- Explicit `static-files` 0.2/0.3 compatibility features.

## Installation

```toml
[dependencies]
salvo = "1.3"
static-files = "0.3.3"
static-files-salvo = "1.3"

[build-dependencies]
static-files = "0.3.3"
```

For `static-files` 0.2 compatibility:

```toml
static-files-salvo = { version = "1.3", default-features = false, features = ["static-files-02"] }
```

## Quick start

Add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Mount the handler in `src/main.rs`:

```rust, ignore
use salvo::prelude::*;
use static_files_salvo::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() {
    let files = ResourceFiles::new("/", generate()).resolve_not_found_to_root();
    let router = Router::new()
        .goal(files.clone())
        .push(Router::with_path("{**rest}").goal(files));
    let acceptor = TcpListener::new("127.0.0.1:8080").bind().await;
    Server::new(acceptor).serve(router).await;
}
```

The root `goal` handles `/`, while the `{**rest}` child route sends nested asset and SPA paths to the same handler.

## Runnable example

The full demo lives in [`examples/demo`](https://github.com/kilork/static-files-salvo/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

It listens on `http://127.0.0.1:8080` (override with `BIND`):

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # SPA fallback
curl -i -X POST http://127.0.0.1:8080/       # 405 Method Not Allowed
```

## Configuration and behavior

- `ResourceFiles::new(path, generate())` mounts the resource map at `path`.
- `.do_not_resolve_defaults()` disables directory-to-`index.html` resolution.
- `.resolve_not_found_to("app.html")` or `.resolve_not_found_to_root()` enables SPA fallback.
- Responses carry `ETag` and `Content-Type`; `If-None-Match` returns `304`, failing `If-Match` returns `412`.
- Unsupported methods return `405` with `Allow: GET, HEAD`.

## Version compatibility

- Crate version tracks the [`salvo`](https://docs.rs/salvo/1.3/salvo/) line (`1.3.x` for [`salvo`](https://docs.rs/salvo/1.3/salvo/) `1.3.x`).
- Default feature: `static-files-03`; optional legacy feature: `static-files-02`.
- New incompatible `static-files` lines are additive features; changing defaults or removing a line is a breaking version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).
