//! Pattern: Builder – the schema 3 backend values of an offer back to the custom keys the reader takes them from, in one fixed
//! order after the other custom values: `fs:backends`, `fs:platforms.<backend>` (in the order of the backends), the wasm
//! part, the remote part.

use crate::backend::Backend;
use crate::error::Field;
use crate::head::Schema;
use crate::offer::SoftwareOffer;
use crate::write::{WriteError, WriteRefusal};
use crate::write_offer::refuse;

pub(crate) fn backend_values(
    schema: Schema,
    index: usize,
    offer: &SoftwareOffer,
) -> Result<Vec<(String, String)>, WriteError> {
    let Some(found) = &offer.backends else {
        return Ok(Vec::new());
    };
    let bad = |reason| refuse(index, offer, Field::Backends, reason);
    if schema < Schema::Three {
        return Err(bad(WriteRefusal::NotInThisSchema));
    }
    let has = |backend| found.order().any(|b| b == backend);
    let part_fits = has(Backend::Wasm) == found.wasm.is_some()
        && has(Backend::Remote) == found.remote.is_some();
    if found.entries.is_empty() || !part_fits {
        return Err(bad(WriteRefusal::BackendsNotWritable));
    }
    let words: Vec<&str> = found.order().map(Backend::word).collect();
    let mut out = vec![("fs:backends".to_owned(), words.join(", "))];
    for entry in &found.entries {
        if !entry.platforms.is_empty() {
            out.push((
                format!("fs:platforms.{}", entry.backend.word()),
                entry.platforms.join(", "),
            ));
        }
    }
    if let Some(wasm) = &found.wasm {
        out.push(("fs:wasm-digest".to_owned(), wasm.digest.to_hex()));
        out.push(("fs:wasm-contract".to_owned(), wasm.contract.to_string()));
    }
    if let Some(remote) = &found.remote {
        out.push(("fs:remote-contract".to_owned(), remote.contract.to_string()));
        out.push((
            "fs:remote-needs-server".to_owned(),
            remote.needs_server.to_string(),
        ));
    }
    Ok(out)
}
