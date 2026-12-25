mod db;

// ── Response policy ───────────────────────────────────────────────────────────
// Served by the app rather than the proxy, so it holds for `cargo leptos serve`,
// the browser suite, and production alike.

/// Cache-Control for a request: immutable for a content-addressed file, a week for
/// fonts and media, and revalidation for anything else — including anything that
/// renders HTML.
///
/// `cargo-leptos` renames `/pkg/` files to `stem.<hash>.<ext>` (`hash-files` in
/// Cargo.toml), so their names change whenever their bytes do and a year of
/// `immutable` is safe. The exception is the wasm-bindgen `snippets/inline*.js`
/// files, which are deliberately left unhashed because the WASM looks them up by
/// name; those revalidate instead of being pinned for a year.
async fn cache_policy(
  request : axum::extract::Request,
  next : axum::middleware::Next,
) -> axum::response::Response {
  let path = request.uri().path().to_owned();

  let mut response = next.run(request,).await;
  let policy = if is_content_addressed(&path,) {
    "public, max-age=31536000, immutable"
  } else if is_static_asset(&path,) {
    "public, max-age=604800"
  } else {
    "no-cache"
  };

  response.headers_mut().insert(
    axum::http::header::CACHE_CONTROL,
    axum::http::HeaderValue::from_static(policy,),
  );
  response
}

/// Whether a URL names a file by its content: `stem.<hash>.<ext>`, where the hash
/// is `cargo-leptos`' md5 rendered as unpadded base64url (22 characters).
fn is_content_addressed(path : &str,) -> bool {
  let Some(name,) = path.rsplit('/').next() else {
    return false;
  };
  let mut parts = name.rsplit('.',);
  let (Some(_extension,), Some(hash,)) = (parts.next(), parts.next()) else {
    return false;
  };
  let hash_chars_ok =
    hash.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
  hash.len() == 22 && hash_chars_ok
}

fn is_static_asset(path : &str,) -> bool {
  ["/fonts/", "/icons/", "/media/", "/images/", "/projects/", "/data/"]
    .iter()
    .any(|prefix| path.starts_with(prefix,),)
}
use {
  app::{
    App,
    shell,
  },
  axum::{
    Router,
    extract::FromRef,
    serve,
  },
  leptos::{
    logging::log,
    prelude::*,
  },
  leptos_axum::{
    LeptosRoutes,
    file_and_error_handler,
    generate_route_list,
  },
  sqlx::SqlitePool,
  std::{
    env::var,
    // future,
  },
  tokio::net::TcpListener,
};

// ── App state ─────────────────────────────────────────────────────────────────
// FromRef lets Axum extract individual fields from AppState by type.
// Leptos uses this to pull LeptosOptions from AppState automatically.

#[derive(Clone,)]
struct AppState {
  leptos_options : LeptosOptions,
  pool :           SqlitePool,
}

impl FromRef<AppState,> for LeptosOptions {
  fn from_ref(state : &AppState,) -> Self { state.leptos_options.clone() }
}

impl FromRef<AppState,> for SqlitePool {
  fn from_ref(state : &AppState,) -> Self { state.pool.clone() }
}

