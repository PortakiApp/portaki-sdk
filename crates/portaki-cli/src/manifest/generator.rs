//! Merges `OUT_DIR/portaki-emissions/*.json` into `manifest.json`.

use std::fs;
use std::path::{Path, PathBuf};

/// The manifest version this version of the CLI produces.
///
/// Named rather than repeated as a literal: `ci check` compares a module's manifest against this
/// reference, and two literals that have to stay equal always end up drifting apart.
pub const MANIFEST_VERSION: &str = "1";

/// The SDUI schema version this version of the CLI produces, for both shells.
pub const SDUI_SCHEMA_VERSION: &str = "1";

use anyhow::{Context, Result};
use portaki_sdk::capability::CapabilityId;
use portaki_sdk::manifest::{
    DispatchExample, ManifestAuthor, ManifestCapabilities, ManifestCommand, ManifestConnectors,
    ManifestDependency, ManifestEntity, ManifestEventSubscription, ManifestEvents, ManifestI18n,
    ManifestOptionalCapability, ManifestQuery, ManifestSurface, ManifestSurfaces, ModuleManifest,
    OperationParams, ParamShape, ParamType, UiSchemaVersions,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::str::FromStr;
use walkdir::WalkDir;

/// One emission file produced by proc-macros during `cargo build`.
#[derive(Debug, Clone, Deserialize)]
pub struct EmissionFile {
    /// Emission kind (`module`, `surface`, …).
    pub kind: String,
    #[serde(flatten)]
    pub data: Value,
}

/// Collects the emission JSON files of the latest compilation from a directory tree.
///
/// The macros never delete a fragment, so a renamed or removed declaration keeps its file from
/// an earlier compilation — and would keep publishing a nav entry, surface or operation that no
/// longer exists. Each compilation stamps its fragments with one `build` id; only those sharing
/// the id of the most recently written file are kept. Fragments without an id (older SDKs) all
/// share the absent one, as before.
pub fn collect_emissions(root: &Path) -> Result<Vec<EmissionFile>> {
    if !root.exists() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let text = fs::read_to_string(path)
            .with_context(|| format!("read emission {}", path.display()))?;
        let mut parsed: EmissionFile =
            serde_json::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
        resolve_vocabulary(&mut parsed.data)
            .with_context(|| format!("resolve {}", path.display()))?;
        let written = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        files.push((written, parsed));
    }

    let latest = files
        .iter()
        .max_by_key(|(written, _)| *written)
        .map(|(_, emission)| emission.data.get("build").cloned());
    Ok(files
        .into_iter()
        .filter(|(_, emission)| Some(emission.data.get("build").cloned()) == latest)
        .map(|(_, emission)| emission)
        .collect())
}

/// Replaces every `Vocabulary::Variant` a typed macro argument emitted by its wire string.
///
/// The macros cannot read the SDK's enums — they see tokens — so they emit the variant and let the
/// compiler check it exists. The wire string comes from here, through the same enum: there is no
/// second list to drift.
pub fn resolve_vocabulary(value: &mut Value) -> Result<()> {
    match value {
        Value::String(text) => {
            if let Some((vocabulary, variant)) = text.split_once("::") {
                let typed = |s: &str| {
                    s.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                        && s.chars().all(|c| c.is_ascii_alphanumeric())
                };
                if typed(vocabulary) && typed(variant) {
                    let wire =
                        portaki_sdk::vocab::wire_of(vocabulary, variant).with_context(|| {
                            format!(
                            "{text} is not in this CLI's portaki-sdk — build with the CLI of the \
                             SDK the module links"
                        )
                        })?;
                    *text = wire.to_string();
                }
            }
        }
        Value::Array(items) => items.iter_mut().try_for_each(resolve_vocabulary)?,
        Value::Object(fields) => fields.values_mut().try_for_each(resolve_vocabulary)?,
        _ => {}
    }
    Ok(())
}

/// Generates a [`ModuleManifest`] from emission files and crate metadata.
/// ADR-0021: a connector whose destination the module sets itself (no `credential_provider_id`,
/// so no platform catalogue pins it) must say, for every operation, which arguments it accepts
/// (`fields`) and what data it sends (`sends`). Optional, the declaration would be skipped by
/// exactly the author it exists for.
fn require_declared_egress(custom_connectors: &[Value]) -> Result<()> {
    for connector in custom_connectors {
        let provider = connector["credentialProviderId"]
            .as_str()
            .unwrap_or_default();
        if !provider.trim().is_empty() {
            continue;
        }
        let id = connector["id"].as_str().unwrap_or_default();
        for operation in connector["operations"].as_array().into_iter().flatten() {
            for key in ["fields", "sends"] {
                if matches!(operation.get(key), None | Some(Value::Null)) {
                    anyhow::bail!(
                        "connector `{id}`, operation `{}`: declare `{key}` on #[connector_op] — \
                         a connector the module points itself must say what it accepts and sends",
                        operation["id"].as_str().unwrap_or_default()
                    );
                }
            }
        }
    }
    Ok(())
}

