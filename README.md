# octokit-client

A typed Rust client for the GitHub REST API, generated with
[progenitor](https://github.com/oxidecomputer/progenitor) from GitHub's own
OpenAPI description ([github/rest-api-description](https://github.com/github/rest-api-description), MIT).

## What it covers

1266 of the 1288 operations in the pinned description (98.3%), one module per
API tag, each behind a cargo feature. [spec/dropped.md](spec/dropped.md) lists
every operation that is not generated, with the reason, and the operations
whose extra success responses are not typed.

Default features: `repos`, `pulls`, `issues`, `orgs`, `teams`, `users`,
`checks`, `rate-limit`, `meta`. `full` enables every module; `app-auth` adds
GitHub App JWTs and installation tokens.

## Install

Not on crates.io. Use a git dependency at a tag:

```toml
[dependencies]
octokit-client = { git = "https://github.com/machanigroup/octokit-client-rs", tag = "v0.1.0", features = ["actions"] }
```

## Auth

- `Auth::token(..)`: a personal access token or OAuth token (`Authorization: Bearer`).
- `Auth::installation(..)`: a GitHub App installation token. With `app-auth`,
  `app::AppCredentials` signs the app JWT and mints one.
- `.base_url(..)` points the client at GitHub Enterprise Server (`https://<host>/api/v3`).

## Example

```rust,no_run
use octokit_client::{Auth, Octokit};

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let gh = Octokit::builder().auth(Auth::token(std::env::var("GITHUB_TOKEN")?)).build()?;
let repo = gh.repos().repos_get().owner("rust-lang").repo("rust").send().await?;
println!("{}", repo.full_name);
# Ok(()) }
```

Pagination: `pagination::collect_pages` drives a builder through its Link
headers, and `Octokit::get_all` follows next URLs (cursor-paged endpoints too).
Rate limits: `throttle::RateLimit::from_headers`, `throttle::wait_time` and
`throttle::respect`.

## Regenerate

```sh
just regenerate
```

It downloads the description named in `spec/github.lock`, refuses it unless its
SHA-256 matches, cuts and fixes it with `spec/fix.jq`, splits it per tag and
runs progenitor over each part (`cargo xtask generate`), then rewrites
`spec/tags/`, `src/api.rs`, the feature list in `Cargo.toml` and
`spec/dropped.md`. To move to a newer description, change the commit and
digest in the lock deliberately.

## Checks

`just ci` runs fmt, clippy (`-D warnings`), tests and cargo-deny. Tests use a
local mock server and recorded JSON; none call the live API.

## Licence

Apache-2.0. Copyright 2026 Machani Group.
