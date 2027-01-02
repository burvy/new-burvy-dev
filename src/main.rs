mod projects;

use askama::Template;
use axum::{Router, response::Html, routing::get, serve::ListenerExt};
use axum_reverse_proxy::ReverseProxy;
use rand::seq::IndexedRandom;
use tower_http::compression::CompressionLayer;
use tower_http::services::{ServeDir, ServeFile};

const LISTEN_ADDR: &str = "127.0.0.1:3000";

#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsPage {
    projects: &'static [projects::Project],
}

async fn projects_page() -> Html<String> {
    let page = ProjectsPage {
        projects: projects::PROJECTS,
    };
    Html(
        page.render()
            .expect("Writing out a &'static str failed somehow"),
    )
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage {
    projects: Vec<&'static projects::Project>,
}

async fn home_page() -> Html<String> {
    let page = HomePage {
        projects: projects::PROJECTS.sample(&mut rand::rng(), 3).collect(),
    };
    Html(
        page.render()
            .expect("Writing out a &'static str failed somehow"),
    )
}

/// Multiplayer projects connect to `/projects/<name>/play` on the site. This passes their
/// messages on to the project's own server, which listens on `port` on this computer.
fn play(name: &str, port: u16) -> Router {
    ReverseProxy::new(
        format!("/projects/{name}/play"),
        format!("http://127.0.0.1:{port}"),
    )
    .into()
}

/// Projects with their own server answer `/projects/<name>/api/...` on the site. This passes
/// those requests on to `/api/...` on the project's server, which listens on `port` on this
/// computer.
fn api(name: &str, port: u16) -> Router {
    ReverseProxy::new(
        format!("/projects/{name}/api"),
        format!("http://127.0.0.1:{port}/api"),
    )
    .into()
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    if !std::path::Path::new("site").is_dir() {
        eprintln!("no site folder found, start the site from the repo folder");
        std::process::exit(1);
    }

    let app =
        Router::new()
            .fallback_service(ServeDir::new("site").fallback(
                ServeDir::new("builds").not_found_service(ServeFile::new("site/404.html")),
            ))
            .route("/", get(home_page))
            .route("/projects", get(projects_page))
            .layer(CompressionLayer::new())
            .merge(play("amity", 5001))
            .merge(play("floret", 5002))
            .merge(play("sandbags", 5101))
            .merge(api("primer", 5201));

    let listener = tokio::net::TcpListener::bind(LISTEN_ADDR)
        .await?
        .tap_io(|connection| {
            // Games send lots of tiny messages. Without this, Windows may hold them back to
            // send several at once.
            let _ = connection.set_nodelay(true);
        });
    println!("listening on {}", LISTEN_ADDR);

    axum::serve(listener, app).await
}