pub fn generate_manifest(
    emissions: &[EmissionFile],
    default_locale: &str,
    supported_locales: &[String],
) -> Result<ModuleManifest> {
    let module = emissions
        .iter()
        .find(|e| e.kind == "module")
        .context("missing module emission — add portaki_module!(...) to lib.rs")?;

    let id = module.data["id"]
        .as_str()
        .context("module emission missing id")?
        .to_string();
    let version = module.data["version"]
        .as_str()
        .unwrap_or("0.1.0")
        .to_string();
    let display_name = module.data["displayName"]
        .as_str()
        .unwrap_or("module.displayName")
        .to_string();
    let description = module.data["description"]
        .as_str()
        .unwrap_or("module.description")
        .to_string();
    let author_name = module.data["author"]["name"]
        .as_str()
        .unwrap_or("Syntax Labs")
        .to_string();

    let mut required_caps = Vec::new();
    let mut optional_caps = Vec::new();
    let mut provided_caps = Vec::new();
    let mut shares = BTreeMap::new();
    let mut declared = Vec::new();
    let mut paths = BTreeMap::new();
    let mut peer_commands = BTreeMap::new();
    let mut depends = Vec::new();
    let mut builtin_connectors = Vec::new();
    let mut custom_connectors: Vec<Value> = Vec::new();

    for emission in emissions {
        match emission.kind.as_str() {
            "capability" => {
                let id_raw = emission.data["id"].as_str().unwrap_or_default();
                if id_raw.is_empty() {
                    continue;
                }
                let provided = emission.data["provided"].as_bool().unwrap_or(false);
                if provided {
                    let strings = |key: &str| -> Vec<String> {
                        emission.data[key]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|value| value.as_str().map(str::to_string))
                            .collect()
                    };
                    for (map, key) in [(&mut shares, "shares"), (&mut peer_commands, "commands")] {
                        let values = strings(key);
                        if !values.is_empty() {
                            map.insert(id_raw.to_string(), values);
                        }
                    }
                    if let Some(path) = emission.data["path"].as_str() {
                        paths.insert(id_raw.to_string(), path.to_string());
                    }
                }
                // A capability a module names itself: offered to peers, or depended on.
                if !portaki_sdk::capability::is_known(id_raw)
                    && portaki_sdk::capability::is_module_declared(id_raw)
                {
                    if provided {
                        declared.push(id_raw.to_string());
                    } else {
                        depends.push(ManifestDependency {
                            id: id_raw.to_string(),
                            optional: emission.data["optional"].as_bool().unwrap_or(false),
                        });
                    }
                    continue;
                }
                let id = CapabilityId::from_str(id_raw)
                    .with_context(|| format!("unknown capability id in emission: {id_raw}"))?;
                if provided {
                    provided_caps.push(id);
                } else if emission.data["optional"].as_bool().unwrap_or(false) {
                    optional_caps.push(ManifestOptionalCapability {
                        id,
                        purpose_key: emission.data["purposeKey"]
                            .as_str()
                            .unwrap_or("capability.purpose")
                            .to_string(),
                        fallback_key: emission.data["fallbackKey"]
                            .as_str()
                            .unwrap_or("capability.fallback")
                            .to_string(),
                    });
                } else {
                    required_caps.push(id);
                }
            }
            "connector_builtin" => {
                if let Some(id) = emission.data["id"].as_str() {
                    builtin_connectors.push(id.to_string());
                }
            }
            "connector_custom" => {
                let mut connector = serde_json::json!({
                    "id": emission.data["id"],
                    "displayNameKey": emission.data["displayNameKey"],
                    "baseUrl": emission.data["baseUrl"],
                    "credentialProviderId": emission.data["credentialProviderId"],
                    "operations": []
                });
                for key in ["auth", "monthlyQuota", "tokenUrl", "scopes", "authPrefix"] {
                    if let Some(value) = emission.data.get(key).filter(|v| !v.is_null()) {
                        if let Some(obj) = connector.as_object_mut() {
                            obj.insert(key.to_string(), value.clone());
                        }
                    }
                }
                // Empty maps and the default (`hostKey: true`) stay out: the manifest says only what differs.
                if let Some(obj) = connector.as_object_mut() {
                    for key in ["headers", "headerArgs"] {
                        if let Some(map) = emission
                            .data
                            .get(key)
                            .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()))
                        {
                            obj.insert(key.to_string(), map.clone());
                        }
                    }
                    if emission.data.get("hostKey") == Some(&Value::Bool(false)) {
                        obj.insert("hostKey".to_string(), Value::Bool(false));
                    }
                }
                custom_connectors.push(connector);
            }
            _ => {}
        }
    }

    for emission in emissions {
        if emission.kind != "connector_op" {
            continue;
        }
        let mut operation = serde_json::json!({
            "id": emission.data["fn"],
            "method": emission.data["method"],
            "path": emission.data["path"],
        });
        // ADR-0021: what the operation accepts and what it says it sends, absent when undeclared.
        for key in ["fields", "sends"] {
            if let Some(value) = emission.data.get(key).filter(|v| !v.is_null()) {
                if let Some(obj) = operation.as_object_mut() {
                    obj.insert(key.to_string(), value.clone());
                }
            }
        }
        // The operation names its connector; an older one (no `connector`) goes to the last
        // connector declared, which was right only while a module had a single custom connector.
        let target = match emission.data.get("connector").and_then(Value::as_str) {
            Some(id) => Some(
                custom_connectors
                    .iter_mut()
                    .find(|c| c["id"].as_str() == Some(id))
                    .with_context(|| {
                        format!(
                            "#[connector_op(connector = \"{id}\")] on `{}`: no #[custom_connector] with that id",
                            emission.data["fn"].as_str().unwrap_or_default()
                        )
                    })?,
            ),
            None => custom_connectors.last_mut(),
        };
        if let Some(connector) = target {
            if let Some(ops) = connector
                .get_mut("operations")
                .and_then(Value::as_array_mut)
            {
                ops.push(operation);
            }
        }
    }
    require_declared_egress(&custom_connectors)?;

    let mut host_surfaces = Vec::new();
    let mut guest_surfaces = Vec::new();
    for emission in emissions {
        if emission.kind != "surface" {
            continue;
        }
        let surface = ManifestSurface {
            id: emission.data["id"].as_str().unwrap_or_default().to_string(),
            render_fn: emission.data["renderFn"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            display_name_key: emission.data["displayNameKey"].as_str().map(str::to_string),
        };
        match emission.data["context"].as_str().unwrap_or("guest") {
            "host" => host_surfaces.push(surface),
            _ => guest_surfaces.push(surface),
        }
    }

    let shapes = param_shapes(emissions);
    let dispatch_examples = emissions
        .iter()
        .filter(|e| e.kind == "query" || e.kind == "command")
        .flat_map(|e| {
            e.data["examples"]
                .as_array()
                .into_iter()
                .flatten()
                .map(move |example| DispatchExample {
                    kind: e.kind.clone(),
                    name: e.data["name"].as_str().unwrap_or_default().to_string(),
                    label: example["label"].as_str().unwrap_or_default().to_string(),
                    input: example["input"].clone(),
                })
        })
        .collect();
    let mut queries = Vec::new();
    let mut commands = Vec::new();
    let mut subscribes = Vec::new();
    let mut entities = Vec::new();

    for emission in emissions {
        match emission.kind.as_str() {
            "query" => {
                let args = emission.data["args"].as_str().map(str::to_string);
                queries.push(ManifestQuery {
                    name: emission.data["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    r#fn: emission.data["fn"].as_str().unwrap_or_default().to_string(),
                    params: args
                        .as_deref()
                        .and_then(|args| resolve_params(args, &shapes)),
                    args,
                    guest: emission.data["guest"].as_bool().unwrap_or(false),
                })
            }
            "command" => {
                let args = emission.data["args"].as_str().map(str::to_string);
                commands.push(ManifestCommand {
                    name: emission.data["name"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    r#fn: emission.data["fn"].as_str().unwrap_or_default().to_string(),
                    params: args
                        .as_deref()
                        .and_then(|args| resolve_params(args, &shapes)),
                    args,
                    guest: emission.data["guest"].as_bool().unwrap_or(false),
                })
            }
            "event_handler" => subscribes.push(ManifestEventSubscription {
                r#type: emission.data["type"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                handler: emission.data["handler"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            }),
            "entity" => entities.push(ManifestEntity {
                name: emission.data["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                schema_version: emission.data["schemaVersion"].as_u64().unwrap_or(1) as u32,
                fields: emission.data["fields"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default(),
            }),
            _ => {}
        }
    }

    let emails = emissions
        .iter()
        .filter(|e| e.kind == "email")
        .map(|e| {
            // The key is not manifest material: the catalogue pulls the translated description
            // from it.
            let mut email = e.data.clone();
            if let Some(object) = email.as_object_mut() {
                object.remove("descriptionKey");
            }
            email
        })
        .collect();

    Ok(ModuleManifest {
        manifest_version: MANIFEST_VERSION.to_string(),
        id,
        version,
        display_name,
        description,
        author: ManifestAuthor {
            name: author_name,
            url: Some("https://syntax-labs.fr".to_string()),
            support_email: Some("support@syntax-labs.fr".to_string()),
        },
        ui_schema: UiSchemaVersions {
            host: SDUI_SCHEMA_VERSION.to_string(),
            guest: SDUI_SCHEMA_VERSION.to_string(),
        },
        capabilities: ManifestCapabilities {
            required: required_caps,
            optional: optional_caps,
            provided: provided_caps,
            shares,
            declared,
            paths,
            commands: peer_commands,
            depends,
        },
        connectors: ManifestConnectors {
            builtin: builtin_connectors,
            custom: custom_connectors,
        },
        entities,
        surfaces: ManifestSurfaces {
            host: host_surfaces,
            guest: guest_surfaces,
        },
        queries,
        commands,
        emails,
        dispatch_examples,
        events: ManifestEvents {
            emits: Vec::new(),
            subscribes,
        },
        i18n: ManifestI18n {
            default: default_locale.to_string(),
            supported: supported_locales.to_vec(),
        },
    })
}

/// Adds `core.storage` to the required capabilities when the code stores anything — a KV or
/// repository feature of `portaki-sdk`, an `#[entity]`, a `#[portaki_sdk::config]` (whose
/// `legacyConfigAdopted` clears KV keys) — and the module did not declare it.
pub fn imply_storage(
    manifest: &mut ModuleManifest,
    emissions: &[EmissionFile],
    sdk_features: &[String],
) {
    let stores = sdk_features.iter().any(|f| f == "kv" || f == "repo")
        || emissions
            .iter()
            .any(|e| e.kind == "config" || e.kind == "entity");
    let required = &mut manifest.capabilities.required;
    if stores && !required.contains(&CapabilityId::Storage) {
        required.push(CapabilityId::Storage);
    }
}

/// Writes `manifest.json` to `dest`.
/// The argument shapes emitted by `#[params]`, by type name.
fn param_shapes(emissions: &[EmissionFile]) -> BTreeMap<String, ParamShape> {
    emissions
        .iter()
        .filter(|emission| emission.kind == "params")
        .filter_map(|emission| {
            let name = emission.data["name"].as_str()?.to_string();
            let shape = serde_json::from_value(emission.data.clone()).ok()?;
            Some((name, shape))
        })
        .collect()
}

/// An operation's arguments, along with the types they name.
///
/// `None` when the type does not carry `#[params]`: the operation keeps its `args`, and the
/// sandbox says which type to annotate rather than inventing a shape. `EmptyArgs` is known without
/// any emission — it lives in the SDK, whose emissions do not join the module's.
pub fn resolve_params(
    args: &str,
    shapes: &BTreeMap<String, ParamShape>,
) -> Option<OperationParams> {
    if args == "EmptyArgs" {
        return Some(OperationParams::default());
    }
    let shape = shapes.get(args)?.clone();
    let mut defs = BTreeMap::new();
    let mut pending: Vec<String> = references(&shape);
    while let Some(name) = pending.pop() {
        if name == args || defs.contains_key(&name) {
            continue;
        }
        if let Some(nested) = shapes.get(&name) {
            pending.extend(references(nested));
            defs.insert(name, nested.clone());
        }
    }
    Some(OperationParams { shape, defs })
}

fn references(shape: &ParamShape) -> Vec<String> {
    fn walk(ty: &ParamType, into: &mut Vec<String>) {
        if let Some(name) = &ty.reference {
            into.push(name.clone());
        }
        for inner in [&ty.items, &ty.values].into_iter().flatten() {
            walk(inner, into);
        }
    }
    let mut names = Vec::new();
    for field in &shape.fields {
        walk(&field.ty, &mut names);
    }
    names
}

pub fn write_manifest(manifest: &ModuleManifest, dest: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(manifest)?;
    fs::write(dest, json).with_context(|| format!("write {}", dest.display()))?;
    Ok(())
}

/// Finds the `portaki-emissions` directory of the module's latest compile.
///
/// Cargo keeps one build directory per fingerprint — per profile, target, SDK version, feature
/// set — so `target/` accumulates several emission trees, most of them stale. The right one is
/// the **most recently written**, judged on the files it holds: a directory's own mtime only
/// moves when an entry is created or removed, not when the macros rewrite a fragment in place.
///
/// This used to pick the last one *by path*. `release` sorts after `debug`, and a hash after
/// another, so a module could have its manifest regenerated from six-week-old emissions on every
/// build — the published version, the operations, the surfaces all silently stale.
///
/// Only the module's own crate is considered (`build/<crate>-<hash>/out/portaki-emissions`, or
/// `build/<crate>/<hash>/out/portaki-emissions` with recent versions of Cargo): in a `target/`
/// shared by a workspace, another member's emissions are just as fresh and wrong.
pub fn find_emissions_dir(module_root: &Path) -> Option<PathBuf> {
    find_emissions_dir_in(&module_root.join("target"), module_root)
}

/// The same, in a given `target/` — the one a workspace build actually wrote to.
///
/// A monorepo member may pin `target-dir` in its own `.cargo/config.toml`: a `cargo build
/// --workspace` run from one member then writes every member's emissions under that member's
/// `target/`, and the others' own `target/` holds nothing fresh.
pub fn find_emissions_dir_in(target: &Path, module_root: &Path) -> Option<PathBuf> {
    let target = target.to_path_buf();
    if !target.exists() {
        return None;
    }
    let crate_name = fs::read_to_string(module_root.join("Cargo.toml"))
        .ok()
        .and_then(|cargo| package_name(&cargo));

    // `target/<triple>/<profile>/build/<crate>/<hash>/out/portaki-emissions` is seven levels deep;
    // walking further only reads compiled artifacts.
    let all: Vec<PathBuf> = WalkDir::new(&target)
        .max_depth(7)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_dir() && entry.file_name() == "portaki-emissions")
        .map(|entry| entry.path().to_path_buf())
        .collect();

    let own: Vec<&PathBuf> = match &crate_name {
        Some(name) => all.iter().filter(|dir| built_for(dir, name)).collect(),
        None => Vec::new(),
    };
    // Unknown crate name, or a layout we do not recognise: every tree competes, freshest wins.
    let pool: Vec<&PathBuf> = if own.is_empty() {
        all.iter().collect()
    } else {
        own
    };

    pool.into_iter()
        .max_by_key(|dir| last_written(dir))
        .cloned()
}

/// Whether `…/build/<crate>-<hash>/out/portaki-emissions`, or the `<crate>/<hash>` layout of
/// recent versions of Cargo, belongs to `crate_name`.
///
/// The hash is checked to be one: `ical-` prefixes both `ical-sync-9f3a…` and a crate named
/// `ical`, and only the remainder tells them apart.
fn built_for(emissions_dir: &Path, crate_name: &str) -> bool {
    let Some(build_dir) = emissions_dir.parent().and_then(Path::parent) else {
        return false;
    };
    let Some(dir_name) = build_dir.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let is_hash = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit());
    let nested = build_dir
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == crate_name);
    (nested && is_hash(dir_name))
        || dir_name
            .strip_prefix(crate_name)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(is_hash)
}

/// The latest write inside an emission tree — its files; the directory itself only when empty.
///
/// Not the max of both: a directory recreated today would lend its date to fragments written
/// weeks ago, which is the very staleness this avoids.
fn last_written(dir: &Path) -> std::time::SystemTime {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .max()
        .or_else(|| fs::metadata(dir).and_then(|meta| meta.modified()).ok())
        .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
}

/// The `[package]` name of a `Cargo.toml` — read in its own section, like the crate version.
fn package_name(cargo: &str) -> Option<String> {
    let mut in_package = false;
    for line in cargo.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if !in_package {
            continue;
        }
        if let Some(rest) = line.strip_prefix("name") {
            let rest = rest.trim_start().strip_prefix('=')?.trim();
            return rest
                .strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'))
                .map(str::to_string);
        }
    }
    None
}

#[cfg(test)]
mod emissions_dir_tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn emissions(root: &Path, rel: &str, written: SystemTime) -> PathBuf {
        let dir = root.join("target").join(rel).join("out/portaki-emissions");
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("module-x.json");
        fs::write(&file, "{}").unwrap();
        fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(written)
            .unwrap();
        dir
    }

    fn module(name: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.4.1\"\n\n[dependencies]\nname = \"not-this\"\n"),
        )
        .unwrap();
        root
    }

    /// The case that shipped: a July release tree sorted after today's debug tree by path.
    #[test]
    fn the_freshest_tree_wins_over_the_last_by_path() {
        let root = module("ical-sync");
        let july = SystemTime::now() - Duration::from_secs(45 * 24 * 3600);
        emissions(
            root.path(),
            "wasm32-unknown-unknown/release/build/ical-sync-58e578d3c53c15cd",
            july,
        );
        let today = emissions(
            root.path(),
            "wasm32-unknown-unknown/debug/build/ical-sync-635b988b4e8d0e3c",
            SystemTime::now(),
        );

        assert_eq!(find_emissions_dir(root.path()), Some(today));
    }

    /// A shared `target/` holds other members' trees — as fresh, and wrong.
    #[test]
    fn another_crate_s_tree_is_ignored_even_when_fresher() {
        let root = module("ical-sync");
        let mine = emissions(
            root.path(),
            "wasm32-unknown-unknown/release/build/ical-sync-447cb326d508cae4",
            SystemTime::now() - Duration::from_secs(60),
        );
        emissions(
            root.path(),
            "wasm32-unknown-unknown/release/build/weather-0123abcd",
            SystemTime::now(),
        );
        emissions(
            root.path(),
            "wasm32-unknown-unknown/release/build/ical-00ff00ff",
            SystemTime::now(),
        );

        assert_eq!(find_emissions_dir(root.path()), Some(mine));
    }

    /// Cargo moved from `build/<crate>-<hash>` to `build/<crate>/<hash>`: a `target/` that saw
    /// both holds a leftover of the other one, whichever version built last.
    #[test]
    fn both_cargo_layouts_are_read_and_the_stale_one_is_ignored() {
        let flat = "wasm32-unknown-unknown/release/build/ical-sync-447cb326d508cae4";
        let nested = "wasm32-unknown-unknown/release/build/ical-sync/549b73a2972e1799";
        for (latest, leftover) in [(nested, flat), (flat, nested)] {
            let root = module("ical-sync");
            let now = SystemTime::now();
            let mine = emissions(root.path(), latest, now - Duration::from_secs(60));
            assert_eq!(find_emissions_dir(root.path()), Some(mine.clone()));

            emissions(root.path(), leftover, now - Duration::from_secs(3600));
            // Another member of the workspace, fresher.
            emissions(
                root.path(),
                "wasm32-unknown-unknown/release/build/weather/0123abcd",
                now,
            );
            assert_eq!(find_emissions_dir(root.path()), Some(mine));
        }
    }

    #[test]
    fn without_a_readable_crate_name_the_freshest_tree_still_wins() {
        let root = tempfile::tempdir().unwrap();
        emissions(
            root.path(),
            "debug/build/a-01",
            SystemTime::now() - Duration::from_secs(600),
        );
        let fresh = emissions(root.path(), "debug/build/b-02", SystemTime::now());

        assert_eq!(find_emissions_dir(root.path()), Some(fresh));
    }

    #[test]
    fn the_package_name_is_read_from_its_own_section() {
        assert_eq!(
            package_name("[dependencies]\nname = \"no\"\n[package]\nname = \"ical-sync\"\n")
                .as_deref(),
            Some("ical-sync")
        );
        assert_eq!(package_name("[package]\nname.workspace = true\n"), None);
    }
}

