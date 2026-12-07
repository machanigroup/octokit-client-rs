// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The generator for octokit-client.
//!
//! `cargo xtask generate <fixed.json>` reads GitHub's REST API description
//! after spec/fix.jq has cut and fixed it, splits it into one OpenAPI document
//! per API tag (each operation goes to its first tag), and runs progenitor over
//! each part with the settings the crate's macros use. An operation progenitor
//! refuses is dropped from its part and recorded with progenitor's reason.
//! It then writes:
//!
//! - spec/tags/<tag>.json, what each module is generated from;
//! - src/api.rs, the modules and their accessors on Octokit;
//! - the generated feature block in Cargo.toml;
//! - spec/dropped.md, the coverage report;
//! - the kept operations in spec/github.lock.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use progenitor::{GenerationSettings, Generator, InterfaceStyle, TagStyle};
use serde_json::{Map, Value, json};

const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "patch", "head", "options", "trace",
];

/// The tags compiled by default (keep in step with the README).
const DEFAULT_TAGS: [&str; 9] = [
    "repos",
    "pulls",
    "issues",
    "orgs",
    "teams",
    "users",
    "checks",
    "rate-limit",
    "meta",
];

#[derive(Clone)]
struct Op {
    id: String,
    method: String,
    path: String,
    tag: String,
}

struct Dropped {
    op: Op,
    reason: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, fixed] if cmd == "generate" => match generate(Path::new(fixed)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("xtask: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask generate <fixed-description.json>");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn generate(fixed: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(fixed).map_err(|e| format!("{}: {e}", fixed.display()))?;
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", fixed.display()))?;

    let mut dropped: Vec<Dropped> = Vec::new();
    for d in doc
        .get("x-octokit-dropped")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        dropped.push(Dropped {
            op: op_from(d),
            reason: str_of(d, "reason"),
        });
    }
    let narrowed: Vec<Value> = doc
        .get("x-octokit-narrowed")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // Every operation still in the description, grouped by its first tag.
    let mut by_tag: BTreeMap<String, Vec<Op>> = BTreeMap::new();
    for (path, item) in doc["paths"].as_object().into_iter().flatten() {
        for (method, op) in item.as_object().into_iter().flatten() {
            if !METHODS.contains(&method.as_str()) {
                continue;
            }
            let tag = op["tags"][0].as_str().unwrap_or("untagged").to_string();
            by_tag.entry(tag.clone()).or_default().push(Op {
                id: str_of(op, "operationId"),
                method: method.clone(),
                path: path.clone(),
                tag,
            });
        }
    }
    let tag_docs: BTreeMap<String, String> = doc["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| (str_of(t, "name"), str_of(t, "description")))
        .collect();

    let out_dir = root().join("spec/tags");
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let mut kept_by_tag: BTreeMap<String, Vec<Op>> = BTreeMap::new();
    for (tag, ops) in &by_tag {
        let (kept, refused) = settle(&doc, ops);
        eprintln!("{tag}: {} kept, {} dropped", kept.len(), refused.len());
        dropped.extend(refused);
        if kept.is_empty() {
            continue;
        }
        let part = part_of(&doc, &kept);
        let mut body = serde_json::to_string(&part).map_err(|e| e.to_string())?;
        body.push('\n');
        std::fs::write(out_dir.join(format!("{tag}.json")), body).map_err(|e| e.to_string())?;
        kept_by_tag.insert(tag.clone(), kept);
    }

    write_api_rs(&kept_by_tag, &tag_docs)?;
    write_features(&kept_by_tag)?;
    write_report(&by_tag, &kept_by_tag, &dropped, &narrowed)?;
    write_lock(&kept_by_tag)?;
    let kept: usize = kept_by_tag.values().map(Vec::len).sum();
    eprintln!("generated {kept} of {} operations", kept + dropped.len());
    Ok(())
}

fn str_of(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn op_from(v: &Value) -> Op {
    Op {
        id: str_of(v, "operationId"),
        method: str_of(v, "method"),
        path: str_of(v, "path"),
        tag: str_of(v, "tag"),
    }
}

/// Which of a tag's operations progenitor takes. First each operation alone;
/// then the survivors together, and if they clash, added one at a time.
fn settle(doc: &Value, ops: &[Op]) -> (Vec<Op>, Vec<Dropped>) {
    if try_generate(&part_of(doc, ops)).is_ok() {
        return (ops.to_vec(), Vec::new());
    }
    let mut alone = Vec::new();
    let mut refused = Vec::new();
    for op in ops {
        match try_generate(&part_of(doc, std::slice::from_ref(op))) {
            Ok(()) => alone.push(op.clone()),
            Err(reason) => refused.push(Dropped {
                op: op.clone(),
                reason,
            }),
        }
    }
    if try_generate(&part_of(doc, &alone)).is_ok() {
        return (alone, refused);
    }
    let mut kept: Vec<Op> = Vec::new();
    for op in alone {
        kept.push(op.clone());
        if let Err(e) = try_generate(&part_of(doc, &kept)) {
            kept.pop();
            refused.push(Dropped {
                op,
                reason: format!("Conflicts with another operation in its module: {e}"),
            });
        }
    }
    (kept, refused)
}

fn settings() -> GenerationSettings {
    let mut s = GenerationSettings::new();
    s.with_interface(InterfaceStyle::Builder)
        .with_tag(TagStyle::Merged);
    s
}

fn try_generate(part: &Value) -> Result<(), String> {
    let spec: openapiv3::OpenAPI =
        serde_json::from_value(part.clone()).map_err(|e| format!("Not valid OpenAPI 3.0: {e}"))?;
    let run = catch_unwind(AssertUnwindSafe(|| -> Result<String, String> {
        let generator = Generator::build(&settings(), &spec).map_err(|e| e.to_string())?;
        Ok(generator.generate_sdk().into_stream().to_string())
    }));
    match run {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(e)) => Err(format!("progenitor: {}", one_line(&e))),
        Err(panic) => {
            let msg = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_else(|| "unknown".to_string());
            Err(format!("progenitor panicked: {}", one_line(&msg)))
        }
    }
}

fn one_line(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > 300 {
        format!("{}...", s.chars().take(300).collect::<String>())
    } else {
        s
    }
}

/// The OpenAPI document for some operations: their paths, and only the
/// components they reach through $ref.
fn part_of(doc: &Value, ops: &[Op]) -> Value {
    let mut paths = Map::new();
    for op in ops {
        let item = &doc["paths"][&op.path];
        let entry = paths.entry(op.path.clone()).or_insert_with(|| {
            let mut m = Map::new();
            if let Some(p) = item.get("parameters") {
                m.insert("parameters".into(), p.clone());
            }
            Value::Object(m)
        });
        if let Value::Object(m) = entry {
            m.insert(op.method.clone(), item[&op.method].clone());
        }
    }
    let paths = Value::Object(paths);

    // The closure of #/components/<kind>/<name> references.
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut todo: Vec<(String, String)> = Vec::new();
    collect_refs(&paths, &mut todo);
    while let Some(r) = todo.pop() {
        if seen.insert(r.clone()) {
            collect_refs(&doc["components"][&r.0][&r.1], &mut todo);
        }
    }
    let mut components = Map::new();
    for (kind, name) in &seen {
        let target = components
            .entry(kind.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(m) = target {
            m.insert(name.clone(), doc["components"][kind][name].clone());
        }
    }

    json!({
        "openapi": doc["openapi"],
        "info": doc["info"],
        "paths": paths,
        "components": Value::Object(components),
    })
}

fn collect_refs(v: &Value, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(r)) = m.get("$ref") {
                let mut it = r.trim_start_matches("#/components/").splitn(2, '/');
                if let (Some(kind), Some(name)) = (it.next(), it.next()) {
                    out.push((kind.to_string(), name.to_string()));
                }
            }
            m.values().for_each(|x| collect_refs(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| collect_refs(x, out)),
        _ => {}
    }
}

fn module(tag: &str) -> String {
    tag.replace('-', "_")
}

fn first_sentence(s: &str) -> String {
    let s = s
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['[', ']'], "");
    let s = s
        .split(". ")
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .to_string();
    if s.is_empty() { s } else { format!("{s}.") }
}

