[doc("Show this help message")]
help:
  @just --list

[doc("Generate SQLX metadata")]
prepare:
  @echo "Generate SQLX metadata"
  @cargo sqlx prepare --workspace
  @cargo sqlx prepare --workspace -- --tests

[doc("Running tests")]
test:
  @echo "Running tests"
  @cargo test

[doc("Running test and check code coverage")]
tarpaulin:
  @echo "Running test and check code coverage"
  @cargo tarpaulin

[doc("Install frontend dependencies")]
web-install:
  @echo "Installing frontend dependencies"
  @npm --prefix web install

[doc("Run the Vite dev server (proxies API to 127.0.0.1:8000)")]
web-dev:
  @echo "Running the Vite dev server"
  @npm --prefix web run dev

[doc("Try the web app with made-up manga, without a server or database")]
web-demo:
  @npm --prefix web run demo

[doc("Build the frontend into web/dist")]
web-build:
  @echo "Building the frontend"
  @npm --prefix web run build

[doc("Run the frontend tests")]
web-test:
  @echo "Running the frontend tests"
  @npm --prefix web test

[doc("Build the release binary with the web UI embedded")]
build:
  @echo "Building the frontend"
  @npm --prefix web run build
  @echo "Building the release binary"
  @cargo build --release
