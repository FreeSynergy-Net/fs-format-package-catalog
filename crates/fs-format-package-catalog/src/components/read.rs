//! Pattern: Parser – the registry TOML read into typed values: closed keys, bounded sizes, no raw text echoed.

use super::registry::{
    ChainBound, MAX_COMPONENTS, MAX_REGISTRY_BYTES, MAX_RENDERERS, MAX_REQUIRES,
};
use super::{
    ComponentEntry, ComponentId, ComponentRegistry, ComponentVersion, RegistryError, Renderer,
};

fn only_keys(table: &toml::Table, known: &[&str], name: &'static str) -> Result<(), RegistryError> {
    if table.keys().any(|key| !known.contains(&key.as_str())) {
        return Err(RegistryError::UnknownKey { table: name });
    }
    Ok(())
}

fn text<'a>(table: &'a toml::Table, key: &'static str) -> Result<Option<&'a str>, RegistryError> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::String(value)) => Ok(Some(value)),
        Some(_) => Err(RegistryError::BadValue { key }),
    }
}

fn renderer_list(table: &toml::Table, key: &'static str) -> Result<Vec<Renderer>, RegistryError> {
    let Some(toml::Value::Array(items)) = table.get(key) else {
        return Err(if table.contains_key(key) {
            RegistryError::BadValue { key }
        } else {
            RegistryError::Missing { key }
        });
    };
    if items.len() > MAX_RENDERERS {
        return Err(RegistryError::TooMany { what: "renderers" });
    }
    let mut out: Vec<Renderer> = Vec::new();
    for item in items {
        let word = item.as_str().and_then(Renderer::new);
        let word = word.ok_or(RegistryError::BadValue { key })?;
        if out.contains(&word) {
            return Err(RegistryError::DoubledRenderer);
        }
        out.push(word);
    }
    Ok(out)
}

fn requires_list(table: &toml::Table) -> Result<Vec<ComponentId>, RegistryError> {
    let key = "requires";
    let items = match table.get(key) {
        None => return Ok(Vec::new()),
        Some(toml::Value::Array(items)) => items,
        Some(_) => return Err(RegistryError::BadValue { key }),
    };
    if items.len() > MAX_REQUIRES {
        return Err(RegistryError::TooMany { what: "requires" });
    }
    let mut out: Vec<ComponentId> = Vec::new();
    for item in items {
        let parent = item.as_str().and_then(ComponentId::new);
        let parent = parent.ok_or(RegistryError::BadValue { key })?;
        if out.contains(&parent) {
            return Err(RegistryError::BadValue { key });
        }
        out.push(parent);
    }
    Ok(out)
}

fn entry(table: &toml::Table) -> Result<ComponentEntry, RegistryError> {
    only_keys(
        table,
        &[
            "id",
            "contract_version",
            "renderers",
            "fallback",
            "provisional",
            "requires",
        ],
        "components",
    )?;
    let id = text(table, "id")?.ok_or(RegistryError::Missing { key: "id" })?;
    let version = text(table, "contract_version")?.ok_or(RegistryError::Missing {
        key: "contract_version",
    })?;
    let fallback = match text(table, "fallback")? {
        None => None,
        Some(word) => {
            Some(ComponentId::new(word).ok_or(RegistryError::BadValue { key: "fallback" })?)
        }
    };
    let provisional = match table.get("provisional") {
        None => false,
        Some(toml::Value::Boolean(flag)) => *flag,
        Some(_) => return Err(RegistryError::BadValue { key: "provisional" }),
    };
    Ok(ComponentEntry {
        id: ComponentId::new(id).ok_or(RegistryError::BadValue { key: "id" })?,
        contract_version: ComponentVersion::parse(version).ok_or(RegistryError::BadValue {
            key: "contract_version",
        })?,
        renderers: renderer_list(table, "renderers")?,
        fallback,
        provisional,
        requires: requires_list(table)?,
    })
}

fn bound(table: &toml::Table) -> Result<ChainBound, RegistryError> {
    let Some(toml::Value::Table(bounds)) = table.get("bounds") else {
        return Err(RegistryError::Missing { key: "bounds" });
    };
    only_keys(bounds, &["max_fallback_chain"], "bounds")?;
    let key = "max_fallback_chain";
    let Some(toml::Value::Integer(steps)) = bounds.get(key) else {
        return Err(RegistryError::Missing { key });
    };
    let steps = usize::try_from(*steps).map_err(|_| RegistryError::BadValue { key })?;
    ChainBound::new(steps).ok_or(RegistryError::BoundAboveCeiling)
}

pub(super) fn read_registry(input: &str) -> Result<ComponentRegistry, RegistryError> {
    if input.len() > MAX_REGISTRY_BYTES {
        return Err(RegistryError::TooBig);
    }
    let table: toml::Table = input.parse().map_err(|_| RegistryError::NotToml)?;
    only_keys(&table, &["renderers", "bounds", "components"], "top")?;
    let renderers = renderer_list(&table, "renderers")?;
    let bound = bound(&table)?;
    let rows = match table.get("components") {
        None => &Vec::new(),
        Some(toml::Value::Array(rows)) => rows,
        Some(_) => return Err(RegistryError::BadValue { key: "components" }),
    };
    if rows.len() > MAX_COMPONENTS {
        return Err(RegistryError::TooMany { what: "components" });
    }
    let mut entries: Vec<ComponentEntry> = Vec::new();
    for row in rows {
        let toml::Value::Table(row) = row else {
            return Err(RegistryError::BadValue { key: "components" });
        };
        let one = entry(row)?;
        if entries.iter().any(|seen| seen.id == one.id) {
            return Err(RegistryError::DuplicateId);
        }
        entries.push(one);
    }
    ComponentRegistry::from_parts(renderers, bound, entries)
}
