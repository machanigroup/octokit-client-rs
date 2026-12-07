<!-- Written by `cargo xtask generate`. Do not edit by hand. -->

# Coverage

1266 of 1288 operations in the pinned description are generated (98.3%). 22 are dropped, each listed below with its reason. 63 operations declare more than one success response and keep one of them.

| Tag (feature) | In description | Generated | Dropped |
|---|---:|---:|---:|
| `actions` | 200 | 200 | 0 |
| `activity` | 34 | 32 | 2 |
| `agent-automations` | 19 | 19 | 0 |
| `agent-merge` | 3 | 3 | 0 |
| `agent-tasks` | 5 | 5 | 0 |
| `agents` | 30 | 30 | 0 |
| `apps` | 37 | 37 | 0 |
| `billing` | 13 | 13 | 0 |
| `campaigns` | 5 | 5 | 0 |
| `checks` | 12 | 12 | 0 |
| `classroom` | 6 | 0 | 6 |
| `code-quality` | 4 | 4 | 0 |
| `code-scanning` | 25 | 23 | 2 |
| `code-security` | 20 | 20 | 0 |
| `codes-of-conduct` | 2 | 2 | 0 |
| `codespaces` | 48 | 48 | 0 |
| `copilot` | 44 | 44 | 0 |
| `copilot-spaces` | 28 | 28 | 0 |
| `credentials` | 1 | 1 | 0 |
| `dependabot` | 27 | 27 | 0 |
| `dependency-graph` | 5 | 5 | 0 |
| `emojis` | 1 | 1 | 0 |
| `gists` | 20 | 20 | 0 |
| `git` | 13 | 13 | 0 |
| `gitignore` | 2 | 2 | 0 |
| `hosted-compute` | 6 | 6 | 0 |
| `interactions` | 16 | 16 | 0 |
| `issues` | 66 | 66 | 0 |
| `licenses` | 3 | 3 | 0 |
| `markdown` | 2 | 2 | 0 |
| `meta` | 5 | 5 | 0 |
| `migrations` | 22 | 22 | 0 |
| `oidc` | 8 | 8 | 0 |
| `orgs` | 116 | 116 | 0 |
| `packages` | 27 | 27 | 0 |
| `private-registries` | 6 | 6 | 0 |
| `projects` | 26 | 26 | 0 |
| `pulls` | 36 | 36 | 0 |
| `rate-limit` | 1 | 1 | 0 |
| `reactions` | 15 | 15 | 0 |
| `repos` | 204 | 196 | 8 |
| `search` | 7 | 7 | 0 |
| `secret-scanning` | 17 | 13 | 4 |
| `security-advisories` | 14 | 14 | 0 |
| `teams` | 32 | 32 | 0 |
| `users` | 55 | 55 | 0 |
| **Total** | **1288** | **1266** | **22** |

## Dropped operations

| Operation | Method and path | Reason |
|---|---|---|
| `activity/list-repos-starred-by-user` | `GET /users/{username}/starred` | progenitor: type error `ActivityListReposStarredByUserResponse` flattens the property `subtype_0`, whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map |
| `activity/list-stargazers-for-repo` | `GET /repos/{owner}/{repo}/stargazers` | progenitor: type error `ActivityListStargazersForRepoResponse` flattens the property `subtype_0`, whose type does not serialize as an object; serde can flatten only a struct, an enum, or a map |
| `classroom/get-a-classroom` | `GET /classrooms/{classroom_id}` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `classroom/get-an-assignment` | `GET /assignments/{assignment_id}` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `classroom/get-assignment-grades` | `GET /assignments/{assignment_id}/grades` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `classroom/list-accepted-assignments-for-an-assignment` | `GET /assignments/{assignment_id}/accepted_assignments` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `classroom/list-assignments-for-a-classroom` | `GET /classrooms/{classroom_id}/assignments` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `classroom/list-classrooms` | `GET /classrooms` | The description lists no success (2xx) response, only 410; there is nothing to type. |
| `code-scanning/create-variant-analysis` | `POST /repos/{owner}/{repo}/code-scanning/codeql/variant-analyses` | progenitor: type error the types with ids `5` and `32` are both named `CodeScanningVariantAnalysisStatus` |
| `code-scanning/get-variant-analysis` | `GET /repos/{owner}/{repo}/code-scanning/codeql/variant-analyses/{codeql_variant_analysis_id}` | progenitor: type error the types with ids `5` and `32` are both named `CodeScanningVariantAnalysisStatus` |
| `repos/create-org-ruleset` | `POST /orgs/{org}/rulesets` | progenitor: type error the types with ids `39` and `248` are both named `RepositoryRulesetConditions` |
| `repos/create-repo-ruleset` | `POST /repos/{owner}/{repo}/rulesets` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `repos/get-org-ruleset` | `GET /orgs/{org}/rulesets/{ruleset_id}` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `repos/get-org-rulesets` | `GET /orgs/{org}/rulesets` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `repos/get-repo-ruleset` | `GET /repos/{owner}/{repo}/rulesets/{ruleset_id}` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `repos/get-repo-rulesets` | `GET /repos/{owner}/{repo}/rulesets` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `repos/update-org-ruleset` | `PUT /orgs/{org}/rulesets/{ruleset_id}` | progenitor: type error the types with ids `39` and `248` are both named `RepositoryRulesetConditions` |
| `repos/update-repo-ruleset` | `PUT /repos/{owner}/{repo}/rulesets/{ruleset_id}` | progenitor: type error the types with ids `38` and `247` are both named `RepositoryRulesetConditions` |
| `secret-scanning/get-alert` | `GET /repos/{owner}/{repo}/secret-scanning/alerts/{alert_number}` | progenitor: type error the types with ids `6` and `32` are both named `NullableSecretScanningFirstDetectedLocation` |
| `secret-scanning/list-alerts-for-org` | `GET /orgs/{org}/secret-scanning/alerts` | progenitor: type error the types with ids `6` and `33` are both named `NullableSecretScanningFirstDetectedLocation` |
| `secret-scanning/list-alerts-for-repo` | `GET /repos/{owner}/{repo}/secret-scanning/alerts` | progenitor: type error the types with ids `6` and `31` are both named `NullableSecretScanningFirstDetectedLocation` |
| `secret-scanning/update-alert` | `PATCH /repos/{owner}/{repo}/secret-scanning/alerts/{alert_number}` | progenitor: type error the types with ids `6` and `34` are both named `NullableSecretScanningFirstDetectedLocation` |

