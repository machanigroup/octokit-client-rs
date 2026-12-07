// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The generated API, one module per GitHub API tag, each behind the
//! cargo feature of the same name. Written by `cargo xtask generate`:
//! edit spec/, not this file.

/// Endpoints to manage GitHub Actions using the REST API.
///
/// 200 operations, from `spec/tags/actions.json`. Feature `actions`.
#[cfg(feature = "actions")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod actions {
    progenitor::generate_api!(
        spec = "spec/tags/actions.json",
        interface = Builder,
        tags = Merged
    );
}

/// Activity APIs provide access to notifications, subscriptions, and timelines.
///
/// 32 operations, from `spec/tags/activity.json`. Feature `activity`.
#[cfg(feature = "activity")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod activity {
    progenitor::generate_api!(
        spec = "spec/tags/activity.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage and interact with agent automations.
///
/// 19 operations, from `spec/tags/agent-automations.json`. Feature `agent-automations`.
#[cfg(feature = "agent-automations")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod agent_automations {
    progenitor::generate_api!(
        spec = "spec/tags/agent-automations.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Agent Merge enrollment for pull requests.
///
/// 3 operations, from `spec/tags/agent-merge.json`. Feature `agent-merge`.
#[cfg(feature = "agent-merge")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod agent_merge {
    progenitor::generate_api!(
        spec = "spec/tags/agent-merge.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage and interact with agent tasks.
///
/// 5 operations, from `spec/tags/agent-tasks.json`. Feature `agent-tasks`.
#[cfg(feature = "agent-tasks")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod agent_tasks {
    progenitor::generate_api!(
        spec = "spec/tags/agent-tasks.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints for Agents secrets and variables.
///
/// 30 operations, from `spec/tags/agents.json`. Feature `agents`.
#[cfg(feature = "agents")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod agents {
    progenitor::generate_api!(
        spec = "spec/tags/agents.json",
        interface = Builder,
        tags = Merged
    );
}

/// Information for integrations and installations.
///
/// 37 operations, from `spec/tags/apps.json`. Feature `apps`.
#[cfg(feature = "apps")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod apps {
    progenitor::generate_api!(
        spec = "spec/tags/apps.json",
        interface = Builder,
        tags = Merged
    );
}

/// Monitor charges and usage from Actions and Packages.
///
/// 13 operations, from `spec/tags/billing.json`. Feature `billing`.
#[cfg(feature = "billing")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod billing {
    progenitor::generate_api!(
        spec = "spec/tags/billing.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage campaigns via the REST API.
///
/// 5 operations, from `spec/tags/campaigns.json`. Feature `campaigns`.
#[cfg(feature = "campaigns")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod campaigns {
    progenitor::generate_api!(
        spec = "spec/tags/campaigns.json",
        interface = Builder,
        tags = Merged
    );
}

/// Rich interactions with checks run by your integrations.
///
/// 12 operations, from `spec/tags/checks.json`. Feature `checks`.
#[cfg(feature = "checks")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod checks {
    progenitor::generate_api!(
        spec = "spec/tags/checks.json",
        interface = Builder,
        tags = Merged
    );
}

/// Insights into reliability, maintainability, and efficiency of your codebase.
///
/// 4 operations, from `spec/tags/code-quality.json`. Feature `code-quality`.
#[cfg(feature = "code-quality")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod code_quality {
    progenitor::generate_api!(
        spec = "spec/tags/code-quality.json",
        interface = Builder,
        tags = Merged
    );
}

/// Retrieve code scanning alerts from a repository.
///
/// 23 operations, from `spec/tags/code-scanning.json`. Feature `code-scanning`.
#[cfg(feature = "code-scanning")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod code_scanning {
    progenitor::generate_api!(
        spec = "spec/tags/code-scanning.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Code security using the REST API.
///
/// 20 operations, from `spec/tags/code-security.json`. Feature `code-security`.
#[cfg(feature = "code-security")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod code_security {
    progenitor::generate_api!(
        spec = "spec/tags/code-security.json",
        interface = Builder,
        tags = Merged
    );
}

