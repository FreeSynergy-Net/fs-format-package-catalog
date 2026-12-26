//! Pattern: Parser – the schema 3 values of an offer from its `<custom>` keys: `fs:backends` (ordered list), `fs:platforms.<backend>`,
//! `fs:wasm-digest`, `fs:wasm-contract`, `fs:remote-contract`, `fs:remote-needs-server`. A schema 1 or 2 file that carries one
//! refuses the whole catalog (fail closed). In a schema 3 file, a package whose values do not read is LEFT OUT whole with a
//! reason, never guessed: an unknown backend word, a bad part, a derived flag written by the publisher.

use std::collections::BTreeSet;

use fs_format_appstream::Custom;

use crate::backend::{
    Backend, BackendEntry, Backends, ContractVersion, MAX_PLATFORM_NAMES, RemotePart, WasmPart,
};
use crate::error::{Field, ParseError};
use crate::head::Schema;
use crate::ids::is_word;
use crate::left_out::LeftOutReason;
use crate::scope::Scope;
use crate::sha256::Sha256;

const LIST: &str = "fs:backends";
const PLATFORMS: &str = "fs:platforms.";
const WASM_DIGEST: &str = "fs:wasm-digest";
const WASM_CONTRACT: &str = "fs:wasm-contract";
const REMOTE_CONTRACT: &str = "fs:remote-contract";
const REMOTE_SERVER: &str = "fs:remote-needs-server";
/// Derived, never stored: a publisher cannot declare them.
const DERIVED: [&str; 3] = ["fs:needs-native", "fs:platform-ready", "fs:ios-ready"];

/// A key that belongs to the schema 3 values (and so is not an ordinary custom value).
pub(crate) fn is_schema3_key(key: &str) -> bool {
    key == LIST
        || key.starts_with(PLATFORMS)
        || [WASM_DIGEST, WASM_CONTRACT, REMOTE_CONTRACT, REMOTE_SERVER].contains(&key)
}

/// A key of a derived flag (`fs:needs-native` ... or one below it): computed by the consumer, never declared.
pub(crate) fn is_derived_key(key: &str) -> bool {
    DERIVED
        .iter()
        .any(|d| key == *d || key.starts_with(&format!("{d}.")))
}

/// What the keys of one offer say.
pub(crate) enum Found {
    /// No schema 3 value.
    Absent,
    /// Read.
    Backends(Backends),
    /// The package is left out, with this reason.
    LeftOut(LeftOutReason),
}

fn items(list: &str) -> Vec<&str> {
    list.split(',')
        .map(str::trim)
        .filter(|i| !i.is_empty())
        .collect()
}

/// A list of platform names: plain words, at most [`MAX_PLATFORM_NAMES`], each once. The one rule of the reader and of
/// [`BackendEntry::new`](crate::BackendEntry::new).
pub(crate) fn names_fit<S: AsRef<str>>(list: &[S]) -> bool {
    let distinct: BTreeSet<&str> = list.iter().map(AsRef::as_ref).collect();
    list.len() <= MAX_PLATFORM_NAMES
        && distinct.len() == list.len()
        && list.iter().all(|w| is_word(w.as_ref()))
}

fn names(value: &str) -> Option<Vec<String>> {
    let list = items(value);
    (!list.is_empty() && names_fit(&list)).then(|| list.into_iter().map(str::to_owned).collect())
}

/// The shape of the whole list of backends: at least one, each once, the wasm part there exactly when `wasm` is declared and
/// the remote part exactly when `remote` is. The one rule of the reader and of [`Backends::new`](crate::Backends::new).
pub(crate) fn backends_fit(entries: &[BackendEntry], wasm: bool, remote: bool) -> bool {
    let has = |backend| entries.iter().any(|e| e.backend == backend);
    let distinct: BTreeSet<Backend> = entries.iter().map(|e| e.backend).collect();
    !entries.is_empty()
        && distinct.len() == entries.len()
        && has(Backend::Wasm) == wasm
        && has(Backend::Remote) == remote
}

