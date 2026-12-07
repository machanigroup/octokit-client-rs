// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! How requests authenticate.

use std::fmt;

/// A secret token. Its `Debug` and `Display` never show the value.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

impl Token {
    /// Wraps a token value.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The token itself. Keep it out of logs.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(redacted)")
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("redacted")
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for Token {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

/// The credentials sent with every request.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Auth {
    /// No credentials: public data only, at the unauthenticated rate limit.
    #[default]
    None,
    /// A personal access token (classic or fine-grained) or an OAuth token,
    /// sent as `Authorization: Bearer <token>`.
    Token(Token),
    /// A GitHub App installation access token (`ghs_...`), sent as
    /// `Authorization: Bearer <token>`. It expires after an hour; with the
    /// `app-auth` feature, [`crate::app::AppCredentials`] mints a new one.
    Installation(Token),
    /// A GitHub App's own JWT, for the `/app` endpoints (listing
    /// installations, minting installation tokens).
    AppJwt(Token),
}

impl Auth {
    /// A personal access token or OAuth token.
    #[must_use]
    pub fn token(value: impl Into<String>) -> Self {
        Self::Token(Token::new(value))
    }

    /// A GitHub App installation access token.
    #[must_use]
    pub fn installation(value: impl Into<String>) -> Self {
        Self::Installation(Token::new(value))
    }

    /// The `Authorization` header value, if any.
    pub(crate) fn header_value(&self) -> Option<String> {
        match self {
            Self::None => None,
            Self::Token(t) | Self::Installation(t) | Self::AppJwt(t) => {
                Some(format!("Bearer {}", t.expose()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_the_token() {
        let auth = Auth::token("ghp_secretvalue");
        let shown = format!("{auth:?} {}", Token::new("ghp_secretvalue"));
        assert!(!shown.contains("secretvalue"), "{shown}");
    }

    #[test]
    fn every_kind_is_a_bearer_header() {
        assert_eq!(Auth::None.header_value(), None);
        assert_eq!(Auth::token("a").header_value().as_deref(), Some("Bearer a"));
        assert_eq!(
            Auth::installation("b").header_value().as_deref(),
            Some("Bearer b")
        );
        assert_eq!(
            Auth::AppJwt(Token::new("c")).header_value().as_deref(),
            Some("Bearer c")
        );
    }
}
