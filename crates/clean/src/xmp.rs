//! XMP reader, only to *show* what an XMP packet holds (cleaning drops XMP whole). Lists leaf
//! element texts and the attributes of `rdf:Description`, grouped by property name. Bounded by
//! the reader's input size and [`MAX_PROPERTIES`].

use quick_xml::Reader;
use quick_xml::events::Event;
use vestige_core::clean::{Action, Finding, Group};

use crate::push;

const MAX_PROPERTIES: usize = 300;
const MAX_DEPTH: usize = 64;

/// Adds the findings of one XMP packet.
pub(crate) fn read(xml: &[u8], location: &str, out: &mut Vec<Finding>) {
    let mut reader = Reader::from_reader(xml);
    let mut stack: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut found = 0usize;
    let mut buf = Vec::new();
    let add = |name: &str, value: &str, out: &mut Vec<Finding>, found: &mut usize| {
        let value = value.trim();
        if value.is_empty()
            || name.starts_with("xmlns")
            || name.starts_with("rdf:")
            || name.starts_with("x:")
            || *found >= MAX_PROPERTIES
        {
            return;
        }
        *found += 1;
        push(out, group_of(name), name, value, location, Action::Remove);
    };
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if stack.len() >= MAX_DEPTH {
                    break;
                }
                let name = e.name().as_ref().to_owned();
                if name == "rdf:Description" {
                    for attr in e.attributes().flatten() {
                        let key = attr.key.as_ref().to_owned();
                        let value = attr.value.to_string();
                        add(&key, &value, out, &mut found);
                    }
                }
                stack.push(name);
                text.clear();
            }
            Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_owned();
                if name == "rdf:Description" {
                    for attr in e.attributes().flatten() {
                        let key = attr.key.as_ref().to_owned();
                        let value = attr.value.to_string();
                        add(&key, &value, out, &mut found);
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if text.len() < 4096 {
                    text.push_str(&t);
                }
            }
            Ok(Event::End(_)) => {
                let Some(name) = stack.pop() else { break };
                // A list item belongs to the property above it (`dc:creator` > `rdf:Seq` > `rdf:li`).
                let property = if name == "rdf:li" {
                    stack
                        .iter()
                        .rev()
                        .find(|n| !n.starts_with("rdf:"))
                        .cloned()
                        .unwrap_or(name)
                } else {
                    name
                };
                if !text.trim().is_empty() {
                    let value = std::mem::take(&mut text);
                    add(&property, &value, out, &mut found);
                }
                text.clear();
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    if found == 0 {
        push(
            out,
            Group::Extras,
            "XMP",
            &format!("{} bytes", xml.len()),
            location,
            Action::Remove,
        );
    }
}

fn group_of(name: &str) -> Group {
    let local = name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase();
    if local.starts_with("gps")
        || [
            "city",
            "country",
            "state",
            "location",
            "sublocation",
            "countrycode",
        ]
        .contains(&local.as_str())
    {
        Group::Place
    } else if local.contains("date") || local.contains("when") {
        Group::Dates
    } else if [
        "creator",
        "rights",
        "owner",
        "author",
        "authorsposition",
        "captionwriter",
        "credit",
        "artist",
        "lastmodifiedby",
    ]
    .contains(&local.as_str())
    {
        Group::People
    } else if [
        "make",
        "model",
        "serialnumber",
        "lens",
        "lensinfo",
        "lensid",
        "lensserialnumber",
        "imageuniqueid",
    ]
    .contains(&local.as_str())
    {
        Group::Device
    } else if local.contains("tool")
        || local.contains("software")
        || local == "history"
        || local == "action"
        || local == "producer"
        || local.contains("documentid")
        || local.contains("instanceid")
    {
        Group::Software
    } else if [
        "description",
        "title",
        "subject",
        "keywords",
        "headline",
        "instructions",
        "usercomment",
        "label",
    ]
    .contains(&local.as_str())
    {
        Group::Comments
    } else {
        Group::Extras
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_elements_lists_and_attributes() {
        let xml = br#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description xmlns:exif="http://ns.adobe.com/exif/1.0/" xmlns:xmp="http://ns.adobe.com/xap/1.0/" exif:GPSLatitude="30,15.3N" xmp:CreatorTool="ExampleEdit 1.0">
<dc:creator><rdf:Seq><rdf:li>Sample Author</rdf:li></rdf:Seq></dc:creator>
<photoshop:City>Sample City</photoshop:City>
</rdf:Description></rdf:RDF></x:xmpmeta>"#;
        let mut out = Vec::new();
        read(xml, "XMP", &mut out);
        let got: Vec<(Group, &str, &str)> = out
            .iter()
            .map(|f| (f.group, f.field.as_str(), f.value.as_str()))
            .collect();
        assert!(got.contains(&(Group::Place, "exif:GPSLatitude", "30,15.3N")));
        assert!(got.contains(&(Group::Software, "xmp:CreatorTool", "ExampleEdit 1.0")));
        assert!(got.contains(&(Group::People, "dc:creator", "Sample Author")));
        assert!(got.contains(&(Group::Place, "photoshop:City", "Sample City")));
        assert!(out.iter().all(|f| f.action == Action::Remove));
    }

    #[test]
    fn garbage_does_not_panic() {
        let mut out = Vec::new();
        read(b"<a><b>unterminated", "XMP", &mut out);
        read(&[0xFF; 100], "XMP", &mut out);
        let deep = "<a>".repeat(10_000);
        read(deep.as_bytes(), "XMP", &mut out);
    }
}
