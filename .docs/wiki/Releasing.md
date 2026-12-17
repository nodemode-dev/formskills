# Releasing

FormSkills builds nothing for release in its own repository. formcompiler (nodemode-dev/formcompiler) builds, signs and drafts every release from its registry entry (apps/formskills.json in formcompiler); an owner publishes it.

## The release flow

1. **The work** lands on main through pull requests that the owner's `fpush` signs, opens and merges with a merge commit, never squashed.
2. **The changelog.** Add the release's section to `CHANGELOG.md` (`## vX.Y.Z · YYYY-MM-DD`, dated in US Eastern time) with Added, Fixed and Changed.
3. **The release commit**, `chore(release): X.Y.Z`, last in the series, changes every version site at once.
4. **The build.** The owner runs `formai-build`, which creates or moves `compile_vX.Y.Z` to main's head and starts formcompiler. Nobody pushes a compile branch by hand; formcompiler's watch also runs every hour. CI runs on the compile branch, and formcompiler builds the desktop app with `./build_app` once it has passed.
5. **The Android extra.** formcompiler's experimental `android` extra runs `setup/build_android "$FORMCOMPILER_VERSION"` on ubuntu-24.04 with Node 22, Python 3.13, Java 17 and Rust for `aarch64-linux-android`, and uploads the APK. When it fails, the desktop release still goes out ([[Android]]).
6. **Publish.** Check the draft release `formskills-vX.Y.Z` and publish it.

## Version sites

The v0.16.0 release commit (`git show --stat 18c87cf`) changed these, and every release changes the same set:

| File | What changes |
| --- | --- |
| `Cargo.toml` | the workspace version |
| `Cargo.lock` | the three crates |
| `src-tauri/tauri.conf.json` | `version` (formcompiler and the Android build read it) |
| `frontend/package.json`, `frontend/package-lock.json` | `version` |
| `README.md` | the version badge and the Live status badge |
| `CHANGELOG.md` | the release's section |
| `.docs/wiki/Home.md` | the Current version line |
| `core/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md` | their version lines |

## The catalogue

FormSkills reads every app's skills asset from the signed family catalogue that formcompiler publishes (`https://dl.formai.studio/catalog/apps.json`). The family's catalogue key pair belongs to formcompiler; this repository holds no key.

## Related

[[Development-Workflow]] · [[Android]] · `.docs/BRANCHING.md`