#[cfg(test)]
mod collect_tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn write(dir: &Path, name: &str, json: &str, written: SystemTime) {
        let file = dir.join(name);
        fs::write(&file, json).unwrap();
        fs::File::options()
            .write(true)
            .open(&file)
            .unwrap()
            .set_modified(written)
            .unwrap();
    }

    /// The checklist case: `#[nav]` re-keyed, the old fragment left behind listed "Tâches" twice.
    #[test]
    fn a_fragment_from_an_earlier_compilation_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now();
        write(
            dir.path(),
            "nav-tasks_workspace-timeline-task.json",
            r#"{"kind":"nav","build":"1-10"}"#,
            now - Duration::from_secs(3600),
        );
        write(
            dir.path(),
            "module-checklist.json",
            r#"{"kind":"module","build":"2-20"}"#,
            now - Duration::from_secs(1),
        );
        write(
            dir.path(),
            "nav-tasks_HostPlacement__WorkspaceTimelineTask.json",
            r#"{"kind":"nav","build":"2-20"}"#,
            now,
        );

        let kinds: Vec<String> = collect_emissions(dir.path())
            .unwrap()
            .into_iter()
            .map(|emission| emission.kind)
            .collect();

        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert_eq!(kinds.iter().filter(|kind| *kind == "nav").count(), 1);
    }

    #[test]
    fn fragments_without_a_build_id_are_all_kept() {
        let dir = tempfile::tempdir().unwrap();
        let now = SystemTime::now();
        write(dir.path(), "module-x.json", r#"{"kind":"module"}"#, now);
        write(
            dir.path(),
            "query-y.json",
            r#"{"kind":"query"}"#,
            now - Duration::from_secs(60),
        );

        assert_eq!(collect_emissions(dir.path()).unwrap().len(), 2);
    }
}

