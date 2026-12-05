use super::*;

use crate::advanced::{NumberFormatOption, NumberPrefixPolicy};

use regex_syntax::hir::*;

use std::borrow::Cow;

impl Matcher {
    #[track_caller]
    pub(crate) fn into_regex(self: Matcher) -> (regex_automata::meta::Regex, MatchTreeTemplate) {
        // We need to re-index the capture groups. Capture group 0 is the whole match, so our matchers
        // should start at 1. However, since our outermost Matcher is itself the whole match, we assign it
        // to group 0 but then remove it again after compilation.
        let mut capture_index = 0;
        let (capture, match_tree_template) = self.compile(&mut capture_index);

        // Remove the outermost capture group since it is identical to the whole match.
        let hir = *capture.sub;
        capture_index -= 1;

        // Ensure we match the entire input string (equivalent to adding `^` and `$` around the regex)
        let hir = Hir::concat(vec![Hir::look(Look::Start), hir, Hir::look(Look::End)]);

        if hir.properties().explicit_captures_len() != capture_index {
            // Since we manually re-indexed the capture groups, this should never happen
            panic!(
                "sscanf: Internal Error: Matcher has mismatched number of capture groups! Expected {capture_index}, got {}",
                hir.properties().explicit_captures_len()
            );
        }

        let regex = regex_automata::meta::Regex::builder()
            .build_from_hir(&hir)
            .expect("sscanf: Failed to compile regex from Matcher");
        // Since build_from_hir doesn't need to parse the regex from text, there are only very few reasons for it to
        // fail. These are:
        // - Size limits being exceeded (hard error, usually from terrible/malicious custom regex)
        // - Conflicting capture indices (we index them ourselves, so this should never happen)
        // - Internal errors in regex-automata (the regex crate is very well tested, so this should never happen)

        (regex, match_tree_template)
    }

    #[track_caller]
    pub(crate) fn compile(self, capture_index: &mut usize) -> (Capture, MatchTreeTemplate) {
        let index = *capture_index;
        *capture_index += 1;
        let (hir, kind) = match self {
            Matcher::Regex(RegexMatcher { source }) => {
                let mut hir = source.into_hir();
                let start_index = *capture_index;
                compile_raw(&mut hir, capture_index);
                let end_index = *capture_index;
                (hir, MatchTreeKind::Regex(start_index..end_index))
            }
            Matcher::Seq(matchers) => {
                let mut hirs = vec![];
                let mut children = vec![];
                for matcher in matchers {
                    match matcher {
                        MatchPart::Matcher(matcher) => {
                            let (capture, child_index) = matcher.compile(capture_index);
                            hirs.push(Hir::capture(capture));
                            children.push(Some(child_index));
                        }
                        MatchPart::Regex(RegexPart { source }) => {
                            let mut hir = match regex_syntax::parse(&source) {
                                Ok(hir) => hir,
                                Err(e) => panic!("invalid regex passed to MatchPart::regex: {e}"),
                            };
                            strip_captures(&mut hir);
                            hirs.push(hir);
                            children.push(None);
                        }
                        MatchPart::Literal(Cow::Owned(s)) => {
                            let hir = Hir::literal(s.into_bytes().into_boxed_slice());
                            hirs.push(hir);
                            children.push(None);
                        }
                        MatchPart::Literal(Cow::Borrowed(s)) => {
                            let hir = Hir::literal(s.as_bytes());
                            hirs.push(hir);
                            children.push(None);
                        }
                    }
                }
                (Hir::concat(hirs), MatchTreeKind::Seq(children))
            }
            Matcher::Alt(matchers) => {
                let (hirs, children) = matchers
                    .into_iter()
                    .map(|m| m.compile(capture_index))
                    .map(|(capture, child_index)| (Hir::capture(capture), child_index))
                    .unzip();
                (Hir::alternation(hirs), MatchTreeKind::Alt(children))
            }
            Matcher::Optional(matcher) => {
                let (capture, child_index) = matcher.compile(capture_index);
                let hir = optional(Hir::capture(capture));
                (hir, MatchTreeKind::Optional(Box::new(child_index)))
            }
        };
        let capture = Capture {
            index: u32::try_from(index).expect("capture index overflowed u32"),
            name: None,
            sub: Box::new(hir),
        };
        (capture, MatchTreeTemplate { index, kind })
    }
}

