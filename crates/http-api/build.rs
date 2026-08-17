use std::{fs, path::Path};

// The SPA is embedded from `web/dist` via `rust-embed`. When the frontend has
// not been built (`npm run build`), this script generates a stub `index.html`
// so `cargo build` and `cargo test` still work without Node.js installed.
fn main() {
    let dist_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dist");
    let index_file = dist_dir.join("index.html");

    if !index_file.exists() {
        fs::create_dir_all(&dist_dir)
            .expect("failed to create web/dist directory for embedded SPA");
        fs::write(&index_file, STUB_INDEX_HTML)
            .expect("failed to write stub web/dist/index.html for embedded SPA");
        println!(
            "cargo:warning=web/dist/index.html not found; generated a stub. Run `npm --prefix web run build` to embed the real SPA."
        );
    }

    println!("cargo:rerun-if-changed=../../web/dist");
}

const STUB_INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Rustatsu</title>
  </head>
  <body>
    <div id="app">
      <h1>Rustatsu Sync</h1>
      <p>
        The web interface has not been built yet. Build it with
        <code>npm --prefix web run build</code> and rebuild the server.
      </p>
    </div>
  </body>
</html>
"#;
