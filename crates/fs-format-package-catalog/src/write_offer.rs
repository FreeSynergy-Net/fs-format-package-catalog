//! Pattern: Builder – one offer as the `Component` of `fs-format-appstream`: the typed parts back to the elements the reader
//! takes them from. Descriptions are plain in the value and go out as one `<p>` per language.

use fs_format_appstream::{
    Compare as Written, Component, ComponentKind, Custom, Described, DescriptionBlock, Icon, Image,
    Provided, ProvidedKind, Relation, RelationItem, RelationKind, Screenshot, Translated, Url,
};

use crate::error::{Field, Place};
use crate::head::Schema;
use crate::limits::CatalogLimits;
use crate::offer::SoftwareOffer;
use crate::offer_parts::OfferKind;
use crate::requires::{Compare, Requires};
use crate::screenshot::OfferScreenshot;
use crate::texts::Texts;
use crate::write::{WriteError, WriteRefusal};
use crate::write_backends::backend_values;
use crate::write_release::release;

pub(crate) fn refuse(
    index: usize,
    offer: &SoftwareOffer,
    field: Field,
    reason: WriteRefusal,
) -> WriteError {
    WriteError::Refused {
        place: Place::offer(index, offer.id.as_str(), field),
        reason,
    }
}

/// The text of a plain value as the markup of a description: one paragraph, `&`, `<` and `>` escaped.
pub(crate) fn paragraph(text: &str) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!("<p>{escaped}</p>")
}

fn translated(texts: &Texts) -> Translated {
    let mut out = Translated::new();
    out.texts = texts.entries().to_vec();
    out
}

fn markup(texts: &Texts) -> Translated {
    let mut out = Translated::new();
    out.texts = texts
        .entries()
        .iter()
        .map(|(language, text)| (language.clone(), paragraph(text)))
        .collect();
    out
}

pub(crate) fn markup_of(texts: &Texts) -> Translated {
    markup(texts)
}

/// The paragraph blocks the reader derives from the one `<p>` of each description (nothing for an empty text).
fn blocks(texts: &Texts) -> Described {
    let mut out = Described::new();
    out.texts = texts
        .entries()
        .iter()
        .map(|(language, text)| {
            let blocks = if text.is_empty() {
                Vec::new()
            } else {
                vec![DescriptionBlock::Paragraph(text.clone())]
            };
            (language.clone(), blocks)
        })
        .collect();
    out
}

/// One screenshot with its source image; only the first one is the default.
fn screenshot(at: usize, shot: &OfferScreenshot) -> Screenshot {
    let mut image = Image::new(&shot.url);
    image.kind = Some("source".to_owned());
    image.fs_sha256 = Some(shot.sha256.to_hex());
    image.fs_license = Some(shot.license.clone());
    image.fs_source = Some(shot.source.clone());
    let mut out = Screenshot::new();
    out.default = at == 0;
    out.images.push(image);
    out.caption = translated(&shot.captions);
    out
}

fn component_kind(kind: &OfferKind) -> Option<ComponentKind> {
    Some(match kind {
        OfferKind::Program | OfferKind::Frontend => ComponentKind::DesktopApplication,
        OfferKind::Component => ComponentKind::Addon,
        OfferKind::Server => ComponentKind::Service,
        OfferKind::Theme => ComponentKind::Other("theme".into()),
        OfferKind::IconTheme => ComponentKind::Other("icon-theme".into()),
        OfferKind::Format => ComponentKind::Other("format".into()),
        OfferKind::Other(word) => ComponentKind::Other(word.clone()),
        OfferKind::Unreadable => return None,
    })
}

fn compare(bound: Compare) -> Written {
    match bound {
        Compare::Eq => Written::Eq,
        Compare::Ne => Written::Ne,
        Compare::Lt => Written::Lt,
        Compare::Gt => Written::Gt,
        Compare::Le => Written::Le,
        Compare::Ge => Written::Ge,
    }
}

fn relation(requires: &Requires) -> Option<Relation> {
    let Requires::Listed(items) = requires else {
        return None;
    };
    if items.is_empty() {
        return None;
    }
    let mut out = Relation::new(RelationKind::Requires);
    for item in items {
        let mut written = RelationItem::new("id", item.id.as_str());
        if let Some((bound, version)) = &item.version {
            written.version = Some(version.clone());
            written.compare = Some(compare(*bound));
        }
        out.items.push(written);
    }
    Some(out)
}

pub(crate) fn component(
    schema: Schema,
    index: usize,
    offer: &SoftwareOffer,
    limits: &CatalogLimits,
) -> Result<Component, WriteError> {
    let refuse = |field, reason| refuse(index, offer, field, reason);
    if offer.requires == Requires::NotCarried {
        return Err(refuse(
            Field::Requires,
            WriteRefusal::RequirementsNotCarried,
        ));
    }
    let Some(kind) = component_kind(&offer.kind) else {
        return Err(refuse(Field::Custom, WriteRefusal::UnreadableKind));
    };
    let from_file = offer
        .custom_value("fs:kind")
        .map_or(OfferKind::Program, |word| OfferKind::from_word(word.trim()));
    if from_file != offer.kind {
        return Err(refuse(Field::Custom, WriteRefusal::KindDisagrees));
    }
    if offer.title.is_blank() || offer.summary.is_blank() {
        return Err(refuse(Field::Title, WriteRefusal::BlankTitleOrSummary));
    }
    if !offer.replaces.is_empty() {
        return Err(refuse(Field::Replaces, WriteRefusal::ReplacesNotWritten));
    }
    let mut out = Component::new(offer.id.as_str(), kind);
    out.name = translated(&offer.title);
    out.summary = translated(&offer.summary);
    out.description = markup(&offer.description);
    out.description_blocks = blocks(&offer.description);
    out.project_license.clone_from(&offer.license);
    if let Some(homepage) = &offer.homepage {
        out.urls.push(Url::new("homepage", homepage));
    }
    if let Some(icon) = &offer.icon {
        let mut written = Icon::new("remote", &icon.url);
        written.fs_sha256 = Some(icon.sha256.to_hex());
        out.icons.push(written);
    }
    for (at, shot) in offer.screenshots.iter().enumerate() {
        out.screenshots.push(screenshot(at, shot));
    }
    for found in &offer.releases {
        out.releases
            .push(release(schema, index, offer, found, limits)?);
    }
    out.media_types.clone_from(&offer.media_types);
    out.provides = offer
        .media_types
        .iter()
        .map(|media_type| Provided::new(ProvidedKind::MediaType, media_type))
        .collect();
    out.relations.extend(relation(&offer.requires));
    let mut custom = Custom::new();
    custom.values.clone_from(&offer.custom);
    custom.values.extend(backend_values(schema, index, offer)?);
    out.custom = custom;
    Ok(out)
}