fn write_api_rs(
    kept: &BTreeMap<String, Vec<Op>>,
    docs: &BTreeMap<String, String>,
) -> Result<(), String> {
    let mut s = String::from(
        "// Copyright 2026 Machani Group\n// SPDX-License-Identifier: Apache-2.0\n\n\
         //! The generated API, one module per GitHub API tag, each behind the\n\
         //! cargo feature of the same name. Written by `cargo xtask generate`:\n\
         //! edit spec/, not this file.\n",
    );
    for (tag, ops) in kept {
        let m = module(tag);
        let about = docs.get(tag).map(|d| first_sentence(d)).unwrap_or_default();
        let _ = write!(
            s,
            "\n/// {about}\n///\n/// {n} operations, from `spec/tags/{tag}.json`. Feature `{tag}`.\n\
             #[cfg(feature = \"{tag}\")]\n\
             #[allow(missing_docs, unreachable_pub, unused_imports, clippy::all, clippy::pedantic, rust_2018_idioms)]\n\
             pub mod {m} {{\n    progenitor::generate_api!(spec = \"spec/tags/{tag}.json\", interface = Builder, tags = Merged);\n}}\n",
            n = ops.len()
        );
    }
    s.push_str("\nimpl crate::Octokit {");
    for tag in kept.keys() {
        let m = module(tag);
        let _ = write!(
            s,
            "\n    /// The `{tag}` operations, sharing this client's connection pool, auth and base URL.\n\
             \x20   #[cfg(feature = \"{tag}\")]\n\
             \x20   #[must_use]\n\
             \x20   pub fn {m}(&self) -> {m}::Client {{\n\
             \x20       {m}::Client::new_with_client(self.base_url(), self.http().clone())\n\
             \x20   }}\n"
        );
    }
    s.push_str("}\n");
    std::fs::write(root().join("src/api.rs"), s).map_err(|e| e.to_string())
}

