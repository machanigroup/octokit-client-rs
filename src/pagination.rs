// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Pagination through GitHub's `Link` header.
//!
//! GitHub pages list endpoints and says where the other pages are in a
//! `Link` header (`<url>; rel="next", <url>; rel="last"`). Some endpoints
//! page by number (`page`), others by cursor (`after`, `before`); the
//! `Link` header covers both.
//!
//! [`collect_pages`] drives a generated builder page by page:
//!
//! ```no_run
//! # async fn run(gh: octokit_client::Octokit) -> Result<(), octokit_client::Error> {
//! use octokit_client::pagination::collect_pages;
//!
//! let api = gh.repos();
//! let repos = collect_pages(|page| {
//!     api.repos_list_for_org().org("rust-lang").per_page(100).page(page).send()
//! })
//! .await?;
//! # Ok(())
//! # }
//! ```
//!
//! [`crate::Octokit::get_all`] follows the `next` URLs themselves, which also
//! works for cursor-paged endpoints.

use std::future::Future;

use reqwest::header::{HeaderMap, LINK};
use serde::de::DeserializeOwned;

use crate::{Error, Octokit, ResponseValue};

/// The page URLs a `Link` header names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links {
    /// `rel="next"`: absent on the last page.
    pub next: Option<String>,
    /// `rel="prev"`.
    pub prev: Option<String>,
    /// `rel="first"`.
    pub first: Option<String>,
    /// `rel="last"`.
    pub last: Option<String>,
}

impl Links {
    /// Reads the `Link` header; empty if there is none.
    #[must_use]
    pub fn from_headers(headers: &HeaderMap) -> Self {
        headers
            .get_all(LINK)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .fold(Self::default(), |acc, v| acc.merge(Self::parse(v)))
    }

    /// Parses one `Link` header value.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        let mut links = Self::default();
        for part in value.split(',') {
            let mut pieces = part.split(';');
            let Some(target) = pieces.next() else {
                continue;
            };
            let target = target.trim();
            let Some(url) = target.strip_prefix('<').and_then(|t| t.strip_suffix('>')) else {
                continue;
            };
            for param in pieces {
                let Some((key, val)) = param.trim().split_once('=') else {
                    continue;
                };
                if !key.trim().eq_ignore_ascii_case("rel") {
                    continue;
                }
                for rel in val.trim().trim_matches('"').split_whitespace() {
                    let slot = match rel {
                        "next" => &mut links.next,
                        "prev" => &mut links.prev,
                        "first" => &mut links.first,
                        "last" => &mut links.last,
                        _ => continue,
                    };
                    *slot = Some(url.to_string());
                }
            }
        }
        links
    }

    fn merge(self, other: Self) -> Self {
        Self {
            next: self.next.or(other.next),
            prev: self.prev.or(other.prev),
            first: self.first.or(other.first),
            last: self.last.or(other.last),
        }
    }

    /// The `page` query parameter of the `next` link, for number-paged endpoints.
    #[must_use]
    pub fn next_page(&self) -> Option<u32> {
        self.next
            .as_deref()
            .and_then(|u| query_param(u, "page"))
            .and_then(|p| p.parse().ok())
    }

    /// The `page` query parameter of the `last` link: how many pages there are.
    #[must_use]
    pub fn last_page(&self) -> Option<u32> {
        self.last
            .as_deref()
            .and_then(|u| query_param(u, "page"))
            .and_then(|p| p.parse().ok())
    }
}

fn query_param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let query = url.split_once('?')?.1.split('#').next()?;
    query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == name).then_some(v)
    })
}

/// Calls `fetch` with page 1, 2, ... while the response's `Link` header names a
/// next page, and returns every item. `fetch` is usually a generated builder
/// with `.page(page).send()`.
pub async fn collect_pages<T, E, F, Fut>(mut fetch: F) -> Result<Vec<T>, Error<E>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<ResponseValue<Vec<T>>, Error<E>>>,
{
    let mut all = Vec::new();
    let mut page = 1;
    loop {
        let response = fetch(page).await?;
        let next = Links::from_headers(response.headers()).next_page();
        all.extend(response.into_inner());
        match next {
            Some(n) if n > page => page = n,
            _ => return Ok(all),
        }
    }
}