/// Insight into codes of conduct for your communities.
///
/// 2 operations, from `spec/tags/codes-of-conduct.json`. Feature `codes-of-conduct`.
#[cfg(feature = "codes-of-conduct")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod codes_of_conduct {
    progenitor::generate_api!(
        spec = "spec/tags/codes-of-conduct.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Codespaces using the REST API.
///
/// 48 operations, from `spec/tags/codespaces.json`. Feature `codespaces`.
#[cfg(feature = "codespaces")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod codespaces {
    progenitor::generate_api!(
        spec = "spec/tags/codespaces.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Copilot using the REST API.
///
/// 44 operations, from `spec/tags/copilot.json`. Feature `copilot`.
#[cfg(feature = "copilot")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod copilot {
    progenitor::generate_api!(
        spec = "spec/tags/copilot.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Copilot Spaces using the REST API.
///
/// 28 operations, from `spec/tags/copilot-spaces.json`. Feature `copilot-spaces`.
#[cfg(feature = "copilot-spaces")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod copilot_spaces {
    progenitor::generate_api!(
        spec = "spec/tags/copilot-spaces.json",
        interface = Builder,
        tags = Merged
    );
}

/// Revoke compromised or leaked GitHub credentials.
///
/// 1 operations, from `spec/tags/credentials.json`. Feature `credentials`.
#[cfg(feature = "credentials")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod credentials {
    progenitor::generate_api!(
        spec = "spec/tags/credentials.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Dependabot.
///
/// 27 operations, from `spec/tags/dependabot.json`. Feature `dependabot`.
#[cfg(feature = "dependabot")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod dependabot {
    progenitor::generate_api!(
        spec = "spec/tags/dependabot.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to access Dependency Graph features.
///
/// 5 operations, from `spec/tags/dependency-graph.json`. Feature `dependency-graph`.
#[cfg(feature = "dependency-graph")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod dependency_graph {
    progenitor::generate_api!(
        spec = "spec/tags/dependency-graph.json",
        interface = Builder,
        tags = Merged
    );
}

/// List emojis available to use on GitHub.
///
/// 1 operations, from `spec/tags/emojis.json`. Feature `emojis`.
#[cfg(feature = "emojis")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod emojis {
    progenitor::generate_api!(
        spec = "spec/tags/emojis.json",
        interface = Builder,
        tags = Merged
    );
}

/// View, modify your gists.
///
/// 20 operations, from `spec/tags/gists.json`. Feature `gists`.
#[cfg(feature = "gists")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod gists {
    progenitor::generate_api!(
        spec = "spec/tags/gists.json",
        interface = Builder,
        tags = Merged
    );
}

/// Raw Git functionality.
///
/// 13 operations, from `spec/tags/git.json`. Feature `git`.
#[cfg(feature = "git")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod git {
    progenitor::generate_api!(
        spec = "spec/tags/git.json",
        interface = Builder,
        tags = Merged
    );
}

/// View gitignore templates.
///
/// 2 operations, from `spec/tags/gitignore.json`. Feature `gitignore`.
#[cfg(feature = "gitignore")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod gitignore {
    progenitor::generate_api!(
        spec = "spec/tags/gitignore.json",
        interface = Builder,
        tags = Merged
    );
}

/// Manage hosted compute networking resources.
///
/// 6 operations, from `spec/tags/hosted-compute.json`. Feature `hosted-compute`.
#[cfg(feature = "hosted-compute")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod hosted_compute {
    progenitor::generate_api!(
        spec = "spec/tags/hosted-compute.json",
        interface = Builder,
        tags = Merged
    );
}