// ── Entry point ───────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> anyhow::Result<(),> {
  // Load .env first so DATABASE_URL is available for everything below.
  dotenvy::dotenv().ok();

  simple_logger::init_with_env().unwrap_or_else(|_| {
    simple_logger::init_with_level(log::Level::Info,).unwrap();
  },);

  let database_url =
    var("DATABASE_URL",).unwrap_or_else(|_| "sqlite://database/data/portfolio.db".to_string(),);

  log!("Connecting to database: {}", database_url);
  let pool = db::init(&database_url,).await?;
  log!("Database ready — migrations applied");

  let conf = get_configuration(None,).unwrap();
  let mut leptos_options = conf.leptos_options;
  // `hash_files` is not compiled in: `LeptosOptions` reads it from
  // `LEPTOS_HASH_FILES` at runtime, defaulting to false. cargo-leptos exports that
  // when it starts the server, but production runs this binary straight from
  // systemd, so the variable is absent and the shell emitted unhashed `/pkg/`
  // URLs for files that `hash-files` had renamed - a 404 on every asset.
  //
  // Decide from the evidence instead: if `hash.txt` sits beside this executable,
  // the assets were renamed and the URLs must carry the hash. That also keeps a
  // build without hashing self-consistent.
  let hash_file_beside_binary = std::env::current_exe()
    .ok()
    .and_then(|exe| exe.parent().map(|directory| directory.join(&*leptos_options.hash_file),),)
    .is_some_and(|path| path.exists(),);
  leptos_options.hash_files = hash_file_beside_binary;
  // `PORT` wins over the `site-addr` in Cargo.toml so a test run can take a port
  // of its own instead of contending for 3005 with a dev server.
  let addr = var("PORT",)
    .ok()
    .and_then(|port| port.trim().parse::<u16>().ok(),)
    .map_or(leptos_options.site_addr, |port| {
      std::net::SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, port))
    },);
  let routes = generate_route_list(App,);

  let app_state = AppState {
    leptos_options : leptos_options.clone(),
    pool :           pool.clone(),
  };

  let app = Router::new()
    // leptos_routes_with_context injects values into the Leptos reactive scope
    // for every server function call. This is how server functions reach the
    // pool via expect_context::<SqlitePool>().
    .leptos_routes_with_context(
      &app_state,
      routes,
      // additional_context — called once per request before the server fn runs
      {
        let pool = pool.clone();
        move || provide_context(pool.clone(),)
      },
      // app shell fn
      {
        let leptos_options = leptos_options.clone();
        move || shell(leptos_options.clone(),)
      },
    )
    // ── TODO: Admin auth middleware ────────────────────────────────────────
    // Add before the fallback when ready:
    //
    //   .nest("/admin", admin_router())
    //
    // where admin_router() wraps handlers with a RequireAuth middleware layer:
    //
    //   Router::new()
    //     .route("/", get(admin_handler))
    //     .layer(middleware::from_fn(require_auth))
    //
    // require_auth checks a signed session cookie set on POST /admin/login.
    // See core/src/pages/home/mod.rs for any admin component stubs.
    // ──────────────────────────────────────────────────────────────────────

  .fallback(file_and_error_handler::<AppState, _>(shell,),)
  // Documents always revalidate so a deploy is picked up on the next request;
  // assets carry a cache lifetime, long where the URL is versioned.
  .layer(axum::middleware::from_fn(cache_policy,),)
  .layer(tower_http::compression::CompressionLayer::new(),)
  .with_state::<()>(app_state,);

  // ? Bind first, then say so: logging before the bind made this line a lie in
  // ? the one case that matters - a port already in use.
  let listener = TcpListener::bind(&addr,).await?;
  log!("Listening on http://{}", addr);
  serve(listener, app,).await?;

  Ok((),)
}

#[cfg(test)]
mod tests {
  use super::is_content_addressed;

  #[test]
  fn recognises_cargo_leptos_hashed_names() {
    assert!(is_content_addressed("/pkg/craole-cc.3Jk8sP0q2wXl5Tn1bY7vZQ.css",),);
    assert!(is_content_addressed("/pkg/craole-cc.3Jk8sP0q2wXl5Tn1bY7vZQ.wasm",),);
  }

  #[test]
  fn leaves_unhashed_names_revalidating() {
    // The wasm-bindgen snippets are looked up by name and must not be pinned.
    assert!(!is_content_addressed("/pkg/snippets/craole-cc-abc123/inline0.js",),);
    assert!(!is_content_addressed("/pkg/craole-cc.css",),);
    assert!(!is_content_addressed("/",),);
  }
}
