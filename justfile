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

[doc("Check that the version in Cargo.toml is ready to be released")]
release-check:
  #!/usr/bin/env bash
  set -euo pipefail
  stop() { echo "Not ready: $1" >&2; exit 1; }

  version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
  tag="v$version"
  notes="docs/releases/$tag.md"
  [[ -f $notes ]] || stop "$notes is missing."

  git fetch --quiet origin main
  commit=$(git rev-parse FETCH_HEAD)
  git show "$commit:Cargo.toml" | grep -qx "version = \"$version\"" \
    || stop "main on GitHub doesn't have version $version yet. Push it first."
  git show "$commit:$notes" 2>/dev/null | cmp --silent - "$notes" \
    || stop "$notes differs from the one on GitHub. Push it first."
  [[ -z $(git ls-remote --tags origin "refs/tags/$tag") ]] \
    || stop "the tag $tag already exists."

  result=$(gh run list --workflow ci.yaml --commit "$commit" --limit 1 \
    --json status,conclusion --jq '.[0] | if .status == "completed" then .conclusion else .status // "" end')
  [[ $result == success ]] \
    || stop "the Test workflow for main is: ${result:-not started}."

  echo "Ready: $tag at ${commit:0:8}"

[doc("Create the tag, publish the release and start the image build")]
[confirm("This creates a public release and builds the images. Continue? [y/N]")]
release: release-check
  #!/usr/bin/env bash
  set -euo pipefail
  tag="v$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
  gh release create "$tag" --target main --title "$tag" --notes-file "docs/releases/$tag.md"