/// Owner or admin management of users interactions.
///
/// 16 operations, from `spec/tags/interactions.json`. Feature `interactions`.
#[cfg(feature = "interactions")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod interactions {
    progenitor::generate_api!(
        spec = "spec/tags/interactions.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with GitHub Issues.
///
/// 66 operations, from `spec/tags/issues.json`. Feature `issues`.
#[cfg(feature = "issues")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod issues {
    progenitor::generate_api!(
        spec = "spec/tags/issues.json",
        interface = Builder,
        tags = Merged
    );
}

/// View various OSS licenses.
///
/// 3 operations, from `spec/tags/licenses.json`. Feature `licenses`.
#[cfg(feature = "licenses")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod licenses {
    progenitor::generate_api!(
        spec = "spec/tags/licenses.json",
        interface = Builder,
        tags = Merged
    );
}

/// Render GitHub flavored Markdown.
///
/// 2 operations, from `spec/tags/markdown.json`. Feature `markdown`.
#[cfg(feature = "markdown")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod markdown {
    progenitor::generate_api!(
        spec = "spec/tags/markdown.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints that give information about the API.
///
/// 5 operations, from `spec/tags/meta.json`. Feature `meta`.
#[cfg(feature = "meta")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod meta {
    progenitor::generate_api!(
        spec = "spec/tags/meta.json",
        interface = Builder,
        tags = Merged
    );
}

/// Move projects to or from GitHub.
///
/// 22 operations, from `spec/tags/migrations.json`. Feature `migrations`.
#[cfg(feature = "migrations")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod migrations {
    progenitor::generate_api!(
        spec = "spec/tags/migrations.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage GitHub OIDC configuration using the REST API.
///
/// 8 operations, from `spec/tags/oidc.json`. Feature `oidc`.
#[cfg(feature = "oidc")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod oidc {
    progenitor::generate_api!(
        spec = "spec/tags/oidc.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with organizations.
///
/// 116 operations, from `spec/tags/orgs.json`. Feature `orgs`.
#[cfg(feature = "orgs")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod orgs {
    progenitor::generate_api!(
        spec = "spec/tags/orgs.json",
        interface = Builder,
        tags = Merged
    );
}

/// Manage packages for authenticated users and organizations.
///
/// 27 operations, from `spec/tags/packages.json`. Feature `packages`.
#[cfg(feature = "packages")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod packages {
    progenitor::generate_api!(
        spec = "spec/tags/packages.json",
        interface = Builder,
        tags = Merged
    );
}

/// Manage private registry configurations.
///
/// 6 operations, from `spec/tags/private-registries.json`. Feature `private-registries`.
#[cfg(feature = "private-registries")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod private_registries {
    progenitor::generate_api!(
        spec = "spec/tags/private-registries.json",
        interface = Builder,
        tags = Merged
    );
}

/// Endpoints to manage Projects using the REST API.
///
/// 26 operations, from `spec/tags/projects.json`. Feature `projects`.
#[cfg(feature = "projects")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod projects {
    progenitor::generate_api!(
        spec = "spec/tags/projects.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with GitHub Pull Requests.
///
/// 36 operations, from `spec/tags/pulls.json`. Feature `pulls`.
#[cfg(feature = "pulls")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod pulls {
    progenitor::generate_api!(
        spec = "spec/tags/pulls.json",
        interface = Builder,
        tags = Merged
    );
}

/// Check your current rate limit status.
///
/// 1 operations, from `spec/tags/rate-limit.json`. Feature `rate-limit`.
#[cfg(feature = "rate-limit")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod rate_limit {
    progenitor::generate_api!(
        spec = "spec/tags/rate-limit.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with reactions to various GitHub entities.
///
/// 15 operations, from `spec/tags/reactions.json`. Feature `reactions`.
#[cfg(feature = "reactions")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod reactions {
    progenitor::generate_api!(
        spec = "spec/tags/reactions.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with GitHub Repos.
///
/// 196 operations, from `spec/tags/repos.json`. Feature `repos`.
#[cfg(feature = "repos")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod repos {
    progenitor::generate_api!(
        spec = "spec/tags/repos.json",
        interface = Builder,
        tags = Merged
    );
}

/// Search for specific items on GitHub.
///
/// 7 operations, from `spec/tags/search.json`. Feature `search`.
#[cfg(feature = "search")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod search {
    progenitor::generate_api!(
        spec = "spec/tags/search.json",
        interface = Builder,
        tags = Merged
    );
}

