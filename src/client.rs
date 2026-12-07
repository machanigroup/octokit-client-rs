// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The client every generated module shares.

use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue, USER_AGENT};

use crate::Auth;

/// GitHub.com's REST API. For GitHub Enterprise Server use
/// `https://<host>/api/v3`.
pub const DEFAULT_BASE_URL: &str = "https://api.github.com";

/// The REST API version sent as `X-GitHub-Api-Version` unless you choose another.
pub const DEFAULT_API_VERSION: &str = "2022-11-28";

const DEFAULT_USER_AGENT: &str = concat!("octokit-client-rs/", env!("CARGO_PKG_VERSION"));

/// A GitHub REST API client. Cheap to clone: clones share one connection pool.
///
/// Each enabled API module has an accessor (`gh.repos()`, `gh.pulls()`, ...)
/// returning that module's generated client.
#[derive(Clone, Debug)]
pub struct Octokit {
    base_url: String,
    http: reqwest::Client,
}

/// Why a client could not be built.
#[derive(Debug)]
#[non_exhaustive]
pub enum BuildError {
    /// A header value (token, user agent, API version) is not a valid HTTP header value.
    InvalidHeader(&'static str),
    /// The base URL is not an absolute http or https URL.
    InvalidBaseUrl(String),
    /// reqwest could not build its client (for example, the TLS backend).
    Http(reqwest::Error),
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHeader(name) => write!(f, "the {name} is not a valid HTTP header value"),
            Self::InvalidBaseUrl(url) => {
                write!(f, "base URL {url:?} is not an absolute http(s) URL")
            }
            Self::Http(e) => write!(f, "could not build the HTTP client: {e}"),
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(e) => Some(e),
            _ => None,
        }
    }
}

/// Builds an [`Octokit`].
#[derive(Debug)]
#[must_use]
pub struct OctokitBuilder {
    base_url: String,
    auth: Auth,
    user_agent: String,
    api_version: String,
    timeout: Option<Duration>,
}

impl Default for OctokitBuilder {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            auth: Auth::None,
            user_agent: DEFAULT_USER_AGENT.to_string(),
            api_version: DEFAULT_API_VERSION.to_string(),
            timeout: Some(Duration::from_secs(30)),
        }
    }
}

impl OctokitBuilder {
    /// The API root, `https://api.github.com` by default. A trailing slash is ignored.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// The credentials sent with every request.
    pub fn auth(mut self, auth: Auth) -> Self {
        self.auth = auth;
        self
    }

    /// GitHub asks every client to send a `User-Agent` naming it.
    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = ua.into();
        self
    }

    /// The `X-GitHub-Api-Version` header.
    pub fn api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = version.into();
        self
    }

    /// The whole-request timeout (30 seconds by default); `None` for none.
    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = timeout;
        self
    }

    /// Builds the client.
    pub fn build(self) -> Result<Octokit, BuildError> {
        let base_url = self.base_url.trim_end_matches('/').to_string();
        if !(base_url.starts_with("https://") || base_url.starts_with("http://")) {
            return Err(BuildError::InvalidBaseUrl(base_url));
        }
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/vnd.github+json"),
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.user_agent)
                .map_err(|_| BuildError::InvalidHeader("user agent"))?,
        );
        headers.insert(
            "x-github-api-version",
            HeaderValue::from_str(&self.api_version)
                .map_err(|_| BuildError::InvalidHeader("API version"))?,
        );
        if let Some(value) = self.auth.header_value() {
            let mut value =
                HeaderValue::from_str(&value).map_err(|_| BuildError::InvalidHeader("token"))?;
            value.set_sensitive(true);
            headers.insert(AUTHORIZATION, value);
        }
        let mut http = reqwest::Client::builder().default_headers(headers);
        if let Some(t) = self.timeout {
            http = http.timeout(t).connect_timeout(t);
        }
        Ok(Octokit {
            base_url,
            http: http.build().map_err(BuildError::Http)?,
        })
    }
}

impl Octokit {
    /// A builder, starting from GitHub.com and no credentials.
    pub fn builder() -> OctokitBuilder {
        OctokitBuilder::default()
    }

    /// A client for GitHub.com with this token.
    pub fn with_token(token: impl Into<String>) -> Result<Self, BuildError> {
        Self::builder().auth(Auth::token(token)).build()
    }

    /// Wraps a `reqwest::Client` you configured yourself. It must send the
    /// headers you need (`User-Agent`, `Authorization`); nothing is added.
    pub fn from_reqwest(base_url: impl Into<String>, http: reqwest::Client) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http,
        }
    }

    /// The API root requests go to, without a trailing slash.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The underlying HTTP client, carrying auth and the default headers.
    #[must_use]
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_the_base_url_and_refuses_a_relative_one() {
        let gh = Octokit::builder()
            .base_url("https://ghe.example.test/api/v3/")
            .build();
        assert_eq!(
            gh.map(|g| g.base_url().to_string()).ok().as_deref(),
            Some("https://ghe.example.test/api/v3")
        );
        assert!(matches!(
            Octokit::builder().base_url("api.github.com").build(),
            Err(BuildError::InvalidBaseUrl(_))
        ));
    }

    #[test]
    fn refuses_a_token_that_is_not_a_header_value() {
        let r = Octokit::builder().auth(Auth::token("bad\nvalue")).build();
        assert!(matches!(r, Err(BuildError::InvalidHeader("token"))));
    }
}
