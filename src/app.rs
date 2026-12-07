// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! GitHub App authentication (feature `app-auth`).
//!
//! An app signs a short JWT with its private key, and exchanges it for an
//! installation access token that acts on the repositories the app is
//! installed on. The token lasts an hour; mint a new one when it expires.
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use octokit_client::{Auth, Octokit, app::AppCredentials};
//!
//! let pem = std::fs::read("app.private-key.pem")?;
//! let app = AppCredentials::new(12345, &pem)?;
//! let token = app.installation_token(octokit_client::DEFAULT_BASE_URL, 67890).await?;
//! let gh = Octokit::builder().auth(Auth::Installation(token.token)).build()?;
//! # Ok(())
//! # }
//! ```

use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};

use crate::{Auth, Octokit, Token};

/// A GitHub App's id and private key.
#[derive(Clone)]
pub struct AppCredentials {
    app_id: u64,
    key: EncodingKey,
}

impl std::fmt::Debug for AppCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppCredentials")
            .field("app_id", &self.app_id)
            .field("key", &"redacted")
            .finish()
    }
}

/// What went wrong authenticating as an app.
#[derive(Debug)]
#[non_exhaustive]
pub enum AppAuthError {
    /// The private key is not an RSA PEM key.
    Key(jsonwebtoken::errors::Error),
    /// Signing the JWT failed.
    Sign(jsonwebtoken::errors::Error),
    /// The client could not be built.
    Build(crate::BuildError),
    /// The request failed or GitHub refused it.
    Request(String),
}

impl std::fmt::Display for AppAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Key(e) => write!(f, "the app's private key is not usable: {e}"),
            Self::Sign(e) => write!(f, "could not sign the app JWT: {e}"),
            Self::Build(e) => write!(f, "{e}"),
            Self::Request(e) => write!(f, "could not get an installation token: {e}"),
        }
    }
}

impl std::error::Error for AppAuthError {}

#[derive(Serialize)]
struct Claims {
    iat: u64,
    exp: u64,
    iss: String,
}

/// An installation access token and when it expires.
#[derive(Debug, Clone, Deserialize)]
pub struct InstallationToken {
    /// The token, for [`Auth::Installation`].
    pub token: Token,
    /// When it expires (RFC 3339).
    pub expires_at: String,
}

impl<'de> Deserialize<'de> for Token {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Token::new)
    }
}

impl AppCredentials {
    /// From the app's id and its private key (PEM, as GitHub hands it out).
    pub fn new(app_id: u64, private_key_pem: &[u8]) -> Result<Self, AppAuthError> {
        Ok(Self {
            app_id,
            key: EncodingKey::from_rsa_pem(private_key_pem).map_err(AppAuthError::Key)?,
        })
    }

    /// A JWT for the app itself, valid for nine minutes (GitHub allows ten),
    /// back-dated a minute for clock drift.
    pub fn jwt(&self, now: SystemTime) -> Result<Token, AppAuthError> {
        let now = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let claims = Claims {
            iat: now.saturating_sub(60),
            exp: now + 9 * 60,
            iss: self.app_id.to_string(),
        };
        jsonwebtoken::encode(&Header::new(Algorithm::RS256), &claims, &self.key)
            .map(Token::new)
            .map_err(AppAuthError::Sign)
    }

    /// Mints an installation access token
    /// (`POST /app/installations/{installation_id}/access_tokens`).
    pub async fn installation_token(
        &self,
        base_url: &str,
        installation_id: u64,
    ) -> Result<InstallationToken, AppAuthError> {
        let jwt = self.jwt(SystemTime::now())?;
        let gh = Octokit::builder()
            .base_url(base_url)
            .auth(Auth::AppJwt(jwt))
            .build()
            .map_err(AppAuthError::Build)?;
        let url = format!(
            "{}/app/installations/{installation_id}/access_tokens",
            gh.base_url()
        );
        let resp = gh
            .http()
            .post(url)
            .send()
            .await
            .map_err(|e| AppAuthError::Request(e.to_string()))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(AppAuthError::Request(format!("GitHub answered {status}")));
        }
        resp.json()
            .await
            .map_err(|e| AppAuthError::Request(e.to_string()))
    }
}