pub(crate) fn read(scope: &Scope<'_>, custom: &Custom) -> Result<Found, ParseError> {
    let schema3 = custom.values.iter().any(|(key, _)| is_schema3_key(key));
    if schema3 && scope.schema < Schema::Three {
        return Err(ParseError::Schema3InOlderFile {
            place: scope.place(Field::Backends),
        });
    }
    if scope.schema < Schema::Three {
        return Ok(Found::Absent);
    }
    if custom.values.iter().any(|(key, _)| is_derived_key(key)) {
        return Ok(Found::LeftOut(LeftOutReason::DerivedFlagWritten));
    }
    if !schema3 {
        return Ok(Found::Absent);
    }
    Ok(match backends(custom) {
        Ok(found) => Found::Backends(found),
        Err(reason) => Found::LeftOut(reason),
    })
}

fn backends(custom: &Custom) -> Result<Backends, LeftOutReason> {
    let refused = LeftOutReason::BackendsRefused;
    let mut seen = BTreeSet::new();
    if !custom
        .values
        .iter()
        .filter(|(k, _)| is_schema3_key(k))
        .all(|(k, _)| seen.insert(k.as_str()))
    {
        return Err(refused);
    }
    let list = custom.first(LIST).ok_or(refused)?;
    let mut entries: Vec<BackendEntry> = Vec::new();
    for word in items(list) {
        let backend = Backend::from_word(word).ok_or(LeftOutReason::UnknownBackend)?;
        if entries.iter().any(|e| e.backend == backend) {
            return Err(refused);
        }
        entries.push(BackendEntry {
            backend,
            platforms: Vec::new(),
        });
    }
    if entries.is_empty() {
        return Err(refused);
    }
    for (key, value) in &custom.values {
        let Some(word) = key.strip_prefix(PLATFORMS) else {
            continue;
        };
        let backend = Backend::from_word(word).ok_or(LeftOutReason::UnknownBackend)?;
        let entry = entries
            .iter_mut()
            .find(|e| e.backend == backend)
            .ok_or(refused)?;
        entry.platforms = names(value).ok_or(refused)?;
    }
    let declared = |backend| entries.iter().any(|e| e.backend == backend);
    let wasm = part(
        custom,
        declared(Backend::Wasm),
        [WASM_DIGEST, WASM_CONTRACT],
    )?
    .map(|[digest, contract]| {
        Some(WasmPart {
            digest: Sha256::from_hex(digest).ok()?,
            contract: ContractVersion::parse(contract)?,
        })
    })
    .map(|found| found.ok_or(refused))
    .transpose()?;
    let remote = part(
        custom,
        declared(Backend::Remote),
        [REMOTE_CONTRACT, REMOTE_SERVER],
    )?
    .map(|[contract, server]| {
        Some(RemotePart {
            contract: ContractVersion::parse(contract)?,
            needs_server: match server {
                "true" => true,
                "false" => false,
                _ => return None,
            },
        })
    })
    .map(|found| found.ok_or(refused))
    .transpose()?;
    if !backends_fit(&entries, wasm.is_some(), remote.is_some()) {
        return Err(refused);
    }
    Ok(Backends {
        entries,
        wasm,
        remote,
    })
}

/// The two values of a part: both when the backend is declared, none when it is not (one of them alone is refused).
fn part<'a>(
    custom: &'a Custom,
    declared: bool,
    keys: [&str; 2],
) -> Result<Option<[&'a str; 2]>, LeftOutReason> {
    let found = keys.map(|key| custom.first(key));
    match (declared, found) {
        (true, [Some(a), Some(b)]) => Ok(Some([a, b])),
        (false, [None, None]) => Ok(None),
        _ => Err(LeftOutReason::BackendsRefused),
    }
}
