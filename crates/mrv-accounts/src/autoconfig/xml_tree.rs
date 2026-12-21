//! A small element tree read with `quick-xml`, enough to walk a config file
//! the way Thunderbird walks its `JXON` object.

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use super::AutoconfigError;

/// One element: its local name, attributes, text and child elements.
#[derive(Debug, Default)]
pub(super) struct Element {
    pub name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Element>,
}

impl Element {
    /// The first child with this name.
    pub fn child<'a>(&'a self, name: &'a str) -> Option<&'a Element> {
        self.children(name).next()
    }

    /// Every child with this name, in document order.
    pub fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.children.iter().filter(move |child| child.name == name)
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// The text of the element, trimmed.
    pub fn text(&self) -> &str {
        self.text.trim()
    }

    /// The trimmed text of the first child with this name.
    pub fn child_text<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        self.child(name).map(Element::text)
    }
}

/// Reads `xml` into a tree and returns its root element.
pub(super) fn parse_tree(xml: &str) -> Result<Element, AutoconfigError> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<Element> = Vec::new();
    loop {
        let closed = match reader.read_event().map_err(xml_error)? {
            Event::Start(start) => {
                stack.push(element(&start)?);
                None
            }
            Event::Empty(start) => Some(element(&start)?),
            Event::End(_) => Some(stack.pop().ok_or_else(no_root)?),
            Event::Text(text) => push_text(&mut stack, &text.into_inner()),
            Event::CData(data) => push_text(&mut stack, &data.into_inner()),
            Event::GeneralRef(reference) => push_text(&mut stack, &resolve(&reference)?),
            Event::Eof => return Err(no_root()),
            _ => None,
        };
        if let Some(root) = closed.and_then(|done| attach(&mut stack, done)) {
            return Ok(root);
        }
    }
}

/// Adds a finished element to its parent, or returns it when it is the root.
fn attach(stack: &mut [Element], done: Element) -> Option<Element> {
    match stack.last_mut() {
        Some(parent) => {
            parent.children.push(done);
            None
        }
        None => Some(done),
    }
}

fn element(start: &BytesStart<'_>) -> Result<Element, AutoconfigError> {
    let name = start.local_name().as_ref().to_owned();
    let mut attrs = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(xml_error)?;
        let key = attribute.key.local_name().as_ref().to_owned();
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(xml_error)?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(Element {
        name,
        attrs,
        ..Element::default()
    })
}

fn push_text(stack: &mut [Element], text: &str) -> Option<Element> {
    if let Some(current) = stack.last_mut() {
        current.text.push_str(text);
    }
    None
}

/// `&amp;`, `&#64;` and the other references, which `quick-xml` reports apart
/// from the text around them.
fn resolve(reference: &BytesRef<'_>) -> Result<String, AutoconfigError> {
    if let Some(c) = reference.resolve_char_ref().map_err(xml_error)? {
        return Ok(c.to_string());
    }
    resolve_predefined_entity(reference)
        .map(str::to_owned)
        .ok_or_else(|| AutoconfigError::Xml(format!("unknown entity &{};", &**reference)))
}

fn xml_error(error: impl std::fmt::Display) -> AutoconfigError {
    AutoconfigError::Xml(error.to_string())
}

fn no_root() -> AutoconfigError {
    AutoconfigError::Xml("no root element".into())
}