#[cfg(test)]
mod params_tests {
    use super::*;
    use serde_json::json;

    fn emission(value: Value) -> EmissionFile {
        serde_json::from_value(value).unwrap()
    }

    /// What `#[params]` on ical-sync's argument types would emit.
    fn ical_sync() -> Vec<EmissionFile> {
        vec![
            emission(json!({
                "kind": "params",
                "name": "UpdateConfigArgs",
                "fields": [
                    { "name": "calendars", "type": "array",
                      "items": { "type": "ref", "ref": "CalendarInput" }, "required": false },
                    { "name": "ical_url_primary", "type": "string", "required": false }
                ]
            })),
            emission(json!({
                "kind": "params",
                "name": "CalendarInput",
                "fields": [
                    { "name": "url", "type": "string", "required": true },
                    { "name": "format", "type": "ref", "ref": "CalendarFormat", "required": false }
                ]
            })),
            emission(
                json!({ "kind": "params", "name": "CalendarFormat", "enum": ["ical", "json"] }),
            ),
            emission(json!({ "kind": "params", "name": "Unrelated", "fields": [] })),
        ]
    }

    #[test]
    fn an_operation_carries_its_fields_and_the_types_they_name() {
        let shapes = param_shapes(&ical_sync());

        let params = resolve_params("UpdateConfigArgs", &shapes).unwrap();

        assert_eq!(params.shape.fields.len(), 2);
        assert_eq!(
            params.defs.keys().collect::<Vec<_>>(),
            vec!["CalendarFormat", "CalendarInput"],
            "nested types resolve transitively, unrelated ones stay out"
        );
        assert_eq!(params.defs["CalendarFormat"].values, vec!["ical", "json"]);
    }

