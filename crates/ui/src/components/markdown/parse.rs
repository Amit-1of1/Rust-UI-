//! A small Markdown reader for chat replies: the subset language models write (headings,
//! paragraphs, lists, quotes, fenced code, tables, rules, and inline code, bold, italic,
//! strike-through and links).
//!
//! It never produces HTML. The result is a tree of [`Block`]s and [`Inline`]s that the
//! component renders as elements, so a reply can't inject markup or script. Raw HTML in the
//! text stays visible as text.
//!
//! It is built for text that is still arriving: an unclosed code fence is a code block that
//! runs to the end, an unclosed `**` is plain text, and a table needs its separator row
//! before it is a table. Every input parses; nothing here panics on odd text.

/// One block of a reply.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// `#` to `######`; `level` is 1 to 6.
    Heading { level: u8, content: Vec<Inline> },
    Paragraph(Vec<Inline>),
    /// A fenced code block. `language` is the word after the fence (may be empty);
    /// `closed` is false while the closing fence hasn't arrived.
    Code {
        language: String,
        code: String,
        closed: bool,
    },
    /// A bulleted (`start` is `None`) or numbered list.
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Quote(Vec<Block>),
    /// A pipe table: header cells, column alignments and body rows.
    Table {
        header: Vec<Vec<Inline>>,
        align: Vec<Align>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// `---`, `***` or `___` on a line of its own.
    Rule,
}

/// A table column's alignment, from its separator cell (`:--`, `:-:`, `--:`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    None,
    Start,
    Center,
    End,
}

/// A run of text inside a block.
#[derive(Clone, Debug, PartialEq)]
pub enum Inline {
    Text(String),
    Code(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    /// A link whose target passed [`safe_href`]. A link with an unsafe target is kept as its
    /// text only.
    Link {
        href: String,
        content: Vec<Inline>,
    },
    /// A hard line break (two spaces or a backslash at the end of a line).
    Break,
}

/// Parses a whole reply.
pub fn parse(text: &str) -> Vec<Block> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    parse_lines(&lines, 0)
}

/// Deeper than this, quotes and lists stop nesting and their text is read as paragraphs.
const MAX_DEPTH: usize = 16;

fn parse_lines(lines: &[&str], depth: usize) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some((fence, language)) = fence_open(line) {
            let indent = leading_spaces(line);
            let mut code = Vec::new();
            let mut closed = false;
            i += 1;
            while i < lines.len() {
                if fence_close(lines[i], fence) {
                    closed = true;
                    i += 1;
                    break;
                }
                code.push(strip_indent(lines[i], indent));
                i += 1;
            }
            blocks.push(Block::Code {
                language,
                code: code.join("\n"),
                closed,
            });
            continue;
        }
        if let Some((level, content)) = heading(line) {
            blocks.push(Block::Heading {
                level,
                content: parse_inline(content),
            });
            i += 1;
            continue;
        }
        if is_rule(line) {
            blocks.push(Block::Rule);
            i += 1;
            continue;
        }
        if depth < MAX_DEPTH && quote_text(line).is_some() {
            let mut inner = Vec::new();
            while i < lines.len() {
                match quote_text(lines[i]) {
                    Some(rest) => inner.push(rest),
                    None => break,
                }
                i += 1;
            }
            blocks.push(Block::Quote(parse_lines(&inner, depth + 1)));
            continue;
        }
        if depth < MAX_DEPTH {
            if let Some(marker) = list_marker(line) {
                let (block, next) = parse_list(lines, i, marker, depth);
                blocks.push(block);
                i = next;
                continue;
            }
        }
        if let Some((block, next)) = parse_table(lines, i) {
            blocks.push(block);
            i = next;
            continue;
        }
        // A paragraph runs until a blank line or the start of another kind of block.
        let mut text = vec![line.trim_start()];
        i += 1;
        while i < lines.len() && !lines[i].trim().is_empty() && !starts_block(lines[i]) {
            text.push(lines[i].trim_start());
            i += 1;
        }
        blocks.push(Block::Paragraph(parse_inline(&text.join("\n"))));
    }
    blocks
}

fn starts_block(line: &str) -> bool {
    fence_open(line).is_some()
        || heading(line).is_some()
        || is_rule(line)
        || quote_text(line).is_some()
        || list_marker(line).is_some()
}

