//! SigmaOS-apt-listchanges — Debian changelog/news entry parser.
//!
//! SigmaOS-native component's `apt-listchanges`: parses `changelog`-style entries —
//! a header `package (version) distribution; urgency=level`, metadata lines
//! (`Author`, `Date`), a blank line, then `*`-bulleted change items — into
//! structured records for display/filtering.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// The first line was not a valid changelog header.
    #[error("malformed changelog header: {0}")]
    BadHeader(String),
}

/// Result alias for component operations.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Urgency level of a changelog entry (ordered low→emergency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Urgency {
    /// Urgency could not be determined; sorts lowest.
    Unknown,
    /// Routine change.
    Low,
    /// Normal change.
    Medium,
    /// Significant change; review recommended.
    High,
    /// Critical fix; install promptly.
    Emergency,
}

impl Urgency {
    /// Parse an urgency token (case-insensitive).
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "low" => Urgency::Low,
            "medium" | "normal" => Urgency::Medium,
            "high" => Urgency::High,
            "emergency" | "critical" | "urgent" => Urgency::Emergency,
            _ => Urgency::Unknown,
        }
    }
}

/// One parsed changelog entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Package name from the header.
    pub package: String,
    /// Version from the header.
    pub version: String,
    /// Distribution/target from the header.
    pub distribution: String,
    /// Urgency level.
    pub urgency: Urgency,
    /// Author/maintainer line if present.
    pub author: Option<String>,
    /// Date line if present.
    pub date: Option<String>,
    /// Change description lines (text after `* ` bullets).
    pub changes: Vec<String>,
}

/// Parse changelog text into entries. A new entry starts at each header line.
pub fn parse(input: &str) -> ComponentResult<Vec<Entry>> {
    let mut entries = Vec::new();
    let mut cur: Option<Entry> = None;
    let mut in_changes = false;
    for raw in input.lines() {
        let line = raw.trim_end();
        if let Some(hdr) = parse_header(line) {
            if let Some(e) = cur.take() {
                entries.push(e);
            }
            cur = Some(hdr);
            in_changes = false;
            continue;
        }
        let Some(e) = cur.as_mut() else { continue };
        if let Some(rest) = line.strip_prefix("Author:") {
            e.author = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("Date:") {
            e.date = Some(rest.trim().to_string());
        } else if line.trim().is_empty() {
            in_changes = true;
        } else if in_changes {
            // indented lines continue the previous bullet (Debian
            // changelog wraps long entries); unindented `*`/`-` lines
            // and plain lines start new items
            let indented = raw.starts_with(' ') || raw.starts_with('\t');
            let item = line.trim_start();
            if indented && !e.changes.is_empty() {
                let last = e.changes.last_mut().unwrap();
                last.push(' ');
                last.push_str(item);
                continue;
            }
            let item = item.strip_prefix("* ").unwrap_or(item);
            let item = item.strip_prefix('-').map(str::trim_start).unwrap_or(item);
            if !item.is_empty() {
                e.changes.push(item.to_string());
            }
        }
    }
    if let Some(e) = cur.take() {
        entries.push(e);
    }
    if entries.is_empty() && !input.trim().is_empty() {
        return Err(ComponentError::BadHeader(
            input.lines().next().unwrap_or("").to_string(),
        ));
    }
    Ok(entries)
}

/// Try to parse a header line `pkg (version) dist; urgency=x`.
fn parse_header(line: &str) -> Option<Entry> {
    let open = line.find('(')?;
    let close = line[open..].find(')')? + open;
    let pkg = line[..open].trim();
    if pkg.is_empty() || pkg.contains(char::is_whitespace) {
        return None;
    }
    let version = line[open + 1..close].trim().to_string();
    // Debian versions always begin with a digit — this rejects change
    // lines like "* fix crash(foo)" that happen to contain parens
    if !version.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return None;
    }
    let rest = line[close + 1..].trim();
    let (dist, urgency) = match rest.split_once(';') {
        Some((d, u)) => (d.trim().to_string(), extract_urgency(u)),
        None => (
            rest.trim_end_matches(';').trim().to_string(),
            Urgency::Unknown,
        ),
    };
    Some(Entry {
        package: pkg.to_string(),
        version,
        distribution: dist,
        urgency,
        author: None,
        date: None,
        changes: Vec::new(),
    })
}

