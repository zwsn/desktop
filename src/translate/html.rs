//! Safe paragraph-level HTML and native-block translation helpers.
//!
//! HTML is parsed with `scraper` + `ego_tree` and grouped into coherent logical paragraphs
//! (splitting on block elements and `<br>` boundaries while keeping inline formatting and links
//! together in one sentence). Inline `<a href="...">` links are tagged as `<a0>...</a0>` so
//! translations stay grammatically natural and links remain clickable.
//!
//! Every translated string returned by an external provider is inserted strictly as `Node::Text`
//! (never raw HTML), so `doc.html()` always HTML-escapes API output and prevents XSS.

use ego_tree::{NodeId, NodeRef};
use nimbra_core::rich::{Block, Kind, Span};
use scraper::{Html, Node};

/// Maximum number of logical segments extracted from a single email to cap latency and token usage.
pub const MAX_SEGMENTS: usize = 300;
/// Maximum total characters extracted across all segments of one email.
pub const MAX_CHARS: usize = 40_000;

/// Elements whose subtrees are never translated.
const SKIP_TAGS: &[&str] = &[
    "script", "style", "head", "title", "noscript", "svg", "math", "code", "pre", "textarea",
    "option", "select",
];

/// Block-level or layout elements that act as paragraph boundaries.
const BLOCK_TAGS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "body",
    "caption",
    "center",
    "dd",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hgroup",
    "html",
    "legend",
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "section",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "ul",
];

/// Inline boundary elements that split logical runs without being deleted or translated.
const BREAK_TAGS: &[&str] = &["br", "hr", "img", "picture", "video", "audio", "iframe"];

/// Strips invisible format/bidi/tag characters that hide prompt-injection text from humans
/// while remaining visible to language models.
pub fn clean_invisible(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !matches!(
                *c,
                '\u{00AD}'
                    | '\u{180E}'
                    | '\u{200B}'..='\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2060}'..='\u{2064}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{FEFF}'
                    | '\u{E0000}'..='\u{E007F}'
            )
        })
        .collect()
}

/// Whether `text` carries meaningful natural language worth translating (skips whitespace,
/// pure numbers/punctuation, and bare URLs or email addresses).
pub fn is_translatable(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    let has_letter = trimmed.chars().any(char::is_alphabetic);
    if !has_letter {
        return false;
    }
    // Skip single-token URLs or email addresses.
    if !trimmed.contains(char::is_whitespace) {
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("www.")
            || lower.starts_with("mailto:")
            || (trimmed.contains('@') && trimmed.contains('.'))
        {
            return false;
        }
    }
    true
}

/// Extracts translatable paragraph-level segments from an HTML email in document order.
pub fn extract_html_segments(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    collect_html_units(&doc)
        .into_iter()
        .map(|u| u.source_text)
        .collect()
}

/// Concatenates extracted text from an HTML email (or native blocks) into a sample suitable for
/// local language detection.
pub fn sample_for_detection(subject: &str, html: Option<&str>, blocks: &[Block]) -> String {
    let mut out = String::new();
    let cleaned_subject = clean_invisible(subject);
    if !cleaned_subject.trim().is_empty() {
        out.push_str(cleaned_subject.trim());
    }
    let pieces: Vec<String> = if !blocks.is_empty() {
        blocks
            .iter()
            .filter(|b| {
                b.quote == 0 && !matches!(b.kind, Kind::Code | Kind::Rule | Kind::Image { .. })
            })
            .map(|b| clean_invisible(&b.text))
            .collect()
    } else if let Some(html) = html {
        let doc = Html::parse_document(html);
        collect_html_units(&doc)
            .into_iter()
            .map(|u| u.plain_text)
            .collect()
    } else {
        Vec::new()
    };
    for piece in pieces {
        let trimmed = piece.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(trimmed);
        if out.len() >= 3000 {
            break;
        }
    }
    out
}

