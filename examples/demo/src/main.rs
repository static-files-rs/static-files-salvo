use salvo::prelude::*;
use static_files_salvo::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() {
    let bind = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let files = ResourceFiles::new("/", generate()).resolve_not_found_to_root();
    let router = Router::new()
        .goal(files.clone())
        .push(Router::with_path("{**rest}").goal(files));
    println!("Listening on http://{bind}");
    let acceptor = TcpListener::new(bind).bind().await;
    Server::new(acceptor).serve(router).await;
}