fn extract_urgency(s: &str) -> Urgency {
    for tok in s.split(|c: char| c == ',' || c.is_whitespace()) {
        if let Some(v) = tok.strip_prefix("urgency=") {
            return Urgency::parse(v);
        }
    }
    Urgency::Unknown
}

/// Entries at/above an urgency.
pub fn by_urgency(entries: &[Entry], min: Urgency) -> Vec<&Entry> {
    entries.iter().filter(|e| e.urgency >= min).collect()
}

// ---------------------------------------------------------------------------
// State tracking — real apt-listchanges remembers which (package,version)
// changelog entries have already been shown (`--save`/`--dump` semantics).
// ---------------------------------------------------------------------------

/// Seen-changelog state: which `(package, version)` entries were displayed.
#[derive(Debug, Default)]
pub struct ChangelogState {
    seen: std::collections::BTreeSet<(String, String)>,
}

impl ChangelogState {
    /// Empty state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load state from text — one `package version` per line.
    pub fn parse(text: &str) -> Self {
        let mut s = Self::new();
        for line in text.lines() {
            let mut it = line.split_whitespace();
            if let (Some(p), Some(v)) = (it.next(), it.next()) {
                s.seen.insert((p.to_string(), v.to_string()));
            }
        }
        s
    }

    /// Serialise state (stable order).
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (p, v) in &self.seen {
            out.push_str(p);
            out.push(' ');
            out.push_str(v);
            out.push('\n');
        }
        out
    }

    /// Entries not yet shown, given this state.
    pub fn pending<'a>(&self, entries: &'a [Entry]) -> Vec<&'a Entry> {
        entries
            .iter()
            .filter(|e| !self.seen.contains(&(e.package.clone(), e.version.clone())))
            .collect()
    }

    /// Record entries as seen.
    pub fn mark_seen(&mut self, entries: &[Entry]) {
        for e in entries {
            self.seen.insert((e.package.clone(), e.version.clone()));
        }
    }
}

/// Text rendering similar to `apt-listchanges` default output:
/// `pkg (version) [urgency]` header then indented change items.
pub fn render_text(entries: &[Entry]) -> String {
    let mut out = String::new();
    for e in entries {
        out.push_str(&format!(
            "{} ({}) [{}]\n",
            e.package,
            e.version,
            urgency_label(e.urgency)
        ));
        for c in &e.changes {
            out.push_str("  * ");
            out.push_str(c);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

/// One-line-per-entry summary, like `apt-listchanges --summary`.
pub fn render_summary(entries: &[Entry]) -> String {
    let mut counts = [0usize; 5];
    for e in entries {
        counts[e.urgency as usize] += 1;
    }
    let mut out = String::new();
    for e in entries {
        out.push_str(&format!(
            "{} {} {}\n",
            e.package,
            e.version,
            urgency_label(e.urgency)
        ));
    }
    out.push_str(&format!(
        "{} entries: {} emergency, {} high, {} medium, {} low, {} unknown\n",
        entries.len(),
        counts[Urgency::Emergency as usize],
        counts[Urgency::High as usize],
        counts[Urgency::Medium as usize],
        counts[Urgency::Low as usize],
        counts[Urgency::Unknown as usize],
    ));
    out
}

/// Which changelog stream to display (`--which=news|changelogs|both`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhichKind {
    /// Only NEWS entries.
    News,
    /// Only changelog entries.
    Changelogs,
    /// Both NEWS and changelogs.
    Both,
}

impl WhichKind {
    /// Parse `--which` value.
    pub fn parse(raw: &str) -> Result<Self, ComponentError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "news" => Ok(Self::News),
            "changelogs" => Ok(Self::Changelogs),
            "both" => Ok(Self::Both),
            other => Err(ComponentError::BadHeader(format!(
                "invalid --which value '{other}'"
            ))),
        }
    }
}

/// Extract package names and `.deb` paths from APT `Pre-Install-Pkgs` (`VERSION 2`/`3`) stdin.
pub fn parse_apt_pipeline_debs(input: &str) -> Vec<String> {
    let mut debs = Vec::new();
    let mut past_header = false;
    for raw in input.lines() {
        let line = raw.trim();
        if !past_header {
            if line.is_empty() {
                past_header = true;
            }
            continue;
        }
        if let Some(last) = line.split_whitespace().last() {
            if last.ends_with(".deb") {
                debs.push(last.to_string());
            }
        }
    }
    debs
}