fn replace_block(path: &Path, begin: &str, end: &str, body: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (Some(a), Some(b)) = (text.find(begin), text.find(end)) else {
        return Err(format!(
            "{}: markers {begin:?} and {end:?} not found",
            path.display()
        ));
    };
    let head = &text[..a + begin.len()];
    let tail = &text[b..];
    std::fs::write(path, format!("{head}\n{body}{tail}")).map_err(|e| e.to_string())
}

fn write_features(kept: &BTreeMap<String, Vec<Op>>) -> Result<(), String> {
    let defaults: Vec<String> = DEFAULT_TAGS
        .iter()
        .filter(|t| kept.contains_key(**t))
        .map(|t| format!("\"{t}\""))
        .collect();
    let all: Vec<String> = kept.keys().map(|t| format!("\"{t}\"")).collect();
    let mut s = format!("default = [{}]\n", defaults.join(", "));
    let _ = writeln!(s, "# Every API module.\nfull = [{}]", all.join(", "));
    for tag in kept.keys() {
        let _ = writeln!(s, "{tag} = []");
    }
    replace_block(
        &root().join("Cargo.toml"),
        "# BEGIN generated features (cargo xtask generate)",
        "# END generated features",
        &s,
    )
}

fn write_lock(kept: &BTreeMap<String, Vec<Op>>) -> Result<(), String> {
    let mut s = String::from("operations = [\n");
    for op in kept.values().flatten() {
        let _ = writeln!(s, "    \"{}\",", op.id);
    }
    s.push_str("]\n");
    replace_block(
        &root().join("spec/github.lock"),
        "# BEGIN kept operations (cargo xtask generate)",
        "# END kept operations",
        &s,
    )
}

fn write_report(
    all: &BTreeMap<String, Vec<Op>>,
    kept: &BTreeMap<String, Vec<Op>>,
    dropped: &[Dropped],
    narrowed: &[Value],
) -> Result<(), String> {
    let mut per_tag: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (tag, ops) in all {
        per_tag.entry(tag.clone()).or_default().0 += ops.len();
    }
    for d in dropped {
        if !all.values().flatten().any(|o| o.id == d.op.id) {
            per_tag.entry(d.op.tag.clone()).or_default().0 += 1;
        }
    }
    for (tag, ops) in kept {
        per_tag.entry(tag.clone()).or_default().1 = ops.len();
    }
    let total: usize = per_tag.values().map(|v| v.0).sum();
    let generated: usize = per_tag.values().map(|v| v.1).sum();

    let mut s = String::from(
        "<!-- Written by `cargo xtask generate`. Do not edit by hand. -->\n\n# Coverage\n\n",
    );
    let _ = writeln!(
        s,
        "{generated} of {total} operations in the pinned description are generated ({:.1}%). \
         {} are dropped, each listed below with its reason. {} operations declare more than one \
         success response and keep one of them.\n",
        pct(generated, total),
        total - generated,
        narrowed.len()
    );
    s.push_str("| Tag (feature) | In description | Generated | Dropped |\n|---|---:|---:|---:|\n");
    for (tag, (n, k)) in &per_tag {
        let _ = writeln!(s, "| `{tag}` | {n} | {k} | {} |", n - k);
    }
    let _ = writeln!(
        s,
        "| **Total** | **{total}** | **{generated}** | **{}** |\n",
        total - generated
    );

    s.push_str("## Dropped operations\n\n");
    if dropped.is_empty() {
        s.push_str("None.\n\n");
    } else {
        s.push_str("| Operation | Method and path | Reason |\n|---|---|---|\n");
        let mut d: Vec<&Dropped> = dropped.iter().collect();
        d.sort_by(|a, b| (&a.op.tag, &a.op.id).cmp(&(&b.op.tag, &b.op.id)));
        for x in d {
            let _ = writeln!(
                s,
                "| `{}` | `{} {}` | {} |",
                x.op.id,
                x.op.method.to_uppercase(),
                x.op.path,
                x.reason.replace('|', "\\|")
            );
        }
        s.push('\n');
    }

    s.push_str(
        "## Operations with several success responses\n\n\
         progenitor types one success response per operation. These keep the one shown; \
         the others still succeed at the HTTP level but come back as \
         `Error::UnexpectedResponse`, whose raw response you can read.\n\n\
         | Operation | Kept | Not typed |\n|---|---|---|\n",
    );
    for n in narrowed {
        let other: Vec<String> = n["other"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(String::from)
            .collect();
        let _ = writeln!(
            s,
            "| `{}` | {} | {} |",
            str_of(n, "operationId"),
            str_of(n, "kept"),
            other.join(", ")
        );
    }
    std::fs::write(root().join("spec/dropped.md"), s).map_err(|e| e.to_string())
}

#[allow(clippy::cast_precision_loss)]
fn pct(a: usize, b: usize) -> f64 {
    if b == 0 {
        0.0
    } else {
        a as f64 * 100.0 / b as f64
    }
}
