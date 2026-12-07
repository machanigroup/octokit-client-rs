// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! GitHub's rate-limit headers, and how long to wait when they say stop.
//!
//! Every response carries `x-ratelimit-limit`, `-remaining`, `-used`,
//! `-reset` (Unix seconds) and `-resource`. A primary limit that runs out
//! answers 403 or 429 with `x-ratelimit-remaining: 0`; a secondary limit
//! answers 403 or 429 with `retry-after` (seconds). [`wait_time`] reads both,
//! and [`respect`] sleeps for it.
//!
//! ```no_run
//! # async fn run(gh: octokit_client::Octokit) -> Result<(), octokit_client::Error> {
//! use octokit_client::throttle::RateLimit;
//!
//! let resp = gh.rate_limit().rate_limit_get().send().await?;
//! if let Some(rl) = RateLimit::from_headers(resp.headers()) {
//!     println!("{} of {} left", rl.remaining, rl.limit);
//! }
//! # Ok(())
//! # }
//! ```

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use reqwest::header::HeaderMap;

/// The rate-limit state one response reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RateLimit {
    /// Requests allowed in the window.
    pub limit: u64,
    /// Requests left in the window.
    pub remaining: u64,
    /// Requests made in the window.
    pub used: u64,
    /// When the window resets, in Unix seconds.
    pub reset: u64,
    /// Which limit this is (`core`, `search`, `graphql`, ...), when given.
    pub resource: Option<String>,
}

fn header_u64(headers: &HeaderMap, name: &str) -> Option<u64> {
    headers.get(name)?.to_str().ok()?.trim().parse().ok()
}

impl RateLimit {
    /// Reads the `x-ratelimit-*` headers; `None` if limit, remaining or reset is missing.
    #[must_use]
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let limit = header_u64(headers, "x-ratelimit-limit")?;
        let remaining = header_u64(headers, "x-ratelimit-remaining")?;
        Some(Self {
            limit,
            remaining,
            used: header_u64(headers, "x-ratelimit-used")
                .unwrap_or(limit.saturating_sub(remaining)),
            reset: header_u64(headers, "x-ratelimit-reset")?,
            resource: headers
                .get("x-ratelimit-resource")
                .and_then(|v| v.to_str().ok())
                .map(String::from),
        })
    }

    /// Time until the window resets, from `now` (zero if it already has).
    #[must_use]
    pub fn resets_in(&self, now: SystemTime) -> Duration {
        let now = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Duration::from_secs(self.reset.saturating_sub(now))
    }

    /// No requests left in this window.
    #[must_use]
    pub fn is_exhausted(&self) -> bool {
        self.remaining == 0
    }
}

/// The `retry-after` header in seconds, if present.
#[must_use]
pub fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    header_u64(headers, "retry-after").map(Duration::from_secs)
}

/// How long to wait before the next request, from a response's status and
/// headers, or `None` if there is no reason to wait.
///
/// - `retry-after` on a 403 or 429 (secondary limit): that long.
/// - `x-ratelimit-remaining: 0`: until `x-ratelimit-reset`, plus a second.
/// - a 403 or 429 with neither: a minute, as GitHub's documentation advises.
#[must_use]
pub fn wait_time(status: StatusCode, headers: &HeaderMap, now: SystemTime) -> Option<Duration> {
    let limited = status == StatusCode::FORBIDDEN || status == StatusCode::TOO_MANY_REQUESTS;
    if limited && let Some(d) = retry_after(headers) {
        return Some(d);
    }
    if let Some(rl) = RateLimit::from_headers(headers)
        && rl.is_exhausted()
    {
        return Some(rl.resets_in(now) + Duration::from_secs(1));
    }
    if status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN && headers.contains_key("x-ratelimit-remaining"))
    {
        return Some(Duration::from_secs(60));
    }
    None
}

/// Sleeps for [`wait_time`], capped at `max`, and returns how long it slept.
/// Call it after a response (or with an `Error::UnexpectedResponse`'s
/// response) before retrying.
pub async fn respect(status: StatusCode, headers: &HeaderMap, max: Duration) -> Duration {
    let wait = wait_time(status, headers, SystemTime::now())
        .unwrap_or_default()
        .min(max);
    if !wait.is_zero() {
        tokio::time::sleep(wait).await;
    }
    wait
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, HeaderValue::from_static(v));
        }
        h
    }

    fn at(secs: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn reads_the_headers() {
        let h = headers(&[
            ("x-ratelimit-limit", "5000"),
            ("x-ratelimit-remaining", "4990"),
            ("x-ratelimit-used", "10"),
            ("x-ratelimit-reset", "1700000600"),
            ("x-ratelimit-resource", "core"),
        ]);
        let rl = RateLimit::from_headers(&h);
        assert_eq!(
            rl,
            Some(RateLimit {
                limit: 5000,
                remaining: 4990,
                used: 10,
                reset: 1_700_000_600,
                resource: Some("core".into())
            })
        );
        assert_eq!(
            rl.map(|r| r.resets_in(at(1_700_000_000))),
            Some(Duration::from_secs(600))
        );
        assert_eq!(wait_time(StatusCode::OK, &h, at(1_700_000_000)), None);
    }

    #[test]
    fn exhausted_waits_until_reset() {
        let h = headers(&[
            ("x-ratelimit-limit", "60"),
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "1000"),
        ]);
        assert_eq!(
            wait_time(StatusCode::FORBIDDEN, &h, at(940)),
            Some(Duration::from_secs(61))
        );
        assert_eq!(
            wait_time(StatusCode::FORBIDDEN, &h, at(5000)),
            Some(Duration::from_secs(1))
        );
    }

    #[test]
    fn secondary_limit_uses_retry_after() {
        let h = headers(&[("retry-after", "30")]);
        assert_eq!(
            wait_time(StatusCode::TOO_MANY_REQUESTS, &h, at(0)),
            Some(Duration::from_secs(30))
        );
        assert_eq!(wait_time(StatusCode::OK, &h, at(0)), None);
        assert_eq!(
            wait_time(StatusCode::TOO_MANY_REQUESTS, &HeaderMap::new(), at(0)),
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            wait_time(StatusCode::FORBIDDEN, &HeaderMap::new(), at(0)),
            None
        );
    }
}
