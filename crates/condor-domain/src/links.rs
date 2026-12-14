use crate::Domain;

/// The longest URL kept, as the candidates contract allows.
pub const MAX_URL_LEN: usize = 2_048;
/// A message with more links than this is not a normal message; the rest are ignored.
const MAX_LINKS: usize = 20;

/// A link found in a text: the normalized URL and its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Scheme and host lowercased, host in punycode, no fragment, anything outside printable
    /// ASCII percent-encoded; at most [`MAX_URL_LEN`] bytes.
    pub url: String,
    pub domain: Domain,
}

/// Finds the links in a message, including the forms used to slip past filters: `hxxp`,
/// `[.]`, `(punto)`, ` . `, zero-width characters, full-width dots and Unicode hosts.
/// A link without a scheme counts only when its suffix is a real one (`banco.com.co`, not
/// `hola.que`); emails are not links.
pub fn extract_links(text: &str) -> Vec<Link> {
    let text = refang(text);
    let mut links: Vec<Link> = Vec::new();
    for token in text.split(is_separator) {
        let Some(link) = parse_link(trim_punctuation(token)) else {
            continue;
        };
        if !links.iter().any(|known| known.url == link.url) {
            links.push(link);
        }
        if links.len() == MAX_LINKS {
            break;
        }
    }
    links
}

fn is_separator(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '<' | '>' | '"' | '\'' | '`' | '|' | '«' | '»' | '“' | '”' | '‘' | '’' | '\\'
        )
}

fn trim_punctuation(token: &str) -> &str {
    token
        .trim_start_matches(['(', '[', '{', '¡', '¿'])
        .trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '…'])
}

/// Undoes the usual obfuscations so the text reads as a browser would follow it.
fn refang(text: &str) -> String {
    let chars: Vec<char> = text
        .chars()
        .filter(|c| !is_invisible(*c))
        .map(|c| match c {
            '。' | '．' | '｡' => '.',
            '：' => ':',
            '／' => '/',
            other => other,
        })
        .collect();

    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if let Some((symbol, next)) = bracketed_symbol(&chars, i) {
            trim_trailing_spaces(&mut out);
            out.push(symbol);
            i = skip_spaces(&chars, next);
            continue;
        }
        if c == ' '
            && let Some(next) = spaced_dot(&chars, i, &out)
        {
            out.push('.');
            i = next;
            continue;
        }
        if starts_with_ignore_case(&chars, i, "hxxp") {
            out.push_str("http");
            i += 4;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{180E}' | '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{FEFF}'
    )
}

/// `[.]`, `( . )`, `{dot}`, `[punto]`, `[:]`, `[/]` at `start`: the symbol and where it ends.
fn bracketed_symbol(chars: &[char], start: usize) -> Option<(char, usize)> {
    let close = match chars.get(start)? {
        '[' => ']',
        '(' => ')',
        '{' => '}',
        _ => return None,
    };
    let inner = skip_spaces(chars, start + 1);
    let (symbol, after) = [
        (".", '.'),
        ("dot", '.'),
        ("punto", '.'),
        (":", ':'),
        ("/", '/'),
    ]
    .into_iter()
    .find(|(word, _)| starts_with_ignore_case(chars, inner, word))
    .map(|(word, symbol)| (symbol, inner + word.len()))?;
    let end = skip_spaces(chars, after);
    (chars.get(end) == Some(&close)).then_some((symbol, end + 1))
}

/// ` . ` between two label characters, at the space starting at `start`.
fn spaced_dot(chars: &[char], start: usize, written: &str) -> Option<usize> {
    let dot = skip_spaces(chars, start);
    let next = skip_spaces(chars, dot + 1);
    let spaced = chars.get(dot) == Some(&'.') && next > dot + 1;
    let before = written.chars().last().is_some_and(is_label_char);
    let after = chars.get(next).copied().is_some_and(is_label_char);
    (spaced && before && after).then_some(next)
}

fn is_label_char(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

fn skip_spaces(chars: &[char], mut i: usize) -> usize {
    while chars.get(i) == Some(&' ') {
        i += 1;
    }
    i
}

fn trim_trailing_spaces(out: &mut String) {
    while out.ends_with(' ') {
        out.pop();
    }
}

fn starts_with_ignore_case(chars: &[char], start: usize, word: &str) -> bool {
    word.chars().enumerate().all(|(offset, w)| {
        chars
            .get(start + offset)
            .is_some_and(|c| c.to_ascii_lowercase() == w)
    })
}

fn parse_link(token: &str) -> Option<Link> {
    let (scheme, rest, explicit) = split_scheme(token)?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    if !explicit && authority.contains('@') {
        return None;
    }
    // `https://banco.com@estafa.test` goes to `estafa.test`.
    let host_port = authority.rsplit('@').next()?;
    let host = strip_port(host_port);
    if !host.contains('.') && !explicit {
        return None;
    }
    let domain = Domain::parse(host).ok()?;
    if !explicit && !(domain.has_known_suffix() && domain.registrable().is_some()) {
        return None;
    }
    let path = tail.split('#').next().unwrap_or_default();
    let mut url = format!("{scheme}://{}", domain.as_str());
    percent_encode_into(path, &mut url);
    url.truncate(MAX_URL_LEN);
    Some(Link { url, domain })
}

/// The scheme, what follows it, and whether the scheme was written.
fn split_scheme(token: &str) -> Option<(&'static str, &str, bool)> {
    for (prefix, scheme) in [("https://", "https"), ("http://", "http")] {
        if token
            .get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        {
            return token.get(prefix.len()..).map(|rest| (scheme, rest, true));
        }
    }
    let first = token.chars().next()?;
    (first.is_alphanumeric()).then_some(("http", token, false))
}

fn strip_port(host_port: &str) -> &str {
    match host_port.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => host_port,
    }
}