impl Octokit {
    /// GETs `path_or_url` (a path under the base URL, or a full URL from a
    /// `Link` header) and every `next` page after it, and returns the items
    /// of every page. For endpoints whose pages are arrays.
    ///
    /// Next links are followed only on this client's own host, so a token is
    /// never sent elsewhere.
    pub async fn get_all<T: DeserializeOwned>(&self, path_or_url: &str) -> Result<Vec<T>, Error> {
        let mut all = Vec::new();
        let mut url = if path_or_url.starts_with("http://") || path_or_url.starts_with("https://") {
            path_or_url.to_string()
        } else {
            format!(
                "{}/{}",
                self.base_url(),
                path_or_url.trim_start_matches('/')
            )
        };
        loop {
            if !same_origin(&url, self.base_url()) {
                return Err(Error::InvalidRequest(format!(
                    "refusing to follow a page link to another host: {url}"
                )));
            }
            let response = self
                .http()
                .get(&url)
                .send()
                .await
                .map_err(Error::CommunicationError)?;
            let status = response.status();
            if !status.is_success() {
                return Err(Error::UnexpectedResponse(response));
            }
            let links = Links::from_headers(response.headers());
            let page: Vec<T> = response.json().await.map_err(Error::CommunicationError)?;
            all.extend(page);
            match links.next {
                Some(next) if next != url => url = next,
                _ => return Ok(all),
            }
        }
    }
}

fn origin(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let end = scheme.len() + 3 + host_end;
    url.get(..end)
}

fn same_origin(a: &str, b: &str) -> bool {
    matches!((origin(a), origin(b)), (Some(x), Some(y)) if x.eq_ignore_ascii_case(y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GITHUB: &str = r#"<https://api.github.com/repositories/1300192/issues?page=2>; rel="prev", <https://api.github.com/repositories/1300192/issues?page=4>; rel="next", <https://api.github.com/repositories/1300192/issues?page=515>; rel="last", <https://api.github.com/repositories/1300192/issues?page=1>; rel="first""#;

    #[test]
    fn parses_githubs_link_header() {
        let l = Links::parse(GITHUB);
        assert_eq!(
            l.next.as_deref(),
            Some("https://api.github.com/repositories/1300192/issues?page=4")
        );
        assert_eq!(l.next_page(), Some(4));
        assert_eq!(l.last_page(), Some(515));
        assert_eq!(
            l.first.as_deref(),
            Some("https://api.github.com/repositories/1300192/issues?page=1")
        );
        assert_eq!(
            l.prev.as_deref(),
            Some("https://api.github.com/repositories/1300192/issues?page=2")
        );
    }

    #[test]
    fn cursor_links_have_no_page_number() {
        let l = Links::parse(
            r#"<https://api.github.com/orgs/o/audit-log?after=MTY%3D&before=>; rel="next""#,
        );
        assert!(l.next.is_some());
        assert_eq!(l.next_page(), None);
    }

    #[test]
    fn tolerates_garbage() {
        assert_eq!(Links::parse(""), Links::default());
        assert_eq!(Links::parse("nonsense; rel=next"), Links::default());
        assert_eq!(Links::parse("<u>; foo=bar").next, None);
    }

    #[test]
    fn origins() {
        assert!(same_origin(
            "https://api.github.com/x?page=2",
            "https://api.github.com"
        ));
        assert!(same_origin("http://127.0.0.1:9/a", "http://127.0.0.1:9"));
        assert!(!same_origin(
            "https://evil.test/x",
            "https://api.github.com"
        ));
        assert!(!same_origin(
            "https://api.github.com.evil.test/x",
            "https://api.github.com"
        ));
    }
}