    /// The manifest says which type to annotate rather than inventing a shape.
    #[test]
    fn an_undescribed_type_has_no_params() {
        assert_eq!(
            resolve_params("StayArgs", &param_shapes(&ical_sync())),
            None
        );
    }

    #[test]
    fn empty_args_needs_no_emission() {
        assert_eq!(
            resolve_params("EmptyArgs", &BTreeMap::new()),
            Some(OperationParams::default())
        );
    }

    /// The wire shape the sandbox reads — flat, with `defs` beside the fields.
    #[test]
    fn params_serialise_flat() {
        let params = resolve_params("CalendarInput", &param_shapes(&ical_sync())).unwrap();

        assert_eq!(
            serde_json::to_value(&params).unwrap(),
            json!({
                "fields": [
                    { "name": "url", "type": "string", "required": true },
                    { "name": "format", "type": "ref", "ref": "CalendarFormat", "required": false }
                ],
                "defs": { "CalendarFormat": { "enum": ["ical", "json"] } }
            })
        );
    }

    /// A self-referencing type must not loop.
    #[test]
    fn a_recursive_type_resolves_once() {
        let shapes = param_shapes(&[emission(json!({
            "kind": "params",
            "name": "Node",
            "fields": [{ "name": "children", "type": "array",
                         "items": { "type": "ref", "ref": "Node" }, "required": false }]
        }))]);

        assert!(resolve_params("Node", &shapes).unwrap().defs.is_empty());
    }