/// Retrieve secret scanning alerts from a repository.
///
/// 13 operations, from `spec/tags/secret-scanning.json`. Feature `secret-scanning`.
#[cfg(feature = "secret-scanning")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod secret_scanning {
    progenitor::generate_api!(
        spec = "spec/tags/secret-scanning.json",
        interface = Builder,
        tags = Merged
    );
}

/// Manage security advisories.
///
/// 14 operations, from `spec/tags/security-advisories.json`. Feature `security-advisories`.
#[cfg(feature = "security-advisories")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod security_advisories {
    progenitor::generate_api!(
        spec = "spec/tags/security-advisories.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with GitHub Teams.
///
/// 32 operations, from `spec/tags/teams.json`. Feature `teams`.
#[cfg(feature = "teams")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod teams {
    progenitor::generate_api!(
        spec = "spec/tags/teams.json",
        interface = Builder,
        tags = Merged
    );
}

/// Interact with and view information about users and also current user.
///
/// 55 operations, from `spec/tags/users.json`. Feature `users`.
#[cfg(feature = "users")]
#[allow(
    missing_docs,
    unreachable_pub,
    unused_imports,
    clippy::all,
    clippy::pedantic,
    rust_2018_idioms
)]
pub mod users {
    progenitor::generate_api!(
        spec = "spec/tags/users.json",
        interface = Builder,
        tags = Merged
    );
}

