# new-burvy-dev

My personal site! A small Rust server (Axum) sends plain HTML pages, and the projects page is filled in from a list.

| Where | What|
|---|---|
| `src/main.rs` | the server |
| `src/projects.rs` | list of projects |
| `templates/` | askama templates |
| `site/` | pages, styles and images|
| `builds/` | built stuff |
| `servers/` | built servers for multiplayer projects |
| `tools/` | [scripts](#scripts)|

Run commands from the repo root

## Running the website

```powershell
cargo run
```
Website runs at `localhost:3000`

Rerun if `src/` or `templates/` are changed

## Adding a project

Please use `kebab-case`.

1. **Draw a banner.** 
- A 2000x1000 (I use Paint) and save it as `awesome-project-banner.png`.

2. **Convert it to WebP:**

   ```powershell
   .\tools\webp.ps1 <path to png> site\images\projects
   ```

3. **Add a card**
- Go to `src/projects.rs` and add a card in `PROJECTS`. FIFO, first at top of page.

   ```rust
   Project {
       name: "Awesome Project",
       desc: "The awesomest project ever",
       link: "/projects/awesome-project/",
       back: "/images/projects/awesome-project-banner.webp",
       repo: Some("https://github.com/burvy/awesome-project"), // None if it's closed source
   },
   ```

   If a project links to a website then just put the address in `link`, then you're done here.
   If it's a game or something running on the website then follow the next few instructions

## Make projects run on the site

Every project hosted on this site should follow this guide:

1. Its crate name is the project's name.
2. It draws on `project-canvas`.
3. It starts from `main`.

### For `bevy`

Point `bevy` at the canvas:

```rust
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some("#project-canvas".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .run();
}
```

Add an `index.html` next to `Cargo.toml` so `trunk` knows what to build:

```html
<!DOCTYPE html>
<html>
  <head><link data-trunk rel="rust"></head>
  <body><canvas id="project-canvas"></canvas></body>
</html>
```

Build the project into this repo:

```powershell
trunk build --release --filehash false --dist Z:\Project\new-burvy-dev\builds\projects\awesome-project
```

### In this repo

1. Copy this page into `site/projects/awesome-project/index.html`.
2. Change the title and the two paths in the script.
3. Leave `load` as it is. It downloads the project again if it arrives damaged.

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Awesome Project</title>
    <link rel="stylesheet" href="/projects/canvas.css">
  </head>
  <body>
    <div class="project-wrapper">
      <canvas id="project-canvas"></canvas>
    </div>
    <script type="module">
      import init from "/projects/awesome-project/awesome-project.js";
      import { load } from "/projects/load.js";

      const file = "/projects/awesome-project/awesome-project_bg.wasm";
      await init({ module_or_path: await load(file) });
    </script>
  </body>
</html>
```
Some sites might stray but this is convention.

## Multiplayer projects

1. The server listens for WebSockets on `127.0.0.1` and a unique port

2. Add a line in `src/main.rs`, below the other ones to let the site know the port:

   ```rust
   .merge(play("awesome-project", 5101))
   ```

3. The project connects to `/projects/awesome-project/play` on the site its page came from:
   - `wss://burvy.dev/projects/awesome-project/play` - Deployed
   - `ws://localhost:3000/projects/awesome-project/play` - Dev build

4. Build the server and copy it into `servers/`. The name has to end in `-server.exe`:

   ```powershell
   cargo build --release -p awesome-project-server
   copy <path to awesome-project-server.exe> Z:\Project\new-burvy-dev\servers
   ```
The server must be running for connecting to the server to work, obviously.

## Deploy

**Here:**

```powershell
git add .
git commit -m "feat: added awesome-project"
git push
.\tools\send awesome-project
```

**Server:**

```powershell
.\tools\update
```

## Scripts

| Script | Where | What |
|---|---|---|
| `webp.ps1` | your PC | Converts PNGs to WebP|
| `send.bat` | your PC | Sends projects and their servers to the server PC|
| `update.bat` | server box | Unpacks received projects, starts their servers, pulls, builds, then runs the site|