/// Applies translated `segments` (matching the order returned by [`extract_html_segments`])
/// back into `html`.
///
/// In translated-only mode, each logical paragraph is replaced coherently while preserving
/// original `<a>` links via `<a0>...</a0>` markers and keeping buttons/images intact.
/// In bilingual mode, each original paragraph stays completely untouched and a clean styled
/// translated block is inserted directly underneath it.
pub fn apply_html_translation(html: &str, segments: &[String], bilingual: bool) -> String {
    let mut doc = Html::parse_document(html);
    let units = collect_html_units(&doc);
    let count = units.len().min(segments.len());

    // Apply in reverse document order so mutations never disturb earlier NodeIds.
    for (unit, translated) in units.into_iter().take(count).zip(segments.iter()).rev() {
        let translated = translated.trim();
        if translated.is_empty() {
            continue;
        }
        let plain_tr = strip_link_markers(translated);
        if plain_tr.trim().is_empty() {
            continue;
        }

        if bilingual {
            if plain_tr.trim().eq_ignore_ascii_case(unit.plain_text.trim()) {
                continue;
            }
            if let Some((a_id, true)) = unit.sole_link {
                let span = make_tr_span(TrStyle::ButtonLine);
                let text_node = make_text_node(plain_tr.trim());
                if let Some(mut a_node) = doc.tree.get_mut(a_id) {
                    let mut inserted = a_node.append(span);
                    inserted.append(text_node);
                }
                continue;
            }
            let style = if unit.followed_by_br {
                TrStyle::BlockBeforeBr
            } else {
                TrStyle::Block
            };
            let span = make_tr_span(style);
            let parts = parse_translated_parts(translated, &unit.links, false);
            if let Some(mut anchor) = doc.tree.get_mut(unit.anchor_id) {
                let mut container = anchor.insert_after(span);
                for part in parts {
                    append_part(&mut container, part);
                }
            }
        } else if let Some((a_id, _)) = unit.sole_link {
            // Standalone button/link: replace only its inner text while keeping <a> styling.
            let children: Vec<NodeId> = doc
                .tree
                .get(a_id)
                .map(|n| n.children().map(|c| c.id()).collect())
                .unwrap_or_default();
            for child_id in children {
                if let Some(mut c) = doc.tree.get_mut(child_id) {
                    c.detach();
                }
            }
            if let Some(mut a_node) = doc.tree.get_mut(a_id) {
                a_node.append(make_text_node(plain_tr.trim()));
            }
        } else {
            let Some(&first_id) = unit.nodes.first() else {
                continue;
            };
            let parts = parse_translated_parts(translated, &unit.links, true);
            if let Some(mut first) = doc.tree.get_mut(first_id) {
                for part in parts {
                    insert_part_before(&mut first, part);
                }
            }
            for node_id in unit.nodes {
                if let Some(mut n) = doc.tree.get_mut(node_id) {
                    n.detach();
                }
            }
        }
    }

    doc.html()
}

/// Extracts translatable text segments from native Reader `blocks`.
pub fn extract_block_segments(blocks: &[Block]) -> Vec<String> {
    let mut out = Vec::new();
    let mut total = 0usize;
    for block in blocks {
        if matches!(block.kind, Kind::Code | Kind::Rule | Kind::Image { .. }) {
            continue;
        }
        let cleaned = clean_invisible(&block.text);
        let trimmed = cleaned.trim();
        if !is_translatable(trimmed) {
            continue;
        }
        if out.len() >= MAX_SEGMENTS || total + trimmed.len() > MAX_CHARS {
            break;
        }
        total += trimmed.len();
        out.push(trimmed.to_string());
    }
    out
}

