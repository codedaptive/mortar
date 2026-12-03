//! wildmatch: git's wildmatch.c with WM_PATHNAME and no case folding, over bytes, for the save rule's patterns
//! (SPEC-cli 01, `save_refuse`); star's decision at each text position lives in star_arm.rs. Its tests are in
//! wildmatch_tests.rs.

use crate::star_arm::star_arm;
use crate::wild::Wild;

/// The POSIX classes git knows inside a bracket expression, each with its byte test (`space` is git's own: space,
/// tab, newline and carriage return).
type Class = (&'static [u8], fn(&u8) -> bool);
const CLASSES: [Class; 12] = [
    (b"alnum", u8::is_ascii_alphanumeric),
    (b"alpha", u8::is_ascii_alphabetic),
    (b"blank", |c| matches!(c, b' ' | b'\t')),
    (b"cntrl", u8::is_ascii_control),
    (b"digit", u8::is_ascii_digit),
    (b"graph", u8::is_ascii_graphic),
    (b"lower", u8::is_ascii_lowercase),
    (b"print", |c| matches!(c, b' '..=b'~')),
    (b"punct", u8::is_ascii_punctuation),
    (b"space", |c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')),
    (b"upper", u8::is_ascii_uppercase),
    (b"xdigit", u8::is_ascii_hexdigit),
];

/// True when `pattern` matches all of `text`: `?` one byte but `/`, `*` a run without `/`, `**` any run when alone
/// between `/`s or the ends (`**/x`, `a/**/b` match zero folders too), else a `*`; `[...]` one byte but `/`, with
/// ranges, `!`/`^` negation and `[:class:]`s; `\` the next byte. A malformed bracket matches nothing.
pub(crate) fn wildmatch(pattern: &[u8], text: &[u8]) -> bool {
    dowild(pattern, text) == Wild::Match
}

/// wildmatch.c's dowild: walks `p` against `t` one text byte at a time, `step` matching each pattern item and a `*`
/// run handed to `star`. Text running out before the pattern is AbortAll.
fn dowild(p: &[u8], t: &[u8]) -> Wild {
    let (mut pi, mut ti) = (0, 0);
    while let Some(&p_ch) = p.get(pi) {
        if p_ch == b'*' {
            return star(p, pi, &t[ti..]);
        }
        let Some(&t_ch) = t.get(ti) else { return Wild::AbortAll };
        match step(p, pi, t_ch) {
            Ok(n) => pi += n,
            Err(w) => return w,
        }
        ti += 1;
    }
    answer(ti == t.len())
}

/// The one pattern item at `p[pi]` (not a `*`) against the text byte `t_ch`: Ok(the item's length in `p`) when it
/// matches, else the answer to return (NoMatch, or AbortAll for a malformed bracket).
fn step(p: &[u8], pi: usize, t_ch: u8) -> Result<usize, Wild> {
    match p[pi] {
        b'\\' => (p.get(pi + 1) == Some(&t_ch)).then_some(2).ok_or(Wild::NoMatch),
        b'?' => (t_ch != b'/').then_some(1).ok_or(Wild::NoMatch),
        b'[' => bracket(&p[pi + 1..], t_ch).map(|close| close + 2),
        p_ch => (p_ch == t_ch).then_some(1).ok_or(Wild::NoMatch),
    }
}

/// Match when `matched`, else NoMatch.
fn answer(matched: bool) -> Wild {
    if matched { Wild::Match } else { Wild::NoMatch }
}

/// The `*` run starting at `p[pi]`, against the rest of the text `t`; star_arm decides each text position's try.
fn star(p: &[u8], pi: usize, t: &[u8]) -> Wild {
    let end = pi + p[pi..].iter().take_while(|&&c| c == b'*').count();
    let rest = &p[end..];
    let match_slash = stands_alone(p, pi, end);
    if match_slash && rest.first() == Some(&b'/') && dowild(&rest[1..], t) == Wild::Match {
        return Wild::Match;
    }
    let Some(&next) = rest.first() else { return answer(match_slash || !t.contains(&b'/')) };
    if !match_slash && next == b'/' {
        return t.iter().position(|&c| c == b'/').map_or(Wild::NoMatch, |slash| dowild(rest, &t[slash..]));
    }
    (0..t.len()).find_map(|ti| star_arm(dowild(rest, &t[ti..]), match_slash, t[ti] == b'/')).unwrap_or(Wild::AbortAll)
}

/// True when the `*` run `p[pi..end]` is two or more stars standing alone: after the start or a `/`, and before the
/// end, a `/` or an escaped `/`.
fn stands_alone(p: &[u8], pi: usize, end: usize) -> bool {
    let after = &p[end..];
    end - pi > 1
        && (pi == 0 || p[pi - 1] == b'/')
        && (after.is_empty() || after[0] == b'/' || after.starts_with(b"\\/"))
}

/// The bracket expression whose body starts at `p[0]` (just after its `[`), against `t_ch`: Ok(the index of its
/// closing `]` in `p`) when it matches, Err(NoMatch) when not, Err(AbortAll) when it is malformed.
fn bracket(p: &[u8], t_ch: u8) -> Result<usize, Wild> {
    let negated = matches!(p.first(), Some(b'!' | b'^'));
    let mut i = usize::from(negated);
    let (mut prev, mut matched) = (None, false);
    loop {
        let (hit, item_prev, next) = bracket_item(p, i, t_ch, prev)?;
        matched |= hit;
        prev = item_prev;
        i = next;
        if *p.get(i).ok_or(Wild::AbortAll)? == b']' {
            break;
        }
    }
    if matched == negated || t_ch == b'/' { Err(Wild::NoMatch) } else { Ok(i) }
}

/// One item of a bracket body at `p[i]`: (whether it holds `t_ch`, the byte a following `-` ranges from, the index
/// of the next item). `prev` is the byte this item may range from.
fn bracket_item(p: &[u8], i: usize, t_ch: u8, prev: Option<u8>) -> Result<(bool, Option<u8>, usize), Wild> {
    let item = *p.get(i).ok_or(Wild::AbortAll)?;
    let next = p.get(i + 1).copied();
    match item {
        b'\\' => {
            let lit = next.ok_or(Wild::AbortAll)?;
            Ok((t_ch == lit, Some(lit), i + 2))
        }
        b'-' if prev.is_some() && next.is_some_and(|c| c != b']') => {
            let (hi, last) = match next {
                Some(b'\\') => (*p.get(i + 2).ok_or(Wild::AbortAll)?, i + 2),
                _ => (p[i + 1], i + 1),
            };
            Ok((prev.is_some_and(|lo| (lo..=hi).contains(&t_ch)), None, last + 1))
        }
        b'[' if next == Some(b':') => class_item(p, i, t_ch),
        _ => Ok((t_ch == item, Some(item), i + 1)),
    }
}

/// A `[:name:]` item at `p[i]`, as `bracket_item` answers; without `:]` before the next `]` the `[` is a plain byte.
fn class_item(p: &[u8], i: usize, t_ch: u8) -> Result<(bool, Option<u8>, usize), Wild> {
    let start = i + 2;
    let close = start + p[start..].iter().position(|&c| c == b']').ok_or(Wild::AbortAll)?;
    if close == start || p[close - 1] != b':' {
        return Ok((t_ch == b'[', Some(b'['), i + 1));
    }
    let name = &p[start..close - 1];
    let (_, test) = CLASSES.iter().find(|(known, _)| *known == name).ok_or(Wild::AbortAll)?;
    Ok((test(&t_ch), None, close + 1))
}