    /// `guest` is stamped on every operation, open or not: its absence marks an older SDK.
    #[test]
    fn every_operation_carries_guest() {
        let manifest = generate_manifest(
            &[
                emission(json!({ "kind": "module", "id": "forms" })),
                emission(json!({ "kind": "query", "name": "listForStay", "fn": "list", "guest": true })),
                emission(json!({ "kind": "command", "name": "updateConfig", "fn": "update", "guest": false })),
            ],
            "fr-FR",
            &["fr-FR".to_string()],
        )
        .unwrap();
        let wire = serde_json::to_value(&manifest).unwrap();

        assert_eq!(wire["queries"][0]["guest"], json!(true));
        assert_eq!(wire["commands"][0]["guest"], json!(false));
    }

    /// `example(…)` on an operation becomes a `dispatchExamples` entry naming it.
    #[test]
    fn operation_examples_become_dispatch_examples() {
        let manifest = generate_manifest(
            &[
                emission(json!({ "kind": "module", "id": "weather" })),
                emission(
                    json!({ "kind": "query", "name": "getCurrent", "fn": "current", "guest": true,
                    "examples": [{ "label": "Paris", "input": { "city": "Paris" } }] }),
                ),
                emission(
                    json!({ "kind": "command", "name": "refresh", "fn": "refresh", "guest": false,
                    "examples": [{ "label": "Now", "input": {} }] }),
                ),
                emission(
                    json!({ "kind": "query", "name": "silent", "fn": "silent", "guest": false }),
                ),
            ],
            "fr-FR",
            &["fr-FR".to_string()],
        )
        .unwrap();
        let wire = serde_json::to_value(&manifest).unwrap();

        assert_eq!(
            wire["dispatchExamples"],
            json!([
                { "kind": "query", "name": "getCurrent", "title": "Paris", "input": { "city": "Paris" } },
                { "kind": "command", "name": "refresh", "title": "Now", "input": {} }
            ])
        );
        // The registry refuses a manifest with any `label` that is not a translation map
        // (platform contracts/manifest-translations.json, anyDepthKey).
        assert!(!serde_json::to_string(&wire).unwrap().contains("\"label\""));
    }
}