impl RegexMatcherSource {
    #[track_caller]
    fn into_hir(self) -> Hir {
        #[track_caller]
        fn parse(regex: &str, error_prefix: &str) -> Hir {
            match regex_syntax::parse(regex) {
                Ok(hir) => hir,
                Err(e) => panic!("sscanf: {error_prefix}: {e}"),
            }
        }

        match self {
            RegexMatcherSource::MatcherFromRegex(regex) => {
                parse(&regex, "Invalid regex passed to Matcher::from_regex")
            }
            RegexMatcherSource::FromScanfSimple { regex, implementer } => parse(
                regex,
                &format!("Invalid REGEX on FromScanfSimple of type {implementer}"),
            ),
            RegexMatcherSource::Integer {
                bits,
                signed,
                options,
            } => integer_get_hir(bits, signed, options),

            RegexMatcherSource::Char => Hir::dot(Dot::AnyChar),
            RegexMatcherSource::AnyStr => Hir::repetition(Repetition {
                min: 1,
                max: None,
                greedy: false,
                sub: Box::new(Hir::dot(Dot::AnyChar)),
            }),
        }
    }
}

fn optional(inner: Hir) -> Hir {
    // regex_syntax uses a repetition for optional groups
    Hir::repetition(Repetition {
        min: 0,
        max: Some(1),
        greedy: true,
        sub: Box::new(inner),
    })
}

/// Re-assign capture indices in an existing HIR.
///
/// This is an (undocumented) flaw in the regex_syntax crate. It assumes that an HIR was created from a single call
/// to the parser, with continuous capture indices. But when composing HIRs from multiple sources like we do,
/// this assumption doesn't hold. So we need to re-assign the capture indices to ensure they follow the requirements.\
/// These are:
/// - Capture indices must be unique
/// - Capture indices must be in the range 1..=N where N is the number of capture groups
///
/// Within those constraints we could arrange them however we want, but the combination requires all indices to be
/// present, so it makes sense to just assign them sequentially.
fn compile_raw(hir: &mut Hir, capture_index: &mut usize) {
    if hir.properties().explicit_captures_len() == 0 {
        return; // No captures to process
    }
    let kind = std::mem::replace(hir, Hir::empty()).into_kind();
    use regex_syntax::hir::HirKind;
    match kind {
        HirKind::Capture(mut capture) => {
            capture.index = u32::try_from(*capture_index).expect("capture index overflowed u32");
            *capture_index += 1;

            capture.name = None; // We don't use named captures

            compile_raw(&mut capture.sub, capture_index);
            *hir = Hir::capture(capture);
        }
        HirKind::Repetition(mut repetition) => {
            compile_raw(&mut repetition.sub, capture_index);
            *hir = Hir::repetition(repetition);
        }
        HirKind::Concat(mut hirs) => {
            for sub_hir in &mut hirs {
                compile_raw(sub_hir, capture_index);
            }
            *hir = Hir::concat(hirs);
        }
        HirKind::Alternation(mut hirs) => {
            for sub_hir in &mut hirs {
                compile_raw(sub_hir, capture_index);
            }
            *hir = Hir::alternation(hirs);
        }
        HirKind::Empty | HirKind::Literal(_) | HirKind::Class(_) | HirKind::Look(_) => {
            // None of these can contain any captures, but we checked at the start that there are captures present => contradiction
            unreachable!(
                r#"sscanf internal error: Encountered capture-free regex containing captures.
Please report this as a bug.
Offender: {kind:?}"#,
            );
        }
    }
}

/// Remove all capture groups from an HIR.
fn strip_captures(hir: &mut Hir) {
    if hir.properties().explicit_captures_len() == 0 {
        return; // Already no captures
    }
    let kind = std::mem::replace(hir, Hir::empty()).into_kind();
    use regex_syntax::hir::HirKind;
    match kind {
        HirKind::Capture(capture) => {
            let mut sub_hir = *capture.sub;
            strip_captures(&mut sub_hir);
            *hir = sub_hir;
        }

        HirKind::Repetition(mut repetition) => {
            strip_captures(&mut repetition.sub);
            *hir = Hir::repetition(repetition);
        }
        HirKind::Concat(mut hirs) => {
            for sub_hir in &mut hirs {
                strip_captures(sub_hir);
            }
            *hir = Hir::concat(hirs);
        }
        HirKind::Alternation(mut hirs) => {
            for sub_hir in &mut hirs {
                strip_captures(sub_hir);
            }
            *hir = Hir::alternation(hirs);
        }
        HirKind::Empty | HirKind::Literal(_) | HirKind::Class(_) | HirKind::Look(_) => {
            // None of these can contain any captures, but we checked at the start that there are captures present => contradiction
            unreachable!(
                r#"sscanf internal error: Encountered capture-free regex containing captures.
Please report this as a bug.
Offender: {kind:?}"#,
            );
        }
    }
}