/// Render changelog entries as compact JSON.
pub fn render_json(entries: &[Entry]) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let items: Vec<String> = entries
        .iter()
        .map(|e| {
            let changes = e
                .changes
                .iter()
                .map(|c| format!("\"{}\"", esc(c)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"package\":\"{}\",\"version\":\"{}\",\"distribution\":\"{}\",\"urgency\":\"{}\",\"changes\":[{}]}}",
                esc(&e.package),
                esc(&e.version),
                esc(&e.distribution),
                urgency_label(e.urgency),
                changes
            )
        })
        .collect();
    format!(
        "{{\"count\":{},\"entries\":[{}]}}",
        items.len(),
        items.join(",")
    )
}

fn urgency_label(u: Urgency) -> &'static str {
    match u {
        Urgency::Unknown => "unknown",
        Urgency::Low => "low",
        Urgency::Medium => "medium",
        Urgency::High => "high",
        Urgency::Emergency => "emergency",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "apt (2.6.1) unstable; urgency=medium\nAuthor: A U Thor <a@b.c>\nDate: Mon, 01 Jan 2024 00:00:00 +0000\n\n* Fix bug in resolver.\n* Improve error message.\n\nbash (5.2.15-2) unstable; urgency=low\n\n* Update completions.\n";

    #[test]
    fn parses_two_entries() {
        let e = parse(LOG).unwrap();
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].package, "apt");
        assert_eq!(e[0].version, "2.6.1");
        assert_eq!(e[0].urgency, Urgency::Medium);
        assert_eq!(e[0].author.as_deref(), Some("A U Thor <a@b.c>"));
        assert_eq!(e[1].package, "bash");
    }

    #[test]
    fn collects_change_items() {
        let e = parse(LOG).unwrap();
        assert!(e[0].changes.iter().any(|c| c.contains("resolver")));
        assert_eq!(e[0].changes.len(), 2);
        assert_eq!(e[1].changes.len(), 1);
    }

    #[test]
    fn urgency_filter() {
        let e = parse(LOG).unwrap();
        assert!(by_urgency(&e, Urgency::High).is_empty());
        assert_eq!(by_urgency(&e, Urgency::Medium).len(), 1);
    }

    #[test]
    fn urgency_parse() {
        assert_eq!(Urgency::parse("high"), Urgency::High);
        assert_eq!(Urgency::parse("EMERGENCY"), Urgency::Emergency);
        assert_eq!(Urgency::parse("bogus"), Urgency::Unknown);
    }

    #[test]
    fn paren_bullet_is_not_a_header() {
        // a change line containing parens must not split the entry
        let log = "pkg (1.0) unstable; urgency=low\n\n\
                   * fix crash(foo) in parser.\n\
                   *update(bar) docs.\n";
        let e = parse(log).unwrap();
        assert_eq!(e.len(), 1);
        // "*update(bar)" has no space before '(' — only the digit
        // guard keeps it from becoming a bogus header
        assert_eq!(e[0].changes.len(), 2);
    }

    #[test]
    fn indented_lines_continue_bullet() {
        let log = "pkg (1.0) unstable; urgency=low\n\n\
                   * first part of a long\n  continuation line here.\n\
                   * second item.\n";
        let e = parse(log).unwrap();
        assert_eq!(e[0].changes.len(), 2);
        assert_eq!(
            e[0].changes[0],
            "first part of a long continuation line here."
        );
    }

    #[test]
    fn empty_input_ok() {
        assert!(parse("").unwrap().is_empty());
        assert!(parse("   \n\n").unwrap().is_empty());
    }

    #[test]
    fn state_tracks_pending() {
        let e = parse(LOG).unwrap();
        let mut st = ChangelogState::new();
        assert_eq!(st.pending(&e).len(), 2);
        st.mark_seen(&e[..1]);
        let pend = st.pending(&e);
        assert_eq!(pend.len(), 1);
        assert_eq!(pend[0].package, "bash");

        // serialise/parse round-trips
        let text = st.render();
        let st2 = ChangelogState::parse(&text);
        assert_eq!(st2.pending(&e).len(), 1);
    }

    #[test]
    fn renderers() {
        let e = parse(LOG).unwrap();
        let t = render_text(&e);
        assert!(t.contains("apt (2.6.1) [medium]"));
        assert!(t.contains("  * Fix bug in resolver."));

        let s = render_summary(&e);
        assert!(s.contains("apt 2.6.1 medium"));
        assert!(s.contains("2 entries: 0 emergency, 0 high, 1 medium, 1 low, 0 unknown"));
    }
}
