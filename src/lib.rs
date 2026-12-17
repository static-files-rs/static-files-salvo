//! [`salvo`] handler for [`static-files`](https://docs.rs/static-files/0.3.4/static_files/) embedded resources.
//!
//! # Compatibility
//!
//! Incompatible `static-files` releases are supported through additive Cargo
//! features (`static-files-02`, `static-files-03`, ...). The crate version
//! tracks the supported [`salvo`] major/minor line.

mod compat;

use std::sync::Arc;

use salvo::{
    async_trait,
    http::{
        header::{self, HeaderValue},
        Method, StatusCode,
    },
    Depot, FlowCtrl, Handler, Request, Response,
};

pub use compat::{
    decide_response, if_match_matches, if_none_match_matches, normalize_path, resolve_resource,
    DefaultResourceFiles, PathError, ResourceFile, ResourceFilesCollection, ResponseDecision,
    INDEX_HTML, METHOD_NOT_ALLOWED_BODY, NOT_FOUND_BODY,
};

/// [`salvo`] handler serving embedded static resources.
pub struct ResourceFiles<C = DefaultResourceFiles> {
    path: String,
    files: Arc<C>,
    resolve_defaults: bool,
    not_found_resolves_to: Option<String>,
}

impl<C> Clone for ResourceFiles<C> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            files: Arc::clone(&self.files),
            resolve_defaults: self.resolve_defaults,
            not_found_resolves_to: self.not_found_resolves_to.clone(),
        }
    }
}

impl<C> ResourceFiles<C> {
    /// Creates a handler mounted at `path` (for example `/` or `/static`).
    #[must_use]
    pub fn new(path: &str, files: C) -> Self {
        Self {
            path: path.trim_end_matches('/').to_string(),
            files: Arc::new(files),
            resolve_defaults: true,
            not_found_resolves_to: None,
        }
    }

    /// Disables resolving `.../` to `.../index.html`.
    #[must_use]
    pub fn do_not_resolve_defaults(mut self) -> Self {
        self.resolve_defaults = false;
        self
    }

    /// Resolves missing resources to `path`.
    #[must_use]
    pub fn resolve_not_found_to<S: Into<String>>(mut self, path: S) -> Self {
        self.not_found_resolves_to = Some(path.into());
        self
    }

    /// Resolves missing resources to `index.html`.
    #[must_use]
    pub fn resolve_not_found_to_root(self) -> Self {
        self.resolve_not_found_to(INDEX_HTML)
    }
}

impl<C> ResourceFiles<C>
where
    C: ResourceFilesCollection,
{
    fn relative_path<'a>(&self, request_path: &'a str) -> Option<&'a str> {
        if self.path.is_empty() {
            return Some(request_path);
        }
        if request_path == self.path {
            return Some("/");
        }
        let rest = request_path.strip_prefix(&self.path)?;
        rest.starts_with('/').then_some(rest)
    }

    fn fill_response(&self, req: &Request, res: &mut Response) {
        let head = req.method() == Method::HEAD;
        if req.method() != Method::GET && !head {
            fill(
                res,
                StatusCode::METHOD_NOT_ALLOWED,
                if head { &[] } else { METHOD_NOT_ALLOWED_BODY },
                Some("text/plain"),
                None,
                Some(("allow", "GET, HEAD")),
            );
            return;
        }

        let Some(request_path) = self.relative_path(req.uri().path()) else {
            res.status_code(StatusCode::NOT_FOUND);
            res.body(if head { &[] } else { NOT_FOUND_BODY });
            let _ = res.add_header(header::CONTENT_TYPE, "text/plain", true);
            return;
        };
        let if_match = req
            .headers()
            .get(header::IF_MATCH)
            .and_then(|value| value.to_str().ok());
        let if_none_match = req
            .headers()
            .get(header::IF_NONE_MATCH)
            .and_then(|value| value.to_str().ok());

        match resolve_resource(
            self.files.as_ref(),
            request_path,
            self.resolve_defaults,
            self.not_found_resolves_to.as_deref(),
        ) {
            Ok(Some(resource)) => {
                let decision = decide_response(resource, if_match, if_none_match);
                let body = if head { &[] } else { decision.body };
                let status = StatusCode::from_u16(decision.status).unwrap_or(StatusCode::OK);
                fill(
                    res,
                    status,
                    body,
                    Some(decision.content_type),
                    Some(decision.etag.as_str()),
                    None,
                );
            }
            Ok(None) => {
                res.status_code(StatusCode::NOT_FOUND);
                res.body(if head { &[] } else { NOT_FOUND_BODY });
                let _ = res.add_header(header::CONTENT_TYPE, "text/plain", true);
            }
            Err(_) => fill(
                res,
                StatusCode::BAD_REQUEST,
                if head { &[] } else { b"Bad request" },
                Some("text/plain"),
                None,
                None,
            ),
        }
    }
}

fn fill(
    res: &mut Response,
    status: StatusCode,
    body: &'static [u8],
    content_type: Option<&str>,
    etag: Option<&str>,
    extra_header: Option<(&'static str, &'static str)>,
) {
    res.status_code(status);
    res.body(body);
    if let Some(content_type) = content_type {
        if let Ok(value) = HeaderValue::from_str(content_type) {
            res.headers_mut().insert(header::CONTENT_TYPE, value);
        }
    }
    if let Some(etag) = etag {
        if let Ok(value) = HeaderValue::from_str(etag) {
            res.headers_mut().insert(header::ETAG, value);
        }
    }
    if let Some((name, value)) = extra_header {
        if let Ok(value) = HeaderValue::from_str(value) {
            res.headers_mut()
                .insert(header::HeaderName::from_static(name), value);
        }
    }
}

#[async_trait]
impl<C> Handler for ResourceFiles<C>
where
    C: ResourceFilesCollection + Send + Sync + 'static,
{
    async fn handle(
        &self,
        req: &mut Request,
        _depot: &mut Depot,
        res: &mut Response,
        _ctrl: &mut FlowCtrl,
    ) {
        self.fill_response(req, res);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use salvo::test::{ResponseExt, TestClient};
    use std::collections::HashMap;

    #[cfg(all(feature = "static-files-02", not(feature = "static-files-03")))]
    use static_files_02::Resource;
    #[cfg(feature = "static-files-03")]
    use static_files_03::Resource;

    fn files() -> DefaultResourceFiles {
        let mut files: DefaultResourceFiles = HashMap::new();
        files.insert(
            "index.html",
            Resource {
                data: b"<h1>Hello</h1>",
                modified: 7,
                mime_type: "text/html",
            },
        );
        files
    }

    #[tokio::test]
    async fn serves_root_and_rejects_methods() {
        let handler = ResourceFiles::new("/", files());
        let mut response = TestClient::get("http://localhost/")
            .send(handler.clone())
            .await;
        assert_eq!(response.status_code, Some(StatusCode::OK));
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html"
        );
        assert_eq!(response.headers().get(header::ETAG).unwrap(), "\"e:7\"");
        assert_eq!(response.take_string().await.unwrap(), "<h1>Hello</h1>");

        let post = TestClient::post("http://localhost/")
            .send(handler.clone())
            .await;
        assert_eq!(post.status_code, Some(StatusCode::METHOD_NOT_ALLOWED));
    }
}