#[cfg(test)]
mod vocabulary_tests {
    use super::resolve_vocabulary;
    use serde_json::json;

    #[test]
    fn typed_arguments_become_wire_strings() {
        let mut data = json!({
            "catalog": { "placement": ["HostPlacement::PropertyStatsCard"], "icon": "IconName::Key",
                         "label_key": "nav.stats", "path": "a::b" },
            "audience": "EmailAudience::PropertyEligibleGuests",
        });
        resolve_vocabulary(&mut data).unwrap();
        assert_eq!(data["catalog"]["placement"], json!(["property-stats-card"]));
        assert_eq!(data["catalog"]["icon"], "key");
        assert_eq!(
            data["catalog"]["path"], "a::b",
            "not a typed value: left alone"
        );
        assert_eq!(data["audience"], "propertyEligibleGuests");

        let mut unknown = json!({ "icon": "IconName::Nope" });
        assert!(resolve_vocabulary(&mut unknown).is_err());
    }
}

#[cfg(test)]
mod imply_storage_tests {
    use super::*;

    fn emission(kind: &str) -> EmissionFile {
        EmissionFile {
            kind: kind.into(),
            data: serde_json::json!({ "id": "demo", "name": "Config" }),
        }
    }

    /// `#[capability(provided, …, shares = [...])]` reaches the build manifest keyed by id.
    #[test]
    fn provided_shares_are_kept_by_capability() {
        let provided = EmissionFile {
            kind: "capability".into(),
            data: serde_json::json!({
                "id": "amenities.provide",
                "provided": true,
                "shares": ["reveal_policy", "reveal_hours"]
            }),
        };
        let built = generate_manifest(
            &[emission("module"), provided],
            "fr-FR",
            &["fr-FR".to_string()],
        )
        .unwrap();
        assert_eq!(
            built.capabilities.provided,
            vec![CapabilityId::AmenitiesProvide]
        );
        assert_eq!(
            built.capabilities.shares["amenities.provide"],
            vec!["reveal_policy", "reveal_hours"]
        );
    }

