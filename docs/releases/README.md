# Making a release

One file per version, newest first:

- [v3.2.0](v3.2.0.md)
- [v3.1.0](v3.1.0.md)
- [v3.0.0](v3.0.0.md)

**Publishing the release on GitHub is what builds the container images.** Pushing a tag alone
builds nothing.

## 1. Choose the number

| Change | Example |
|---|---|
| Something the owner must act on before updating: settings, defaults, removed features | 3.1.0 → 4.0.0 |
| New features, with nothing to do | 3.1.0 → 3.2.0 |
| Only fixes | 3.1.0 → 3.1.1 |

## 2. Collect the changes

List the commits since the last release:

```sh
jj log -r 'v3.1.0..@-' --no-graph -T 'description ++ "\n"'
```

If jj doesn't know the tag yet, run `jj git fetch` first.

## 3. Write the notes

Create `docs/releases/vX.Y.Z.md` from this outline. Leave out sections with nothing in them.

```markdown
One or two sentences: what this version brings, and whether the Kotatsu-Redo app needs changes.

## Updating

What to do when coming from the previous version. Name new settings and database changes, or say that there are none. For a major version, call this "Read this before updating" and use a table of change and action.

## New

- **Feature:** what the reader can do with it.

## Fixed

- What went wrong before, and what happens now.

## For developers

- Changes to commands, the API or the structure.
```

- Keep each paragraph and list item on one line, however long. GitHub shows every line break on the
  release page.
- Start without a heading: GitHub shows the version above the notes.
- Write for the person who runs the server. Describe what they notice, not the code.
- If the database changed, say to back it up first. An older version won't start on it afterwards.
- Use full links with the new version in them, such as
  `https://github.com/abduzzy/rustatsu-sync-server/blob/vX.Y.Z/docs/operations.md`. Relative links
  don't work on the release page.

Then add the file to the list at the top of this page.

## 4. Change the version

1. Set `version` in `Cargo.toml` under `[workspace.package]`.
2. Update both lock files and `web/package.json`:

   ```sh
   cargo update --workspace
   npm --prefix web version X.Y.Z --no-git-tag-version
   ```

3. Check that it builds and passes:

   ```sh
   just web-build
   just web-test
   SQLX_OFFLINE=true cargo test --locked
   ```

   `cargo test` needs PostgreSQL. See [Development](../operations.md#development).

## 5. Commit and push

```sh
jj commit -m "chore: release version X.Y.Z"
jj bookmark move main --to @-
jj git push --bookmark main
```

For a major version, write `chore!:` and add a `BREAKING CHANGE:` paragraph to the message.

Wait until the **Test** workflow has passed on `main`:

```sh
gh run list --branch main --limit 3
```

## 6. Publish

```sh
just release
```

This takes the version from `Cargo.toml`, asks you to confirm, then checks that:

- the version and its notes are on `main` on GitHub,
- the tag doesn't exist yet,
- the **Test** workflow passed.

If so, it creates the tag on `main`, publishes the notes, and starts the image build. You don't need
`git tag`. To run only the checks, use `just release-check`.

The same without `just`:

```sh
gh release create vX.Y.Z --target main --title vX.Y.Z --notes-file docs/releases/vX.Y.Z.md
```

To look at the page first, add `--draft` to that command. Nothing is built until you publish the draft:

```sh
gh release edit vX.Y.Z --draft=false
```

## 7. Check

```sh
gh run list --workflow build.yaml --limit 1
docker buildx imagetools inspect abduzzy/rustatsu-sync:vX.Y.Z
jj git fetch    # brings the new tag to this computer
```

The build took about 11 minutes for 3.0.0. It pushes `vX.Y.Z`, `vX.Y.Z-static` and `latest` to
Docker Hub.

## If something goes wrong

- **The build failed for an outside reason,** such as Docker Hub being down: run it again with
  `gh run rerun RUN_ID --failed`.
- **The notes have a mistake:** correct the file, commit it, then run
  `gh release edit vX.Y.Z --notes-file docs/releases/vX.Y.Z.md`. This doesn't build again.
- **The code has a mistake:** release a new patch version. Don't move a published tag, because people
  may already run that image.