fn leading_spaces(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn strip_indent(line: &str, indent: usize) -> &str {
    let spaces = leading_spaces(line).min(indent);
    &line[spaces..]
}

/// A code fence: three or more backticks or tildes, indented at most three spaces.
fn fence_open(line: &str) -> Option<((char, usize), String)> {
    if leading_spaces(line) > 3 {
        return None;
    }
    let rest = line.trim_start();
    let ch = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let count = rest.chars().take_while(|c| *c == ch).count();
    if count < 3 {
        return None;
    }
    let info = rest[count..].trim();
    if ch == '`' && info.contains('`') {
        return None;
    }
    let language = info.split_whitespace().next().unwrap_or("").to_string();
    Some(((ch, count), language))
}

fn fence_close(line: &str, (ch, count): (char, usize)) -> bool {
    if leading_spaces(line) > 3 {
        return false;
    }
    let rest = line.trim();
    rest.chars().count() >= count && rest.chars().all(|c| c == ch)
}

fn heading(line: &str) -> Option<(u8, &str)> {
    if leading_spaces(line) > 3 {
        return None;
    }
    let rest = line.trim_start();
    let level = rest.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let after = &rest[level..];
    if !after.is_empty() && !after.starts_with([' ', '\t']) {
        return None;
    }
    // Drop a closing run of #s ("## Title ##").
    let content = after.trim();
    let stripped = content.trim_end_matches('#');
    let content = if stripped.is_empty() || stripped.ends_with([' ', '\t']) {
        stripped.trim_end()
    } else {
        content
    };
    Some((level as u8, content))
}

fn is_rule(line: &str) -> bool {
    if leading_spaces(line) > 3 {
        return false;
    }
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && ['-', '*', '_']
            .iter()
            .any(|ch| compact.chars().all(|c| c == *ch))
}

fn quote_text(line: &str) -> Option<&str> {
    if leading_spaces(line) > 3 {
        return None;
    }
    let rest = line.trim_start().strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Marker {
    /// Spaces before the marker.
    indent: usize,
    /// Where the item's text starts.
    content: usize,
    /// `None` for a bullet, the number for an ordered item.
    number: Option<u64>,
    /// The bullet character or the ordered delimiter (`.` or `)`).
    symbol: char,
}

fn list_marker(line: &str) -> Option<Marker> {
    let indent = leading_spaces(line);
    let rest = &line[indent..];
    let (number, symbol, width) = if let Some(c) = rest.chars().next().filter(|c| "-*+".contains(*c)) {
        (None, c, 1)
    } else {
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let delim = rest[digits..].chars().next().filter(|c| *c == '.' || *c == ')')?;
        (rest[..digits].parse().ok(), delim, digits + 1)
    };
    let after = &rest[width..];
    if after.is_empty() {
        // "-" alone on a line: an empty item (common mid-stream).
        return Some(Marker { indent, content: indent + width, number, symbol });
    }
    if !after.starts_with(' ') {
        return None;
    }
    let gap = after.len() - after.trim_start_matches(' ').len();
    let gap = if gap > 4 { 1 } else { gap };
    Some(Marker {
        indent,
        content: indent + width + gap,
        number,
        symbol,
    })
}

fn same_list(a: Marker, b: Marker) -> bool {
    a.number.is_some() == b.number.is_some() && a.symbol == b.symbol
}

fn parse_list(lines: &[&str], start: usize, first: Marker, depth: usize) -> (Block, usize) {
    let mut items = Vec::new();
    let mut i = start;
    let mut marker = first;
    loop {
        // The item's own lines: the marker line, then lines indented to its content column
        // (or lazy continuation lines of its paragraph), with blank lines inside.
        let mut body = vec![after_marker(lines[i], marker.content)];
        i += 1;
        let mut blank_run = 0;
        while i < lines.len() {
            let line = lines[i];
            if line.trim().is_empty() {
                blank_run += 1;
                body.push("");
                i += 1;
                continue;
            }
            let spaces = leading_spaces(line);
            if spaces >= marker.content {
                blank_run = 0;
                body.push(&line[marker.content..]);
                i += 1;
                continue;
            }
            if blank_run == 0 && !starts_block(line) && !looks_like_table_row(line) {
                // Lazy continuation of the item's paragraph.
                body.push(line.trim_start());
                i += 1;
                continue;
            }
            break;
        }
        // Trailing blank lines belong between items, not inside the last one.
        while body.last().is_some_and(|l| l.is_empty()) && body.len() > 1 {
            body.pop();
        }
        items.push(parse_lines(&body, depth + 1));
        match lines.get(i).and_then(|l| list_marker(l)) {
            Some(next) if same_list(first, next) && next.indent < first.content => {
                marker = next;
            }
            _ => break,
        }
    }
    (
        Block::List {
            start: first.number,
            items,
        },
        i,
    )
}

fn after_marker(line: &str, content: usize) -> &str {
    line.get(content..).unwrap_or("")
}

fn looks_like_table_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

fn split_row(line: &str) -> Vec<&str> {
    let trimmed = line.trim();
    let trimmed = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let trimmed = trimmed.strip_suffix('|').unwrap_or(trimmed);
    // Split on pipes that are not escaped (`\|`) and not inside a code span.
    let mut cells = Vec::new();
    let mut start = 0;
    let mut in_code = false;
    let mut escaped = false;
    for (index, c) in trimmed.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' => escaped = true,
            '`' => in_code = !in_code,
            '|' if !in_code => {
                cells.push(trimmed[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
    }
    cells.push(trimmed[start..].trim());
    cells
}

fn separator_cell(cell: &str) -> Option<Align> {
    let left = cell.starts_with(':');
    let right = cell.ends_with(':');
    let dashes = cell.trim_matches(':');
    if dashes.is_empty() || !dashes.chars().all(|c| c == '-') {
        return None;
    }
    Some(match (left, right) {
        (true, true) => Align::Center,
        (true, false) => Align::Start,
        (false, true) => Align::End,
        (false, false) => Align::None,
    })
}

fn parse_table(lines: &[&str], start: usize) -> Option<(Block, usize)> {
    let header_line = lines[start];
    if !header_line.contains('|') {
        return None;
    }
    let separator = lines.get(start + 1)?;
    if !separator.contains('-') {
        return None;
    }
    let header = split_row(header_line);
    let align: Vec<Align> = split_row(separator)
        .into_iter()
        .map(separator_cell)
        .collect::<Option<_>>()?;
    if align.len() != header.len() {
        return None;
    }
    let width = header.len();
    let mut rows = Vec::new();
    let mut i = start + 2;
    while i < lines.len() && lines[i].contains('|') && !lines[i].trim().is_empty() {
        let mut cells: Vec<Vec<Inline>> = split_row(lines[i])
            .into_iter()
            .take(width)
            .map(parse_inline)
            .collect();
        cells.resize_with(width, Vec::new);
        rows.push(cells);
        i += 1;
    }
    Some((
        Block::Table {
            header: header.into_iter().map(parse_inline).collect(),
            align,
            rows,
        },
        i,
    ))
}

/// The link targets a reply may use: web pages, mail, and links within the app (`/path`,
/// `#anchor`, `?query`, `./relative`). Everything else (`javascript:`, `data:`, `file:`,
/// `vbscript:`, ...) is refused.
pub fn safe_href(href: &str) -> bool {
    let href = href.trim();
    if href.is_empty() || href.chars().any(|c| c.is_control()) {
        return false;
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:") {
        return true;
    }
    if href.starts_with("//") {
        return false;
    }
    // No scheme at all: a relative link. A scheme is letters then `:` before any `/?#`.
    match href.find([':', '/', '?', '#']) {
        Some(index) => href.as_bytes()[index] != b':',
        None => true,
    }
}

/// Parses inline text: code spans, `**strong**`, `*emphasis*` / `_emphasis_`, `~~strike~~`,
/// `[links](https://...)`, `<https://autolinks>`, backslash escapes and hard breaks.
pub fn parse_inline(text: &str) -> Vec<Inline> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    inline_into(&chars, 0, &mut out);
    merge_text(out)
}

/// Strong, emphasis and links nest at most this deep; past it their delimiters stay text.
const MAX_INLINE_DEPTH: usize = 8;

fn inline_into(chars: &[char], depth: usize, out: &mut Vec<Inline>) {
    let mut text = String::new();
    let flush = |text: &mut String, out: &mut Vec<Inline>| {
        if !text.is_empty() {
            out.push(Inline::Text(std::mem::take(text)));
        }
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if i + 1 < chars.len() && chars[i + 1] == '\n' => {
                flush(&mut text, out);
                out.push(Inline::Break);
                i += 2;
            }
            '\\' if i + 1 < chars.len() && chars[i + 1].is_ascii_punctuation() => {
                text.push(chars[i + 1]);
                i += 2;
            }
            '\n' => {
                // Two or more spaces before a newline make a hard break; otherwise a space.
                let trailing = text.len() - text.trim_end_matches(' ').len();
                if trailing >= 2 {
                    text.truncate(text.len() - trailing);
                    flush(&mut text, out);
                    out.push(Inline::Break);
                } else {
                    text.truncate(text.len() - trailing);
                    text.push(' ');
                }
                i += 1;
            }
            '`' => {
                let run = count_run(chars, i, '`');
                match find_run(chars, i + run, '`', run) {
                    Some(end) => {
                        flush(&mut text, out);
                        let code: String = chars[i + run..end].iter().collect();
                        let code = code.replace('\n', " ");
                        let code = if code.len() > 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
                            code[1..code.len() - 1].to_string()
                        } else {
                            code
                        };
                        out.push(Inline::Code(code));
                        i = end + run;
                    }
                    None => {
                        text.extend(&chars[i..i + run]);
                        i += run;
                    }
                }
            }
            '*' | '_' | '~' if depth < MAX_INLINE_DEPTH => {
                match delimited(chars, i, c) {
                    Some((kind, inner_start, inner_end, next)) => {
                        flush(&mut text, out);
                        let mut inner = Vec::new();
                        inline_into(&chars[inner_start..inner_end], depth + 1, &mut inner);
                        let inner = merge_text(inner);
                        out.push(match kind {
                            Kind::Strong => Inline::Strong(inner),
                            Kind::Emphasis => Inline::Emphasis(inner),
                            Kind::Strike => Inline::Strike(inner),
                        });
                        i = next;
                    }
                    None => {
                        let run = count_run(chars, i, c);
                        text.extend(&chars[i..i + run]);
                        i += run;
                    }
                }
            }
            '[' if depth < MAX_INLINE_DEPTH => match link(chars, i) {
                Some((label_end, href, next)) => {
                    flush(&mut text, out);
                    let mut inner = Vec::new();
                    inline_into(&chars[i + 1..label_end], depth + 1, &mut inner);
                    let inner = merge_text(inner);
                    if safe_href(&href) {
                        out.push(Inline::Link { href, content: inner });
                    } else {
                        out.extend(inner);
                    }
                    i = next;
                }
                None => {
                    text.push('[');
                    i += 1;
                }
            },
            '<' => match autolink(chars, i) {
                Some((href, next)) => {
                    flush(&mut text, out);
                    out.push(Inline::Link {
                        content: vec![Inline::Text(href.clone())],
                        href,
                    });
                    i = next;
                }
                None => {
                    text.push('<');
                    i += 1;
                }
            },
            _ => {
                text.push(c);
                i += 1;
            }
        }
    }
    flush(&mut text, out);
}

#[derive(Copy, Clone)]
enum Kind {
    Strong,
    Emphasis,
    Strike,
}

fn count_run(chars: &[char], start: usize, c: char) -> usize {
    chars[start..].iter().take_while(|x| **x == c).count()
}

/// The start of the next run of exactly `len` `c`s at or after `from`.
fn find_run(chars: &[char], from: usize, c: char, len: usize) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == c {
            let run = count_run(chars, i, c);
            if run == len {
                return Some(i);
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

/// A delimited span opening at `start`: `**x**`/`__x__` strong, `*x*`/`_x_` emphasis,
/// `~~x~~` strike. Returns the kind, the inner range and where parsing resumes.
fn delimited(chars: &[char], start: usize, c: char) -> Option<(Kind, usize, usize, usize)> {
    let run = count_run(chars, start, c);
    let (kind, width) = match (c, run) {
        ('~', 2) => (Kind::Strike, 2),
        ('~', _) => return None,
        (_, 1) => (Kind::Emphasis, 1),
        (_, 2) => (Kind::Strong, 2),
        // `***x***`: strong around emphasis; take the strong part and let the inner `*` nest.
        (_, n) if n >= 3 => (Kind::Strong, 2),
        _ => return None,
    };
    let inner_start = start + width;
    // An opener must be followed by a non-space.
    if chars.get(inner_start).is_none_or(|n| n.is_whitespace()) {
        return None;
    }
    // `_` inside a word (snake_case) is not emphasis.
    if c == '_' && start > 0 && chars[start - 1].is_alphanumeric() {
        return None;
    }
    let mut i = inner_start;
    while i < chars.len() {
        let x = chars[i];
        if x == '`' {
            // Skip code spans: delimiters inside code don't count.
            let r = count_run(chars, i, '`');
            match find_run(chars, i + r, '`', r) {
                Some(end) => i = end + r,
                None => i += r,
            }
            continue;
        }
        if x == '\\' {
            i += 2;
            continue;
        }
        if x == c {
            let r = count_run(chars, i, c);
            let closes = r >= width
                && !chars[i - 1].is_whitespace()
                && (c != '_' || chars.get(i + r).is_none_or(|n| !n.is_alphanumeric()));
            if closes && i > inner_start {
                // With a run longer than needed (`***` closing `**x*`), close with its last
                // `width` characters so the inner span gets the first.
                let close_at = i + r - width;
                if kind_matches(kind, width) {
                    return Some((kind, inner_start, close_at, close_at + width));
                }
            }
            i += r;
            continue;
        }
        i += 1;
    }
    None
}

fn kind_matches(kind: Kind, width: usize) -> bool {
    match kind {
        Kind::Emphasis => width == 1,
        Kind::Strong | Kind::Strike => width == 2,
    }
}

/// `[label](href)` or `[label](href "title")` starting at `start`. Returns the end of the
/// label, the href and where parsing resumes.
fn link(chars: &[char], start: usize) -> Option<(usize, String, usize)> {
    let mut depth = 0usize;
    let mut i = start;
    let label_end = loop {
        let c = *chars.get(i)?;
        match c {
            '\\' => i += 1,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    break i;
                }
            }
            '\n' if i > start && chars.get(i - 1) == Some(&'\n') => return None,
            _ => {}
        }
        i += 1;
    };
    if chars.get(label_end + 1) != Some(&'(') {
        return None;
    }
    let mut j = label_end + 2;
    let mut parens = 0usize;
    let mut href = String::new();
    while let Some(&c) = chars.get(j) {
        match c {
            ')' if parens == 0 => break,
            ')' => parens -= 1,
            '(' => parens += 1,
            ' ' | '\n' => {
                // A title follows: skip to the closing paren.
                let close = chars[j..].iter().position(|x| *x == ')')?;
                j += close;
                break;
            }
            _ => {}
        }
        href.push(c);
        j += 1;
    }
    if chars.get(j) != Some(&')') {
        return None;
    }
    let href = href.trim_start_matches('<').trim_end_matches('>').to_string();
    Some((label_end, href, j + 1))
}

/// `<https://...>` or `<mailto:...>`.
fn autolink(chars: &[char], start: usize) -> Option<(String, usize)> {
    let end = chars[start + 1..].iter().position(|c| *c == '>' || c.is_whitespace() || *c == '<')? + start + 1;
    if chars[end] != '>' {
        return None;
    }
    let href: String = chars[start + 1..end].iter().collect();
    let lower = href.to_ascii_lowercase();
    let is_link = lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:");
    (is_link && safe_href(&href)).then_some((href, end + 1))
}

fn merge_text(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(inlines.len());
    for inline in inlines {
        match (out.last_mut(), inline) {
            (Some(Inline::Text(prev)), Inline::Text(next)) => prev.push_str(&next),
            (_, inline) => out.push(inline),
        }
    }
    out
}

/// The plain text of some inlines (for accessible names and the copy of a heading).
pub fn plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(t) | Inline::Code(t) => out.push_str(t),
            Inline::Strong(c) | Inline::Emphasis(c) | Inline::Strike(c) => out.push_str(&plain_text(c)),
            Inline::Link { content, .. } => out.push_str(&plain_text(content)),
            Inline::Break => out.push('\n'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Inline {
        Inline::Text(s.into())
    }

    #[test]
    fn headings_paragraphs_and_rules() {
        let blocks = parse("# Title\n\nSome *text*\nwraps here.\n\n---\n### Small ###");
        assert_eq!(
            blocks,
            vec![
                Block::Heading { level: 1, content: vec![text("Title")] },
                Block::Paragraph(vec![text("Some "), Inline::Emphasis(vec![text("text")]), text(" wraps here.")]),
                Block::Rule,
                Block::Heading { level: 3, content: vec![text("Small")] },
            ]
        );
    }

    #[test]
    fn hashtag_without_space_is_text() {
        assert_eq!(parse("#rust"), vec![Block::Paragraph(vec![text("#rust")])]);
    }

    #[test]
    fn fenced_code_keeps_text_and_language() {
        let blocks = parse("```rust\nfn main() {\n    <b>hi</b>\n}\n```\nafter");
        assert_eq!(
            blocks[0],
            Block::Code { language: "rust".into(), code: "fn main() {\n    <b>hi</b>\n}".into(), closed: true }
        );
        assert_eq!(blocks[1], Block::Paragraph(vec![text("after")]));
    }

    #[test]
    fn unclosed_fence_runs_to_the_end_while_streaming() {
        let blocks = parse("Here:\n```py\nprint(1)\n");
        assert_eq!(blocks[1], Block::Code { language: "py".into(), code: "print(1)\n".into(), closed: false });
    }

    #[test]
    fn lists_nest_and_number() {
        let blocks = parse("- one\n- two\n  - inner\n3. three\n4. four");
        assert_eq!(
            blocks,
            vec![
                Block::List {
                    start: None,
                    items: vec![
                        vec![Block::Paragraph(vec![text("one")])],
                        vec![
                            Block::Paragraph(vec![text("two")]),
                            Block::List { start: None, items: vec![vec![Block::Paragraph(vec![text("inner")])]] },
                        ],
                    ],
                },
                Block::List {
                    start: Some(3),
                    items: vec![vec![Block::Paragraph(vec![text("three")])], vec![Block::Paragraph(vec![text("four")])]],
                },
            ]
        );
    }

    #[test]
    fn code_inside_a_list_item() {
        let blocks = parse("1. Run:\n   ```sh\n   cargo test\n   ```\n2. Done");
        let Block::List { items, .. } = &blocks[0] else { panic!("{blocks:?}") };
        assert_eq!(items.len(), 2);
        assert_eq!(items[0][1], Block::Code { language: "sh".into(), code: "cargo test".into(), closed: true });
    }

    #[test]
    fn quotes_hold_blocks() {
        let blocks = parse("> **Note**\n> - a\n\nout");
        assert_eq!(
            blocks[0],
            Block::Quote(vec![
                Block::Paragraph(vec![Inline::Strong(vec![text("Note")])]),
                Block::List { start: None, items: vec![vec![Block::Paragraph(vec![text("a")])]] },
            ])
        );
    }

    #[test]
    fn tables_need_a_separator_row() {
        let blocks = parse("| Name | Size |\n|:--|--:|\n| `a|b` | 3 |\n| c |");
        assert_eq!(
            blocks[0],
            Block::Table {
                header: vec![vec![text("Name")], vec![text("Size")]],
                align: vec![Align::Start, Align::End],
                rows: vec![vec![vec![Inline::Code("a|b".into())], vec![text("3")]], vec![vec![text("c")], vec![]]],
            }
        );
        // Mid-stream, before the separator arrives, it is just a paragraph.
        assert_eq!(parse("| Name | Size |"), vec![Block::Paragraph(vec![text("| Name | Size |")])]);
    }

    #[test]
    fn inline_marks() {
        assert_eq!(
            parse_inline("a **b _c_** ~~d~~ `e*f*` g"),
            vec![
                text("a "),
                Inline::Strong(vec![text("b "), Inline::Emphasis(vec![text("c")])]),
                text(" "),
                Inline::Strike(vec![text("d")]),
                text(" "),
                Inline::Code("e*f*".into()),
                text(" g"),
            ]
        );
        assert_eq!(parse_inline("***both***"), vec![Inline::Strong(vec![Inline::Emphasis(vec![text("both")])])]);
    }

    #[test]
    fn unclosed_marks_stay_text() {
        assert_eq!(parse_inline("**bold so far"), vec![text("**bold so far")]);
        assert_eq!(parse_inline("2 * 3 * 4"), vec![text("2 * 3 * 4")]);
        assert_eq!(parse_inline("snake_case_name"), vec![text("snake_case_name")]);
        assert_eq!(parse_inline("`open code"), vec![text("`open code")]);
        assert_eq!(parse_inline("[half link](http"), vec![text("[half link](http")]);
    }

    #[test]
    fn links_are_checked() {
        assert_eq!(
            parse_inline("[docs](https://example.com/a_(b) \"t\")"),
            vec![Inline::Link { href: "https://example.com/a_(b)".into(), content: vec![text("docs")] }]
        );
        assert_eq!(parse_inline("[x](javascript:alert(1))"), vec![text("x")]);
        assert_eq!(parse_inline("[x](JavaScript:alert(1))"), vec![text("x")]);
        assert_eq!(parse_inline("[x](data:text/html,hi)"), vec![text("x")]);
        assert_eq!(parse_inline("<https://a.b>"), vec![Inline::Link { href: "https://a.b".into(), content: vec![text("https://a.b")] }]);
        assert_eq!(parse_inline("<script>"), vec![text("<script>")]);
    }

    #[test]
    fn safe_hrefs() {
        for ok in ["https://a.b", "http://a", "mailto:x@y.z", "/path", "#top", "?q=1", "./a:b", "page.html"] {
            assert!(safe_href(ok), "{ok}");
        }
        for bad in ["javascript:x", " javascript:x", "vbscript:x", "data:x", "file:///etc", "//evil.com", "java\nscript:x", ""] {
            assert!(!safe_href(bad), "{bad}");
        }
    }

    #[test]
    fn breaks_and_escapes() {
        assert_eq!(parse_inline("a  \nb\\\nc \\*d\\*"), vec![text("a"), Inline::Break, text("b"), Inline::Break, text("c *d*")]);
    }

    #[test]
    fn every_prefix_of_a_reply_parses() {
        // A streamed reply is re-parsed after every chunk; no prefix may panic.
        let reply = "# Plan\n\n1. **Read** the `test`\n   ```rust\n   let x = 1;\n   ```\n2. Fix [it](https://x.y)\n\n> done ~~maybe~~\n\n| a | b |\n|---|:-:|\n| 1 | 2 |\n\n- é ü 日本 *ok*\n***\n";
        for (index, _) in reply.char_indices() {
            let _ = parse(&reply[..index]);
        }
    }

    #[test]
    fn random_markdown_soup_never_panics_or_links_unsafely() {
        // Deterministic xorshift over the characters Markdown cares about.
        let alphabet: Vec<char> = "*_~`[]()<>#>-+|:!\\ \n\n1.aé日javascript:https://".chars().collect();
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        fn links(blocks: &[Block], out: &mut Vec<String>) {
            fn inl(inlines: &[Inline], out: &mut Vec<String>) {
                for i in inlines {
                    match i {
                        Inline::Link { href, content } => {
                            out.push(href.clone());
                            inl(content, out);
                        }
                        Inline::Strong(c) | Inline::Emphasis(c) | Inline::Strike(c) => inl(c, out),
                        _ => {}
                    }
                }
            }
            for b in blocks {
                match b {
                    Block::Heading { content, .. } | Block::Paragraph(content) => inl(content, out),
                    Block::List { items, .. } => items.iter().for_each(|i| links(i, out)),
                    Block::Quote(inner) => links(inner, out),
                    Block::Table { header, rows, .. } => {
                        header.iter().for_each(|c| inl(c, out));
                        rows.iter().flatten().for_each(|c| inl(c, out));
                    }
                    _ => {}
                }
            }
        }
        for _ in 0..3000 {
            let len = (next() % 120) as usize;
            let text: String = (0..len).map(|_| alphabet[(next() % alphabet.len() as u64) as usize]).collect();
            let mut hrefs = Vec::new();
            links(&parse(&text), &mut hrefs);
            for href in hrefs {
                assert!(safe_href(&href), "unsafe href {href:?} from {text:?}");
            }
        }
    }

    #[test]
    fn deep_nesting_does_not_overflow() {
        let quotes = ">".repeat(5000);
        let _ = parse(&quotes);
        let stars = "*".repeat(5000) + "x";
        let _ = parse(&stars);
        let brackets = "[".repeat(5000);
        let _ = parse(&brackets);
        let lists = (0..200).map(|n| format!("{}- x", " ".repeat(n * 2))).collect::<Vec<_>>().join("\n");
        let _ = parse(&lists);
    }
}