/// Applies translated `segments` (matching [`extract_block_segments`]) to native Reader `blocks`.
pub fn apply_block_translation(
    blocks: &[Block],
    segments: &[String],
    bilingual: bool,
) -> Vec<Block> {
    let mut out = Vec::with_capacity(if bilingual {
        blocks.len() * 2
    } else {
        blocks.len()
    });
    let mut seg_idx = 0usize;
    let mut total = 0usize;

    for block in blocks {
        if matches!(block.kind, Kind::Code | Kind::Rule | Kind::Image { .. }) {
            out.push(block.clone());
            continue;
        }
        let cleaned = clean_invisible(&block.text);
        let trimmed = cleaned.trim();
        if !is_translatable(trimmed) || seg_idx >= MAX_SEGMENTS || total + trimmed.len() > MAX_CHARS
        {
            out.push(block.clone());
            continue;
        }
        total += trimmed.len();
        let translated = segments.get(seg_idx).map(|s| s.trim()).unwrap_or("");
        seg_idx += 1;

        if translated.is_empty() {
            out.push(block.clone());
            continue;
        }

        if bilingual {
            out.push(block.clone());
            if !translated.eq_ignore_ascii_case(trimmed) {
                let len = translated.len();
                out.push(Block {
                    kind: Kind::Paragraph,
                    quote: block.quote,
                    text: translated.to_string(),
                    spans: vec![Span {
                        range: 0..len,
                        bold: false,
                        italic: true,
                        code: false,
                        link: None,
                    }],
                });
            }
        } else {
            let single_link = block
                .spans
                .iter()
                .find(|s| s.link.is_some() && s.range.start == 0 && s.range.end == block.text.len())
                .and_then(|s| s.link.clone());
            let spans = match single_link {
                Some(link) => vec![Span {
                    range: 0..translated.len(),
                    bold: false,
                    italic: false,
                    code: false,
                    link: Some(link),
                }],
                None => Vec::new(),
            };
            out.push(Block {
                kind: block.kind.clone(),
                quote: block.quote,
                text: translated.to_string(),
                spans,
            });
        }
    }

    out
}

// ------------------------------------------------------------------ paragraph grouping

struct LinkTemplate {
    element: Node,
    original_text: String,
}

struct HtmlUnit {
    /// Direct child nodes belonging to this logical inline run (in document order).
    nodes: Vec<NodeId>,
    /// Last non-whitespace node in `nodes`, where bilingual translation is inserted after.
    anchor_id: NodeId,
    /// When the entire run is a single standalone `<a>` element: `(a_node_id, looks_like_button)`.
    sole_link: Option<(NodeId, bool)>,
    /// Text sent to the translation provider (may contain `<a0>...</a0>` markers for inline links).
    source_text: String,
    /// Plain text without `<aN>` markers (for language detection and no-op comparison).
    plain_text: String,
    /// Original `<a>` element templates corresponding to `<a0>`, `<a1>`, ...
    links: Vec<LinkTemplate>,
    /// Whether this run is immediately followed by a `<br>` sibling.
    followed_by_br: bool,
}

fn collect_html_units(doc: &Html) -> Vec<HtmlUnit> {
    enum Work {
        Container(NodeId),
        Run {
            nodes: Vec<NodeId>,
            followed_by_br: bool,
        },
    }

    let mut out = Vec::new();
    let mut total_chars = 0usize;
    let mut stack = vec![Work::Container(doc.tree.root().id())];

    while let Some(item) = stack.pop() {
        if out.len() >= MAX_SEGMENTS || total_chars >= MAX_CHARS {
            break;
        }
        match item {
            Work::Run {
                nodes,
                followed_by_br,
            } => {
                if let Some(unit) = build_unit(doc, nodes, followed_by_br) {
                    if total_chars + unit.source_text.len() > MAX_CHARS {
                        break;
                    }
                    total_chars += unit.source_text.len();
                    out.push(unit);
                }
            }
            Work::Container(container_id) => {
                let Some(container) = doc.tree.get(container_id) else {
                    continue;
                };
                if let Node::Element(el) = container.value()
                    && is_skip_tag(el.name())
                {
                    continue;
                }

                let mut items: Vec<Work> = Vec::new();
                let mut current_run: Vec<NodeId> = Vec::new();

                let flush = |run: &mut Vec<NodeId>, followed_by_br: bool, items: &mut Vec<Work>| {
                    if run.is_empty() {
                        return;
                    }
                    let nodes = std::mem::take(run);
                    if !followed_by_br && let Some(wrapper_id) = single_style_wrapper(doc, &nodes) {
                        items.push(Work::Container(wrapper_id));
                    } else {
                        items.push(Work::Run {
                            nodes,
                            followed_by_br,
                        });
                    }
                };

                for child in container.children() {
                    match child.value() {
                        Node::Element(el) => {
                            let tag = el.name();
                            if is_skip_tag(tag) || is_break_tag(tag) {
                                flush(&mut current_run, tag.eq_ignore_ascii_case("br"), &mut items);
                            } else if is_block_tag(tag) || contains_block_or_break(child) {
                                flush(&mut current_run, false, &mut items);
                                items.push(Work::Container(child.id()));
                            } else {
                                current_run.push(child.id());
                            }
                        }
                        Node::Text(_) => {
                            current_run.push(child.id());
                        }
                        Node::Document | Node::Fragment => {
                            flush(&mut current_run, false, &mut items);
                            items.push(Work::Container(child.id()));
                        }
                        _ => {}
                    }
                }
                flush(&mut current_run, false, &mut items);

                for work in items.into_iter().rev() {
                    stack.push(work);
                }
            }
        }
    }

    out
}

