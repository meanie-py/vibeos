//! vendor.yaml's model: which trees are VENDORED (third-party, kept in C) and which
//! `ours:` entries are translation targets. Shared by the vibeos-lint registry audit and
//! `tools/codegen port-audit`; the parse rejects what tools/vendored.py rejected.
use serde_json::Value;
use std::collections::BTreeMap;

pub fn norm(s: &str) -> String {
    s.replace('\\', "/").trim_matches('/').to_string()
}
pub fn within(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|r| r.starts_with('/'))
}
pub fn json_str<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}
pub fn optional_str(v: &Value, k: &str) -> Option<String> {
    json_str(v, k).filter(|s| !s.is_empty()).map(str::to_string)
}
pub fn strings(v: &Value, k: &str) -> Vec<String> {
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}
pub fn field_err(path: &str, field: &str) -> String {
    format!("{path} is missing required field `{field}`")
}

#[derive(Clone, Debug)]
pub struct Tree {
    pub path: String,
    pub name: String,
    pub reason: String,
    pub upstream: String,
    pub license: String,
    pub license_file: Option<String>,
    pub license_ref: Option<String>,
    pub patch: Option<String>,
    pub license_extra: BTreeMap<String, String>,
    pub license_note: Option<String>,
    pub headers: Vec<String>,
    pub version: Option<Value>,
    pub translate: String,
    pub unwelcome: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Ours {
    pub name: String,
    pub reason: String,
    pub paths: Vec<String>,
    /// `origin:` (Python default "unknown"); port-audit reads "Wine" in it.
    pub origin: String,
    pub license: String,
    pub license_file: Option<String>,
    /// Why we want it gone, and what is to replace it.
    pub unwelcome: Option<String>,
    /// The Rust crates made from it.
    pub translations: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Registry {
    pub containers: Vec<String>,
    pub trees: Vec<Tree>,
    pub ours: Vec<Ours>,
}
impl Registry {
    pub fn parse(raw: &Value) -> Result<Self, String> {
        if !raw.is_object() {
            return Err("vendor.yaml is not a mapping".into());
        }
        let mut trees = Vec::new();
        // `raw.get("trees", [])`: an absent list is empty, so it fails below as "registers
        // no trees"; one that is present but not a list is an error of its own.
        let empty = Vec::new();
        let ta = match raw.get("trees") {
            None => &empty,
            Some(t) => t.as_array().ok_or("vendor.yaml `trees` is not a list")?,
        };
        for (i, v) in ta.iter().enumerate() {
            if !v.is_object() {
                return Err(format!("trees[{i}] is not a mapping"));
            }
            for field in ["path", "name", "reason"] {
                if json_str(v, field).is_none_or(str::is_empty) {
                    return Err(field_err(&format!("trees[{i}]"), field));
                }
            }
            let path = json_str(v, "path").unwrap().to_string();
            let name = json_str(v, "name").unwrap().to_string();
            let reason = json_str(v, "reason").unwrap().to_string();
            let license_extra = v
                .get("license_extra")
                .and_then(Value::as_object)
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                        .collect()
                })
                .unwrap_or_default();
            trees.push(Tree {
                path,
                name,
                reason,
                upstream: json_str(v, "upstream").unwrap_or("unknown").into(),
                license: json_str(v, "license").unwrap_or("unknown").into(),
                license_file: optional_str(v, "license_file"),
                license_ref: optional_str(v, "license_ref"),
                patch: optional_str(v, "patch"),
                license_extra,
                license_note: optional_str(v, "license_note"),
                headers: strings(v, "headers"),
                version: v.get("version").filter(|x| !x.is_null()).cloned(),
                translate: match v.get("translate") {
                    None => "undecided".into(),
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Bool(true)) => "True".into(),
                    Some(Value::Bool(false)) => "False".into(),
                    Some(Value::Null) => "None".into(),
                    Some(value) => value.to_string(),
                },
                unwelcome: optional_str(v, "unwelcome"),
            });
        }
        if trees.is_empty() {
            return Err("vendor.yaml registers no trees".into());
        }
        let mut seen = BTreeMap::new();
        for (i, t) in trees.iter().enumerate() {
            if let Some(old) = seen.insert(&t.path, i) {
                return Err(format!(
                    "duplicate path `{}` (trees[{old}] and [{i}])",
                    t.path
                ));
            }
        }
        let mut ours = Vec::new();
        for (i, v) in raw
            .get("ours")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if !v.is_object() {
                return Err(format!("ours[{i}] is not a mapping"));
            }
            for field in ["name", "reason"] {
                if json_str(v, field).is_none_or(str::is_empty) {
                    return Err(field_err(&format!("ours[{i}]"), field));
                }
            }
            let mut paths = optional_str(v, "path").into_iter().collect::<Vec<_>>();
            if paths.is_empty() {
                paths = strings(v, "paths");
            }
            if paths.is_empty() {
                return Err(format!("ours[{i}] needs `path` or `paths`"));
            }
            ours.push(Ours {
                name: json_str(v, "name").unwrap().into(),
                reason: json_str(v, "reason").unwrap().into(),
                paths,
                origin: json_str(v, "origin").unwrap_or("unknown").into(),
                license: json_str(v, "license").unwrap_or("unknown").into(),
                license_file: optional_str(v, "license_file"),
                unwelcome: optional_str(v, "unwelcome"),
                translations: strings(v, "translations"),
            });
        }
        let mut os = BTreeMap::new();
        for (i, o) in ours.iter().enumerate() {
            // Match Python's OurTree.path property: only the first path represents
            // the entry for duplicate/overlap validation; classification still uses
            // every item in paths.
            let p = &o.paths[0];
            if let Some(old) = os.insert(p, i) {
                return Err(format!("duplicate path `{p}` (ours[{old}] and [{i}])"));
            }
            if trees
                .iter()
                .any(|t| t.prefixes().iter().any(|x| within(p, x)))
            {
                return Err(format!("ours[{i}] `{p}` is also covered by a `trees:` entry — it cannot be both vendored and a translation target"));
            }
        }
        Ok(Self {
            containers: strings(raw, "containers"),
            trees,
            ours,
        })
    }
    pub fn is_vendored(&self, p: &str) -> bool {
        let p = norm(p);
        self.trees
            .iter()
            .any(|t| t.prefixes().iter().any(|x| within(&p, x)))
    }
    pub fn is_ours(&self, p: &str) -> bool {
        let p = norm(p);
        self.ours
            .iter()
            .any(|o| o.paths.iter().any(|x| within(&p, x)))
    }
    pub fn classified(&self, p: &str) -> bool {
        self.is_vendored(p) || self.is_ours(p)
    }
    pub fn owner(&self, p: &str) -> Option<&Tree> {
        let p = norm(p);
        let mut best: Option<(&Tree, usize)> = None;
        for t in &self.trees {
            for prefix in
                std::iter::once(t.path.as_str()).chain(t.headers.iter().map(String::as_str))
            {
                if within(&p, prefix) && best.is_none_or(|(_, n)| prefix.len() > n) {
                    best = Some((t, prefix.len()));
                }
            }
        }
        best.map(|(t, _)| t)
    }
}
impl Tree {
    pub fn prefixes(&self) -> Vec<String> {
        std::iter::once(self.path.clone())
            .chain(self.headers.iter().cloned())
            .collect()
    }
}

/// Read and parse `<root>/vendor.yaml`.
pub fn load(root: &std::path::Path) -> Result<Registry, String> {
    let p = root.join("vendor.yaml");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    Registry::parse(&crate::yaml::parse(&text)?)
}