    /// A capability a module names itself: the provider's path and commands, the consumer's
    /// dependency — and a typo in a platform namespace stays an error.
    #[test]
    fn module_declared_capabilities_are_offered_or_depended_on() {
        let capability = |data: serde_json::Value| EmissionFile {
            kind: "capability".into(),
            data,
        };
        let built = generate_manifest(
            &[
                emission("module"),
                capability(serde_json::json!({
                    "id": "report.issue", "provided": true,
                    "path": "provider/form", "commands": ["submit"]
                })),
                capability(serde_json::json!({ "id": "other.thing", "optional": true })),
                capability(serde_json::json!({ "id": "third.thing" })),
            ],
            "fr-FR",
            &["fr-FR".to_string()],
        )
        .unwrap();
        let caps = &built.capabilities;
        assert_eq!(caps.declared, vec!["report.issue"]);
        assert!(caps.provided.is_empty() && caps.required.is_empty() && caps.optional.is_empty());
        assert_eq!(caps.paths["report.issue"], "provider/form");
        assert_eq!(caps.commands["report.issue"], vec!["submit"]);
        assert_eq!(
            caps.depends,
            vec![
                ManifestDependency {
                    id: "other.thing".into(),
                    optional: true
                },
                ManifestDependency {
                    id: "third.thing".into(),
                    optional: false
                },
            ]
        );

        let typo = generate_manifest(
            &[
                emission("module"),
                capability(serde_json::json!({ "id": "core.storag" })),
            ],
            "fr-FR",
            &["fr-FR".to_string()],
        );
        assert!(typo.is_err());
    }

    #[test]
    fn storage_follows_what_the_code_stores() {
        let manifest =
            || generate_manifest(&[emission("module")], "fr-FR", &["fr-FR".to_string()]).unwrap();
        let required = |emissions: &[EmissionFile], features: &[&str]| {
            let mut built = manifest();
            let features: Vec<String> = features.iter().map(|f| f.to_string()).collect();
            imply_storage(&mut built, emissions, &features);
            imply_storage(&mut built, emissions, &features); // never twice
            built.capabilities.required
        };
        assert_eq!(required(&[], &["platform"]), vec![]);
        assert_eq!(required(&[], &["kv"]), vec![CapabilityId::Storage]);
        assert_eq!(required(&[], &["repo"]), vec![CapabilityId::Storage]);
        assert_eq!(
            required(&[emission("config")], &[]),
            vec![CapabilityId::Storage]
        );
    }
}