/// If `nodes` contains exactly one non-whitespace node and it is a non-`<a>` inline styling
/// wrapper (such as `<span>`, `<font>`, `<b>`, `<strong>`), returns its `NodeId` so we descend
/// inside it rather than stripping its styles.
fn single_style_wrapper(doc: &Html, nodes: &[NodeId]) -> Option<NodeId> {
    let mut found: Option<NodeId> = None;
    for &id in nodes {
        let node = doc.tree.get(id)?;
        match node.value() {
            Node::Text(t) if clean_invisible(&t.text).trim().is_empty() => continue,
            Node::Element(el) if !el.name().eq_ignore_ascii_case("a") => {
                if found.is_some() {
                    return None;
                }
                found = Some(id);
            }
            _ => return None,
        }
    }
    found
}

fn build_unit(doc: &Html, nodes: Vec<NodeId>, followed_by_br: bool) -> Option<HtmlUnit> {
    // Trim leading/trailing whitespace-only text nodes so we do not detach surrounding spacing.
    let mut start = 0usize;
    while start < nodes.len() && is_whitespace_text(doc, nodes[start]) {
        start += 1;
    }
    let mut end = nodes.len();
    while end > start && is_whitespace_text(doc, nodes[end - 1]) {
        end -= 1;
    }
    if start >= end {
        return None;
    }
    let trimmed_nodes = nodes[start..end].to_vec();
    let anchor_id = *trimmed_nodes.last()?;

    // Check whether the entire run is a single standalone <a> element (e.g. a CTA button).
    if trimmed_nodes.len() == 1
        && let Some(node) = doc.tree.get(trimmed_nodes[0])
        && let Node::Element(el) = node.value()
        && el.name().eq_ignore_ascii_case("a")
    {
        let plain = collapse_ws(&collect_plain_text(node));
        if !is_translatable(&plain) {
            return None;
        }
        let is_button = looks_like_button(el);
        return Some(HtmlUnit {
            nodes: trimmed_nodes,
            anchor_id,
            sole_link: Some((anchor_id, is_button)),
            source_text: plain.clone(),
            plain_text: plain,
            links: Vec::new(),
            followed_by_br,
        });
    }

    let mut source_raw = String::new();
    let mut plain_raw = String::new();
    let mut links = Vec::new();

    for &id in &trimmed_nodes {
        if let Some(node) = doc.tree.get(id) {
            collect_inline_text(node, &mut source_raw, &mut plain_raw, &mut links);
        }
    }

    let source_text = collapse_ws(&source_raw);
    let plain_text = collapse_ws(&plain_raw);
    if !is_translatable(&plain_text) {
        return None;
    }

    Some(HtmlUnit {
        nodes: trimmed_nodes,
        anchor_id,
        sole_link: None,
        source_text,
        plain_text,
        links,
        followed_by_br,
    })
}

fn collect_inline_text(
    root: NodeRef<'_, Node>,
    source_out: &mut String,
    plain_out: &mut String,
    links: &mut Vec<LinkTemplate>,
) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node.value() {
            Node::Text(t) => {
                let cleaned = clean_invisible(&t.text);
                source_out.push_str(&cleaned);
                plain_out.push_str(&cleaned);
            }
            Node::Element(el) => {
                if is_skip_tag(el.name()) {
                    continue;
                }
                if el.name().eq_ignore_ascii_case("a") && el.attr("href").is_some() {
                    let link_text = collapse_ws(&collect_plain_text(node));
                    if !link_text.is_empty() {
                        let idx = links.len();
                        links.push(LinkTemplate {
                            element: Node::Element(el.clone()),
                            original_text: link_text.clone(),
                        });
                        source_out.push_str(&format!("<a{idx}>{link_text}</a{idx}>"));
                        plain_out.push_str(&link_text);
                    }
                    continue;
                }
                let children: Vec<_> = node.children().collect();
                for child in children.into_iter().rev() {
                    stack.push(child);
                }
            }
            _ => {}
        }
    }
}

