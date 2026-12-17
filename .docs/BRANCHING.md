# Branching

- `main` is always releasable. Work lands on `main` in small commits by `nodemode-ai <mackin@nodemode.ai>`, with no attribution trailers.
- Work branches are short-lived and named by intent (`feat/<topic>`, `fix/<topic>`, `docs/<topic>`, `chore/<topic>`). Pull requests merge into `main` with a merge commit, through the owner's `fpush`, which signs the commits, opens the pull request and merges it when CI passes. Never squash and never rebase-merge.
- A release is a branch `compile_vX.Y.Z` at `main`'s head after the version bump commit. The owner's `formai-build` creates or moves it; nobody pushes one by hand. CI runs on it, and formcompiler (nodemode-dev/formcompiler) builds it with `./build_app` and the experimental Android extra (`setup/build_android`) and drafts the release `formskills-vX.Y.Z` from it (apps/formskills.json there). This repository's CI builds nothing itself.
- Tags read `v` and three dot-separated numbers (`v*.*.*`), never underscores or hyphens inside the version.
- The wiki is `.docs/wiki/`; `.github/workflows/wiki.yml` publishes it to the GitHub wiki on a push to `main` that touches it, and the GitHub wiki needs one page created by hand before the first publish.
- Versions are `vX.Y.Z` with dots: patch for fixes, minor for a feature, major for a breaking change. The version lives in `Cargo.toml` (workspace), `Cargo.lock` (the three crates), `src-tauri/tauri.conf.json`, `frontend/package.json` and its lock, the README's version badge and its Live status badge, the wiki's Home and `CHANGELOG.md`.
