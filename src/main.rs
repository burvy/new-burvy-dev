mod projects;

use askama::Template;
use axum::{Router, response::Html, routing::get};
use tower_http::services::{ServeDir, ServeFile};

const LISTEN_ADDR: &str = "0.0.0.0:3000";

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
            .route("/projects", get(projects_page));

    let listener = tokio::net::TcpListener::bind(LISTEN_ADDR).await?;
    println!("listening on {}", LISTEN_ADDR);

    axum::serve(listener, app).await
}
