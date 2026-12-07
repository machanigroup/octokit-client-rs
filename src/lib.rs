// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! A typed client for the GitHub REST API.
//!
//! The API is generated with [progenitor](https://github.com/oxidecomputer/progenitor)
//! from GitHub's own OpenAPI description, pinned in `spec/github.lock`. Each
//! API tag (repos, pulls, issues, actions, ...) is a module behind a cargo
//! feature of the same name, so you compile only what you use.
//!
//! The hand-written part is small: [`Octokit`] (base URL, auth and the
//! headers GitHub asks for), [`pagination`] (Link headers) and
//! [`rate_limit`] (rate-limit headers).
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use octokit_client::{Auth, Octokit};
//!
//! let gh = Octokit::builder()
//!     .auth(Auth::token(std::env::var("GITHUB_TOKEN")?))
//!     .build()?;
//! let repo = gh.repos().repos_get().owner("rust-lang").repo("rust").send().await?;
//! println!("{} has {} stars", repo.full_name, repo.stargazers_count);
//! # Ok(())
//! # }
//! ```

mod api;
#[cfg(feature = "app-auth")]
pub mod app;
mod auth;
mod client;
pub mod pagination;
pub mod rate_limit;

pub use auth::{Auth, Token};
pub use client::{BuildError, DEFAULT_API_VERSION, DEFAULT_BASE_URL, Octokit, OctokitBuilder};
pub use progenitor_client::{ByteStream, Error, ResponseValue};

#[doc(inline)]
#[allow(unused_imports)]
pub use api::*;
