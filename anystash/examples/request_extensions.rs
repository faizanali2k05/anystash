//! Request extensions: the canonical use for a type map.
//!
//! A request travels through a stack of middleware. Each layer attaches typed
//! data to the request without any layer knowing about the others, and handlers
//! pull out only what they need. No stringly-typed keys, no shared enum that
//! every layer must be added to.
//!
//! Run with: `cargo run --example request_extensions`

use anystash::Stash;

/// A request carrying an open-ended bag of typed extensions.
struct Request {
    path: String,
    extensions: Stash,
}

impl Request {
    fn new(path: &str) -> Self {
        Self {
            path: path.to_owned(),
            extensions: Stash::new(),
        }
    }
}

// Each middleware owns its own type. Newtypes keep two `String`s distinct.
#[derive(Debug)]
struct RequestId(String);

#[derive(Debug)]
struct User {
    name: String,
    admin: bool,
}

#[derive(Debug, Default)]
struct Metrics {
    db_queries: u32,
}

/// Assigns every request a correlation id.
fn tracing_middleware(req: &mut Request) {
    req.extensions.insert(RequestId(format!("req-{}", 1234)));
}

/// Authenticates the caller, attaching a `User` only when a token is present.
fn auth_middleware(req: &mut Request, token: Option<&str>) {
    if let Some("secret-token") = token {
        req.extensions.insert(User {
            name: "faizan".to_owned(),
            admin: true,
        });
    }
}

/// The handler reads whatever it needs, tolerating absent extensions.
fn handler(req: &mut Request) -> String {
    // `get_or_default` seeds the counter on first use.
    req.extensions.get_or_default::<Metrics>().db_queries += 2;

    let id = req
        .extensions
        .get::<RequestId>()
        .map_or("<none>", |r| r.0.as_str());

    match req.extensions.get::<User>() {
        Some(user) if user.admin => format!("[{id}] {} — admin dashboard", req.path),
        Some(user) => format!("[{id}] {} — hello {}", req.path, user.name),
        None => format!("[{id}] {} — 401 unauthorized", req.path),
    }
}

fn main() {
    for token in [Some("secret-token"), None] {
        let mut req = Request::new("/dashboard");

        tracing_middleware(&mut req);
        auth_middleware(&mut req, token);
        let response = handler(&mut req);

        println!("{response}");
        println!(
            "  extensions: {} | metrics: {:?}\n",
            req.extensions.len(),
            req.extensions.get::<Metrics>().unwrap()
        );
    }

    // Taking a value out transfers ownership back to the caller.
    let mut req = Request::new("/logout");
    tracing_middleware(&mut req);
    let RequestId(id) = req.extensions.remove::<RequestId>().unwrap();
    println!(
        "consumed request id {id}; extensions left: {}",
        req.extensions.len()
    );
}