fn collect_plain_text(root: NodeRef<'_, Node>) -> String {
    let mut out = String::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node.value() {
            Node::Text(t) => out.push_str(&clean_invisible(&t.text)),
            Node::Element(el) if !is_skip_tag(el.name()) => {
                let children: Vec<_> = node.children().collect();
                for child in children.into_iter().rev() {
                    stack.push(child);
                }
            }
            _ => {}
        }
    }
    out
}

fn contains_block_or_break(root: NodeRef<'_, Node>) -> bool {
    let mut stack: Vec<NodeRef<'_, Node>> = root.children().collect();
    while let Some(node) = stack.pop() {
        if let Node::Element(el) = node.value() {
            let tag = el.name();
            if is_skip_tag(tag) {
                continue;
            }
            if is_block_tag(tag) || is_break_tag(tag) {
                return true;
            }
            stack.extend(node.children());
        }
    }
    false
}

fn looks_like_button(el: &scraper::node::Element) -> bool {
    let style = el.attr("style").unwrap_or("").to_ascii_lowercase();
    style.contains("background")
        || style.contains("padding")
        || style.contains("border-radius")
        || style.contains("inline-block")
}

fn is_whitespace_text(doc: &Html, id: NodeId) -> bool {
    doc.tree.get(id).is_some_and(|n| match n.value() {
        Node::Text(t) => clean_invisible(&t.text).trim().is_empty(),
        _ => false,
    })
}

fn is_skip_tag(name: &str) -> bool {
    SKIP_TAGS.iter().any(|t| t.eq_ignore_ascii_case(name))
}

fn is_block_tag(name: &str) -> bool {
    BLOCK_TAGS.iter().any(|t| t.eq_ignore_ascii_case(name))
}

fn is_break_tag(name: &str) -> bool {
    BREAK_TAGS.iter().any(|t| t.eq_ignore_ascii_case(name))
}