## Operations with several success responses

progenitor types one success response per operation. These keep the one shown; the others still succeed at the HTTP level but come back as `Error::UnexpectedResponse`, whose raw response you can read.

| Operation | Kept | Not typed |
|---|---|---|
| `agent-merge/put-agent-merge-enrollment` | 200 | 201 |
| `copilot/copilot-enterprise-repos-one-day-report` | 200 | 204 |
| `activity/mark-notifications-as-read` | 202 | 205 |
| `actions/create-or-update-org-secret` | 201 | 204 |
| `agents/create-or-update-org-secret` | 201 | 204 |
| `orgs/set-cluster-deployment-records` | 200 | 207 |
| `orgs/delete-attestations-by-subject-digest` | 200 | 204 |
| `orgs/delete-attestations-by-id` | 200 | 204 |
| `code-security/update-configuration` | 200 | 204 |
| `codespaces/create-or-update-org-secret` | 201 | 204 |
| `copilot-spaces/update-collaborator-for-org` | 200 | 204 |
| `copilot-spaces/create-resource-for-org` | 200 | 201 |
| `copilot/copilot-organization-one-day-usage-metrics` | 200 | 204 |
| `copilot/copilot-organization-repos-one-day-report` | 200 | 204 |
| `copilot/copilot-organization-user-teams-one-day-report` | 200 | 204 |
| `copilot/copilot-organization-users-one-day-usage-metrics` | 200 | 204 |
| `dependabot/create-or-update-org-secret` | 201 | 204 |
| `orgs/convert-member-to-outside-collaborator` | 202 | 204 |
| `teams/update-in-org` | 200 | 201 |
| `teams/check-permissions-for-repo-in-org` | 200 | 204 |
| `actions/create-or-update-repo-secret` | 201 | 204 |
| `actions/create-workflow-dispatch` | 200 | 204 |
| `agents/create-or-update-repo-secret` | 201 | 204 |
| `checks/create-suite` | 200 | 201 |
| `code-quality/update-setup` | 200 | 202 |
| `code-scanning/create-autofix` | 200 | 202 |
| `code-scanning/update-default-setup` | 200 | 202 |
| `code-security/get-configuration-for-repository` | 200 | 204 |
| `codespaces/create-with-repo-for-authenticated-user` | 201 | 202 |
| `codespaces/create-or-update-repo-secret` | 201 | 204 |
| `repos/add-collaborator` | 201 | 204 |
| `reactions/create-for-commit-comment` | 200 | 201 |
| `repos/create-or-update-file-contents` | 200 | 201 |
| `repos/list-contributors` | 200 | 204 |
| `dependabot/create-or-update-repo-secret` | 201 | 204 |
| `repos/create-deployment` | 201 | 202 |
| `actions/create-or-update-environment-secret` | 201 | 204 |
| `reactions/create-for-issue-comment` | 200 | 201 |
| `reactions/create-for-issue` | 200 | 201 |
| `repos/merge` | 201 | 204 |
| `activity/mark-repo-notifications-as-read` | 202 | 205 |
| `repos/get-pages-health-check` | 200 | 202 |
| `reactions/create-for-pull-request-review-comment` | 200 | 201 |
| `codespaces/create-with-pr-for-authenticated-user` | 201 | 202 |
| `pulls/merge-async` | 200 | 202 |
| `reactions/create-for-release` | 200 | 201 |
| `pull-request-stacks/unstack` | 200 | 204 |
| `repos/get-code-frequency-stats` | 200 | 202, 204 |
| `repos/get-commit-activity-stats` | 200 | 202, 204 |
| `repos/get-contributors-stats` | 200 | 202, 204 |
| `repos/get-punch-card-stats` | 200 | 204 |
| `repos/enable-vulnerability-alerts` | 202 | 204 |
| `teams/update-legacy` | 200 | 201 |
| `teams/check-permissions-for-repo-legacy` | 200 | 204 |
| `codespaces/create-for-authenticated-user` | 201 | 202 |
| `codespaces/create-or-update-secret-for-authenticated-user` | 201 | 204 |
| `interactions/get-restrictions-for-authenticated-user` | 200 | 204 |
| `orgs/update-membership-for-authenticated-user` | 200 | 202 |
| `users/delete-attestations-by-subject-digest` | 200 | 204 |
| `users/delete-attestations-by-id` | 200 | 204 |
| `users/list-attestations` | 200 | 201, 204 |
| `copilot-spaces/update-collaborator-for-user` | 200 | 204 |
| `copilot-spaces/create-resource-for-user` | 200 | 201 |