fn integer_get_hir(bits: u32, signed: bool, options: NumberFormatOption) -> Hir {
    fn cl(c: char) -> ClassUnicodeRange {
        ClassUnicodeRange::new(c, c)
    }

    // The final regex is:
    // sign prefix ( [ possible_chars ] { 1, num_digits } )
    // - "sign" matches an optional sign, either '+' or '-'
    // - "prefix" matches the prefix, if any
    // - "(...)" creates a capture group for the number itself
    //   - "[possible_chars]" matches one of the possible characters for the given radix
    //   - "{1,num_digits}" means repeat the previous character class one to `num_digits` times
    let mut regex = vec![];

    regex.push(optional(if signed {
        Hir::class(Class::Unicode(ClassUnicode::new([cl('-'), cl('+')]))) // "[-+]?"
    } else {
        Hir::literal(b"+".as_slice()) // "\\+?"
    }));

    fn make_prefix(lower: char) -> Hir {
        let zero = Hir::literal(b"0".as_slice());

        let upper = lower.to_ascii_uppercase();
        let specifier = Hir::class(Class::Unicode(ClassUnicode::new([cl(lower), cl(upper)])));

        Hir::concat(vec![zero, specifier])
    }

    let prefix = match options {
        NumberFormatOption::Binary(policy) => Some(('b', policy)),
        NumberFormatOption::Octal(policy) => Some(('o', policy)),
        NumberFormatOption::Decimal => None,
        NumberFormatOption::Hexadecimal(policy) => Some(('x', policy)),
        NumberFormatOption::Other(_) => None,
    };
    if let Some((lower, policy)) = prefix {
        match policy {
            NumberPrefixPolicy::Forbidden => {}
            NumberPrefixPolicy::Optional => regex.push(optional(make_prefix(lower))),
            NumberPrefixPolicy::Required => regex.push(make_prefix(lower)),
        }
    }

    // possible characters for digits
    let radix = options.to_number();
    let possible_chars = if radix <= 10 {
        // "0-{radix - 1}"
        let range = ClassUnicodeRange::new('0', (b'0' + radix as u8 - 1) as char);
        Hir::class(Class::Unicode(ClassUnicode::new([range])))
    } else {
        // "0-9a-{'a' + radix - 1 - 10}"
        let number_range = ClassUnicodeRange::new('0', '9');
        let last_letter_offset = radix as u8 - 1 - 10;
        let letter_range = ClassUnicodeRange::new('a', (b'a' + last_letter_offset) as char);
        let upper_letter_range = ClassUnicodeRange::new('A', (b'A' + last_letter_offset) as char);
        Hir::class(Class::Unicode(ClassUnicode::new([
            number_range,
            letter_range,
            upper_letter_range,
        ])))
    };

    let num_digits = if radix == 2 {
        bits
    } else {
        // digit conversion:   num_digits_in_base_a = num_digits_in_base_b * log(b) / log(a)
        // where log can be any type of logarithm. Since binary is base 2 and log_2(2) = 1,
        // we can use log_2 to simplify the math
        f32::ceil(bits as f32 / f32::log2(radix as f32)) as u32
    };

    let digit_matcher = Hir::repetition(Repetition {
        min: 1,
        max: Some(num_digits),
        greedy: true,
        sub: Box::new(possible_chars),
    });
    let digit_matcher = Hir::capture(Capture {
        index: 0, // will be overwritten by matcher compilation
        name: None,
        sub: Box::new(digit_matcher),
    });
    regex.push(digit_matcher);

    Hir::concat(regex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_captures() {
        let regex = "(a)|([b-d](e\\.f)?)";
        let mut hir = regex_syntax::parse(regex).unwrap();
        strip_captures(&mut hir);
        assert_eq!(hir.properties().explicit_captures_len(), 0);
        let hir_str = hir.to_string();
        assert_eq!(hir_str, "(?:a|(?:[b-d](?:e\\.f)?))");

        strip_captures(&mut hir); // Stripping again should do nothing
        assert_eq!(hir.properties().explicit_captures_len(), 0);
        assert_eq!(hir.to_string(), hir_str);
    }
}