fn collapse_ws(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_ws = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !prev_ws && !out.is_empty() {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

// ------------------------------------------------------------------ safe link marker parsing

enum TranslatedPart {
    Text(String),
    Link(Node, String),
}

/// Parses `<aN>...</aN>` link markers inside `translated` back into text and cloned original `<a>`
/// elements. Any unknown HTML tags (such as `<script>`) remain literal text and are escaped by
/// `doc.html()`. If `append_missing_links` is true, any original link omitted by the model is
/// appended at the end so clickable links are never lost in Translated-only mode.
fn parse_translated_parts(
    translated: &str,
    links: &[LinkTemplate],
    append_missing_links: bool,
) -> Vec<TranslatedPart> {
    if links.is_empty() {
        return vec![TranslatedPart::Text(strip_link_markers(translated))];
    }

    let mut out = Vec::new();
    let mut used = vec![false; links.len()];
    let mut pos = 0usize;
    let bytes = translated.as_bytes();

    while pos < translated.len() {
        let Some(rel) = translated[pos..].find("<a") else {
            push_text(&mut out, &strip_link_markers(&translated[pos..]));
            break;
        };
        let tag_start = pos + rel;
        // Parse digits after `<a`.
        let mut cursor = tag_start + 2;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor > tag_start + 2
            && cursor < bytes.len()
            && bytes[cursor] == b'>'
            && let Ok(idx) = translated[tag_start + 2..cursor].parse::<usize>()
            && idx < links.len()
        {
            let close = format!("</a{idx}>");
            let inner_start = cursor + 1;
            if let Some(close_rel) = translated[inner_start..].find(&close) {
                if tag_start > pos {
                    push_text(&mut out, &strip_link_markers(&translated[pos..tag_start]));
                }
                let inner = strip_link_markers(&translated[inner_start..inner_start + close_rel]);
                let label = if inner.trim().is_empty() {
                    links[idx].original_text.clone()
                } else {
                    inner
                };
                used[idx] = true;
                out.push(TranslatedPart::Link(links[idx].element.clone(), label));
                pos = inner_start + close_rel + close.len();
                continue;
            }
        }
        // Not a valid matched `<aN>...</aN>`: advance past `<a` literally.
        let next = tag_start + 2;
        push_text(&mut out, &strip_link_markers(&translated[pos..next]));
        pos = next;
    }

    if append_missing_links {
        for (idx, link) in links.iter().enumerate() {
            if !used[idx] {
                push_text(&mut out, " ");
                out.push(TranslatedPart::Link(
                    link.element.clone(),
                    link.original_text.clone(),
                ));
            }
        }
    }

    out
}

fn push_text(out: &mut Vec<TranslatedPart>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(TranslatedPart::Text(prev)) = out.last_mut() {
        prev.push_str(text);
    } else {
        out.push(TranslatedPart::Text(text.to_string()));
    }
}

/// Removes any `<aN>` or `</aN>` link marker tags without touching other text or HTML payloads.
pub(crate) fn strip_link_markers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'/' {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'a' {
                j += 1;
                let digits_start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > digits_start && j < bytes.len() && bytes[j] == b'>' {
                    i = j + 1;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn append_part(parent: &mut ego_tree::NodeMut<'_, Node>, part: TranslatedPart) {
    match part {
        TranslatedPart::Text(text) => {
            parent.append(make_text_node(&text));
        }
        TranslatedPart::Link(el, label) => {
            let mut a = parent.append(el);
            a.append(make_text_node(&label));
        }
    }
}

fn insert_part_before(anchor: &mut ego_tree::NodeMut<'_, Node>, part: TranslatedPart) {
    match part {
        TranslatedPart::Text(text) => {
            anchor.insert_before(make_text_node(&text));
        }
        TranslatedPart::Link(el, label) => {
            let mut a = anchor.insert_before(el);
            a.append(make_text_node(&label));
        }
    }
}

#[derive(Clone, Copy)]
enum TrStyle {
    Block,
    BlockBeforeBr,
    ButtonLine,
}

fn make_text_node(value: &str) -> Node {
    let frag = Html::parse_fragment("x");
    let mut node = frag
        .tree
        .values()
        .find(|n| matches!(n, Node::Text(_)))
        .cloned()
        .expect("fragment always contains a text node");
    if let Node::Text(text) = &mut node {
        text.text.clear();
        text.text.push_slice(value);
    }
    node
}

fn make_tr_span(style: TrStyle) -> Node {
    let snippet = match style {
        TrStyle::Block => {
            "<span class=\"nimbra-tr\" style=\"display:block;margin:6px 0 4px 0;padding-left:10px;border-left:2px solid rgba(139,124,255,0.55);opacity:0.84;font-weight:normal;font-style:normal;line-height:1.5;\"></span>"
        }
        TrStyle::BlockBeforeBr => {
            "<span class=\"nimbra-tr\" style=\"display:block;margin:4px 0 0 0;padding-left:10px;border-left:2px solid rgba(139,124,255,0.55);opacity:0.84;font-weight:normal;font-style:normal;line-height:1.5;\"></span>"
        }
        TrStyle::ButtonLine => {
            "<span class=\"nimbra-tr\" style=\"display:block;font-size:0.86em;opacity:0.84;margin-top:2px;font-weight:normal;font-style:normal;\"></span>"
        }
    };
    let frag = Html::parse_fragment(snippet);
    frag.tree
        .values()
        .find(|n| n.as_element().is_some_and(|e| e.name() == "span"))
        .cloned()
        .expect("fragment always contains span")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_inline_links_and_splits_on_br_into_clean_paragraph_units() {
        let html = "<html><body><td>\
            An order has been processed. Please <a href=\"https://cloud.example/login\">login</a> to Console.<br>\
            Important: Please configure additional services.\
            </td></body></html>";
        let segs = extract_html_segments(html);
        assert_eq!(
            segs,
            vec![
                "An order has been processed. Please <a0>login</a0> to Console.",
                "Important: Please configure additional services.",
            ]
        );

        let tr = vec![
            "订单已处理。请<a0>登录</a0>控制台。".into(),
            "重要：请配置额外服务。".into(),
        ];

        let bilingual = apply_html_translation(html, &tr, true);
        // Original prose and link stay completely intact, with no inline parentheses.
        assert!(bilingual.contains("An order has been processed. Please <a href=\"https://cloud.example/login\">login</a> to Console."));
        assert!(!bilingual.contains("(订单已处理"));
        assert!(!bilingual.contains("(登录)"));
        // Translated blocks appear cleanly with clickable link restored.
        assert!(bilingual.contains("display:block"));
        assert!(
            bilingual
                .contains("订单已处理。请<a href=\"https://cloud.example/login\">登录</a>控制台。")
        );
        assert!(bilingual.contains("重要：请配置额外服务。"));

        let replaced = apply_html_translation(html, &tr, false);
        assert!(
            replaced
                .contains("订单已处理。请<a href=\"https://cloud.example/login\">登录</a>控制台。")
        );
        assert!(replaced.contains("重要：请配置额外服务。"));
        assert!(!replaced.contains("An order has been processed"));
    }

    #[test]
    fn extracts_and_replaces_html_text_while_skipping_script_style_and_code() {
        let html = "<html><head><title>Ignored</title><style>.a{color:red}</style></head>\
            <body><p>Hello world</p><script>alert('no')</script><pre>let x = 1;</pre>\
            <p><a href=\"https://example.com\">Read more</a></p></body></html>";
        let segs = extract_html_segments(html);
        assert_eq!(segs, vec!["Hello world", "Read more"]);

        let translated =
            apply_html_translation(html, &["你好世界".into(), "阅读更多".into()], false);
        assert!(translated.contains("<p>你好世界</p>"));
        assert!(translated.contains("<a href=\"https://example.com\">阅读更多</a>"));
        assert!(translated.contains("alert('no')"));
        assert!(translated.contains("let x = 1;"));
        assert!(translated.contains("<title>Ignored</title>"));
    }

    #[test]
    fn escapes_malicious_html_returned_by_translation_api() {
        let html = "<html><body><p>Hello</p></body></html>";
        let payload = "<script>alert(1)</script><img src=x onerror=alert(2)>";
        let translated = apply_html_translation(html, &[payload.into()], false);
        assert!(!translated.contains("<script>alert(1)</script>"));
        assert!(translated.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

        let bilingual = apply_html_translation(html, &[payload.into()], true);
        assert!(!bilingual.contains("<script>alert(1)</script>"));
        assert!(bilingual.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(bilingual.contains("Hello"));
        assert!(bilingual.contains("nimbra-tr"));
    }

    #[test]
    fn preserves_link_even_if_model_drops_marker_in_translated_only_mode() {
        let html =
            "<html><body><p>Please <a href=\"https://x.test\">login</a> now.</p></body></html>";
        let segs = extract_html_segments(html);
        assert_eq!(segs, vec!["Please <a0>login</a0> now."]);

        let out = apply_html_translation(html, &["请立即登录。".into()], false);
        assert!(out.contains("请立即登录。"));
        assert!(out.contains("<a href=\"https://x.test\">login</a>"));
    }

    #[test]
    fn translates_native_reader_blocks_in_both_modes() {
        let blocks = vec![
            Block {
                kind: Kind::Paragraph,
                quote: 0,
                text: "Hello team".into(),
                spans: Vec::new(),
            },
            Block {
                kind: Kind::Code,
                quote: 0,
                text: "cargo test".into(),
                spans: Vec::new(),
            },
        ];
        let segs = extract_block_segments(&blocks);
        assert_eq!(segs, vec!["Hello team"]);

        let replaced = apply_block_translation(&blocks, &["你好团队".into()], false);
        assert_eq!(replaced.len(), 2);
        assert_eq!(replaced[0].text, "你好团队");
        assert_eq!(replaced[1].text, "cargo test");

        let bilingual = apply_block_translation(&blocks, &["你好团队".into()], true);
        assert_eq!(bilingual.len(), 3);
        assert_eq!(bilingual[0].text, "Hello team");
        assert_eq!(bilingual[1].text, "你好团队");
        assert_eq!(bilingual[2].text, "cargo test");
    }
}