impl crate::Octokit {
    /// The `actions` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "actions")]
    #[must_use]
    pub fn actions(&self) -> actions::Client {
        actions::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `activity` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "activity")]
    #[must_use]
    pub fn activity(&self) -> activity::Client {
        activity::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `agent-automations` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "agent-automations")]
    #[must_use]
    pub fn agent_automations(&self) -> agent_automations::Client {
        agent_automations::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `agent-merge` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "agent-merge")]
    #[must_use]
    pub fn agent_merge(&self) -> agent_merge::Client {
        agent_merge::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `agent-tasks` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "agent-tasks")]
    #[must_use]
    pub fn agent_tasks(&self) -> agent_tasks::Client {
        agent_tasks::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `agents` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "agents")]
    #[must_use]
    pub fn agents(&self) -> agents::Client {
        agents::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `apps` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "apps")]
    #[must_use]
    pub fn apps(&self) -> apps::Client {
        apps::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `billing` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "billing")]
    #[must_use]
    pub fn billing(&self) -> billing::Client {
        billing::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `campaigns` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "campaigns")]
    #[must_use]
    pub fn campaigns(&self) -> campaigns::Client {
        campaigns::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `checks` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "checks")]
    #[must_use]
    pub fn checks(&self) -> checks::Client {
        checks::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `code-quality` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "code-quality")]
    #[must_use]
    pub fn code_quality(&self) -> code_quality::Client {
        code_quality::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `code-scanning` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "code-scanning")]
    #[must_use]
    pub fn code_scanning(&self) -> code_scanning::Client {
        code_scanning::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `code-security` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "code-security")]
    #[must_use]
    pub fn code_security(&self) -> code_security::Client {
        code_security::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `codes-of-conduct` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "codes-of-conduct")]
    #[must_use]
    pub fn codes_of_conduct(&self) -> codes_of_conduct::Client {
        codes_of_conduct::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `codespaces` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "codespaces")]
    #[must_use]
    pub fn codespaces(&self) -> codespaces::Client {
        codespaces::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `copilot` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "copilot")]
    #[must_use]
    pub fn copilot(&self) -> copilot::Client {
        copilot::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `copilot-spaces` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "copilot-spaces")]
    #[must_use]
    pub fn copilot_spaces(&self) -> copilot_spaces::Client {
        copilot_spaces::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `credentials` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "credentials")]
    #[must_use]
    pub fn credentials(&self) -> credentials::Client {
        credentials::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `dependabot` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "dependabot")]
    #[must_use]
    pub fn dependabot(&self) -> dependabot::Client {
        dependabot::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `dependency-graph` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "dependency-graph")]
    #[must_use]
    pub fn dependency_graph(&self) -> dependency_graph::Client {
        dependency_graph::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `emojis` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "emojis")]
    #[must_use]
    pub fn emojis(&self) -> emojis::Client {
        emojis::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `gists` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "gists")]
    #[must_use]
    pub fn gists(&self) -> gists::Client {
        gists::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `git` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "git")]
    #[must_use]
    pub fn git(&self) -> git::Client {
        git::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `gitignore` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "gitignore")]
    #[must_use]
    pub fn gitignore(&self) -> gitignore::Client {
        gitignore::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `hosted-compute` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "hosted-compute")]
    #[must_use]
    pub fn hosted_compute(&self) -> hosted_compute::Client {
        hosted_compute::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `interactions` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "interactions")]
    #[must_use]
    pub fn interactions(&self) -> interactions::Client {
        interactions::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `issues` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "issues")]
    #[must_use]
    pub fn issues(&self) -> issues::Client {
        issues::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `licenses` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "licenses")]
    #[must_use]
    pub fn licenses(&self) -> licenses::Client {
        licenses::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `markdown` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "markdown")]
    #[must_use]
    pub fn markdown(&self) -> markdown::Client {
        markdown::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `meta` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "meta")]
    #[must_use]
    pub fn meta(&self) -> meta::Client {
        meta::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `migrations` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "migrations")]
    #[must_use]
    pub fn migrations(&self) -> migrations::Client {
        migrations::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `oidc` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "oidc")]
    #[must_use]
    pub fn oidc(&self) -> oidc::Client {
        oidc::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `orgs` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "orgs")]
    #[must_use]
    pub fn orgs(&self) -> orgs::Client {
        orgs::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `packages` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "packages")]
    #[must_use]
    pub fn packages(&self) -> packages::Client {
        packages::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `private-registries` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "private-registries")]
    #[must_use]
    pub fn private_registries(&self) -> private_registries::Client {
        private_registries::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `projects` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "projects")]
    #[must_use]
    pub fn projects(&self) -> projects::Client {
        projects::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `pulls` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "pulls")]
    #[must_use]
    pub fn pulls(&self) -> pulls::Client {
        pulls::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `rate-limit` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "rate-limit")]
    #[must_use]
    pub fn rate_limit(&self) -> rate_limit::Client {
        rate_limit::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `reactions` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "reactions")]
    #[must_use]
    pub fn reactions(&self) -> reactions::Client {
        reactions::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `repos` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "repos")]
    #[must_use]
    pub fn repos(&self) -> repos::Client {
        repos::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `search` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "search")]
    #[must_use]
    pub fn search(&self) -> search::Client {
        search::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `secret-scanning` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "secret-scanning")]
    #[must_use]
    pub fn secret_scanning(&self) -> secret_scanning::Client {
        secret_scanning::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `security-advisories` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "security-advisories")]
    #[must_use]
    pub fn security_advisories(&self) -> security_advisories::Client {
        security_advisories::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `teams` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "teams")]
    #[must_use]
    pub fn teams(&self) -> teams::Client {
        teams::Client::new_with_client(self.base_url(), self.http().clone())
    }

    /// The `users` operations, sharing this client's connection pool, auth and base URL.
    #[cfg(feature = "users")]
    #[must_use]
    pub fn users(&self) -> users::Client {
        users::Client::new_with_client(self.base_url(), self.http().clone())
    }
}