fn percent_encode_into(path: &str, url: &mut String) {
    use std::fmt::Write;
    for c in path.chars() {
        if c.is_ascii_graphic() {
            url.push(c);
        } else {
            let mut bytes = [0; 4];
            for byte in c.encode_utf8(&mut bytes).bytes() {
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn urls(text: &str) -> Vec<String> {
        extract_links(text)
            .into_iter()
            .map(|link| link.url)
            .collect()
    }

    fn domains(text: &str) -> Vec<String> {
        extract_links(text)
            .into_iter()
            .map(|link| link.domain.as_str().to_owned())
            .collect()
    }

    #[test]
    fn finds_a_plain_link() {
        assert_eq!(
            urls("Su cuenta fue bloqueada, ingrese a https://pagos-banco.test/validar?id=7 hoy."),
            ["https://pagos-banco.test/validar?id=7"]
        );
    }

    #[test]
    fn normalizes_scheme_and_host_and_drops_the_fragment() {
        assert_eq!(
            urls("HTTPS://Pagos-Banco.TEST/Ruta#inicio"),
            ["https://pagos-banco.test/Ruta"]
        );
    }

    #[test]
    fn finds_a_bare_domain_with_a_real_suffix() {
        assert_eq!(
            urls("Pague en pagos-banco.com.co/factura ahora"),
            ["http://pagos-banco.com.co/factura"]
        );
        assert_eq!(urls("www.banco-falso.com"), ["http://www.banco-falso.com"]);
    }

    #[test]
    fn ignores_words_joined_by_a_dot_and_emails() {
        assert!(urls("Hola.Que tal, escribe a soporte@banco.com o al 3.5").is_empty());
        assert!(urls("archivo.txt y nombre.apellido").is_empty());
    }

    #[test]
    fn reads_defanged_forms() {
        for text in [
            "hxxps://pagos-banco[.]test/x",
            "hXXps[:]//pagos-banco(.)test/x",
            "hxxps://pagos-banco [ . ] test/x",
            "hxxps://pagos-banco{dot}test/x",
            "hxxps://pagos-banco[punto]test/x",
            "hxxps://pagos-banco . test/x",
        ] {
            assert_eq!(urls(text), ["https://pagos-banco.test/x"], "{text:?}");
        }
    }

    #[test]
    fn removes_zero_width_characters_and_reads_full_width_dots() {
        assert_eq!(
            domains("https://pagos\u{200B}-ban\u{200D}co\u{FEFF}.test"),
            ["pagos-banco.test"]
        );
        assert_eq!(domains("https://pagos-banco。test"), ["pagos-banco.test"]);
    }

    #[test]
    fn turns_unicode_hosts_into_punycode() {
        assert_eq!(
            urls("https://bancoañejo.com/ingreso"),
            ["https://xn--bancoaejo-q6a.com/ingreso"]
        );
        assert_eq!(domains("xn--bancoaejo-q6a.com"), ["xn--bancoaejo-q6a.com"]);
    }

    #[test]
    fn follows_the_host_after_a_user_part_and_drops_the_port() {
        assert_eq!(
            domains("https://banco.com@estafa.test:8443/login"),
            ["estafa.test"]
        );
    }

    #[test]
    fn percent_encodes_what_is_not_printable_ascii() {
        assert_eq!(
            urls("https://pagos-banco.test/pagó"),
            ["https://pagos-banco.test/pag%C3%B3"]
        );
    }

    #[test]
    fn keeps_each_link_once_and_bounds_the_count() {
        assert_eq!(
            urls("https://a.test https://a.test (https://b.test)"),
            ["https://a.test", "https://b.test"]
        );
        let many: String = (0..50).map(|i| format!("https://s{i}.test ")).collect();
        assert_eq!(extract_links(&many).len(), MAX_LINKS);
    }

    #[test]
    fn bounds_the_url_length() {
        let long = format!("https://pagos-banco.test/{}", "a".repeat(5_000));
        assert_eq!(urls(&long)[0].len(), MAX_URL_LEN);
    }

    #[test]
    fn never_panics_on_odd_text() {
        for text in [
            "",
            "[",
            "[.",
            "( dot",
            "hxx",
            ". . .",
            "https://",
            "http://[::1]/",
            "ñ.ñ",
        ] {
            let _ = extract_links(text);
        }
    }
}
