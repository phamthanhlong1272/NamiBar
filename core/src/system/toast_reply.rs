//! What a Windows toast lets the user do besides reading it: answer in a text box, or open the app
//! at the right place. Only facts are taken from the toast's XML; sending is the app's work.

use crate::app_notify::{clean_text, extract_xml_attr, find_tag_icase};

/// Longest answer that can be typed.
pub const MAX_REPLY: usize = 500;

/// A text box in a toast, with the button that sends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// Key under which the app expects the text.
    pub input: String,
    /// Words shown in the empty box.
    pub hint: String,
    /// What the button passes back to the app. Never shown or logged.
    pub args: String,
}

/// Attributes of every `<name …>` element, in order. A `>` inside quotes does not end a tag.
fn elements<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = find_tag_icase(xml, &open, from) {
        let start = at + open.len();
        from = start;
        let rest = &xml[start..];
        if !rest.starts_with(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/') {
            continue;
        }
        let mut quote = None;
        let end = rest.bytes().position(|b| {
            match quote {
                Some(q) if q == b => quote = None,
                None if b == b'"' || b == b'\'' => quote = Some(b),
                None => return b == b'>',
                _ => {}
            }
            false
        });
        let Some(end) = end else { break };
        out.push(rest[..end].trim_end_matches('/'));
        from = start + end;
    }
    out
}

/// Foreground (the default) and background buttons go to the app itself. "protocol" opens a link
/// and "system" is snooze or dismiss: neither carries text.
fn goes_to_app(attrs: &str) -> bool {
    extract_xml_attr(attrs, "activationtype").is_none_or(|t| t.eq_ignore_ascii_case("foreground") || t.eq_ignore_ascii_case("background"))
}

/// The text box to answer in. `None` when there is none, or when it is unclear which button sends it.
pub fn reply(xml: &str) -> Option<Reply> {
    let boxes: Vec<&str> = elements(xml, "input")
        .into_iter()
        .filter(|a| extract_xml_attr(a, "type").is_some_and(|t| t.eq_ignore_ascii_case("text")))
        .collect();
    let buttons: Vec<&str> = elements(xml, "action").into_iter().filter(|a| goes_to_app(a)).collect();
    let id_of = |a: &str| extract_xml_attr(a, "id").filter(|id| !id.is_empty());
    let paired = boxes.iter().find_map(|b| {
        let id = id_of(b)?;
        let button = buttons.iter().find(|a| extract_xml_attr(a, "hint-inputid").as_ref() == Some(&id))?;
        Some((*b, *button))
    });
    let (field, button) = match (paired, boxes.as_slice(), buttons.as_slice()) {
        (Some(p), ..) => p,
        (None, [b], [a]) => (*b, *a),
        _ => return None,
    };
    Some(Reply {
        input: id_of(field)?,
        hint: clean_text(&extract_xml_attr(field, "placeholdercontent").unwrap_or_default(), 60),
        args: extract_xml_attr(button, "arguments")?,
    })
}

/// What a click on the toast itself passes to the app.
pub fn launch(xml: &str) -> Option<String> {
    let toast = elements(xml, "toast").into_iter().next()?;
    if !goes_to_app(toast) {
        return None;
    }
    extract_xml_attr(toast, "launch").filter(|l| !l.is_empty())
}

/// The class that takes toast clicks for application `app` of a package, from its manifest.
pub fn manifest_activator(manifest: &str, app: &str) -> Option<String> {
    let mut from = 0;
    while let Some(at) = find_tag_icase(manifest, "<Application ", from) {
        let end = find_tag_icase(manifest, "</Application>", at).unwrap_or(manifest.len());
        let part = &manifest[at..end];
        let head = elements(part, "Application").into_iter().next()?;
        if extract_xml_attr(head, "id").is_some_and(|id| id.eq_ignore_ascii_case(app)) {
            let at = find_tag_icase(part, "ToastActivatorCLSID", 0)?;
            return extract_xml_attr(part[at..].split('>').next()?, "toastactivatorclsid").filter(|id| !id.is_empty());
        }
        from = end;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAT: &str = r#"<toast launch="open&amp;chat=7" activationType="foreground"><visual><binding template="ToastGeneric"><text>Lan</text><text>Chiều họp nhé?</text></binding></visual>
<actions><input id="when" type="selection" defaultInput="5"/><input id="box" type="text" placeHolderContent="Nhập > trả lời"/>
<action content="Like" arguments="like=1" activationType="background"/>
<action content="Send" arguments="reply&amp;to=7" activationType="background" hint-inputId="box"/>
<action content="Dismiss" arguments="dismiss" activationType="system"/></actions></toast>"#;

    #[test]
    fn the_box_goes_with_the_button_that_names_it() {
        assert_eq!(
            reply(CHAT),
            Some(Reply {
                input: "box".into(),
                hint: "Nhập > trả lời".into(),
                args: "reply&to=7".into(),
            })
        );
        assert_eq!(launch(CHAT).as_deref(), Some("open&chat=7"));
    }

    #[test]
    fn one_box_and_one_button_belong_together_but_two_buttons_are_a_guess() {
        let one = r#"<toast><actions><input id='t' type='text'/><action content='Gửi' arguments='r'/><action activationType="system" arguments="snooze" content=""/></actions></toast>"#;
        assert_eq!(reply(one).unwrap().args, "r");
        assert_eq!(launch(one), None);
        let two = r#"<toast><actions><input id="t" type="text"/><action content="Like" arguments="a"/><action content="Send" arguments="b"/></actions></toast>"#;
        assert_eq!(reply(two), None);
    }

    #[test]
    fn links_and_plain_toasts_take_no_answer() {
        let link = r#"<toast activationType="protocol" launch="https://a.vn"><actions><input id="t" type="text"/><action content="Open" activationType="protocol" arguments="https://a.vn"/></actions></toast>"#;
        assert_eq!((reply(link), launch(link)), (None, None));
        assert_eq!(reply("<toast><visual/></toast>"), None);
        assert_eq!(reply("<toast><actions><input id=\"t\" type=\"text"), None);
    }

    #[test]
    fn the_manifest_names_the_class_of_each_application() {
        let m = r#"<Package><Applications><Application Id="Tool" Executable="t.exe"></Application>
<Application Id="App" Executable="a.exe"><Extensions><desktop:Extension Category="windows.toastNotificationActivation">
<desktop:ToastNotificationActivation ToastActivatorCLSID="1a2b" /></desktop:Extension></Extensions></Application></Applications></Package>"#;
        assert_eq!(manifest_activator(m, "App").as_deref(), Some("1a2b"));
        assert_eq!(manifest_activator(m, "Tool"), None);
        assert_eq!(manifest_activator(m, "Other"), None);
    }
}
