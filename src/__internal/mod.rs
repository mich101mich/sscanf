use crate::{
    CompiledParser,
    advanced::{Match, Matcher},
};

use std::{cell::Cell, rc::Rc, thread::LocalKey};

use regex_automata::util::captures::Captures;

mod parser_cache;
pub use parser_cache::ParserCache;

#[track_caller]
pub fn sscanf_parse_impl<'input, T>(
    input: &'input str,
    matcher: Matcher,
    parser: impl Fn(Match<'_, 'input>) -> Option<T>,
    parser_cache: &'static LocalKey<ParserCache>,
) -> Option<T> {
    let cache = parser_cache.with(|cache| cache.get_entry(&matcher));

    let cache = if let Some(cache) = cache {
        // manual option matching to get track_caller when CacheEntry::from_matcher panics
        cache
    } else {
        let entry = Rc::new(CacheEntry::from_matcher(matcher));
        parser_cache.with(|cache| cache.put_entry(Rc::clone(&entry)));
        entry
    };

    let mut captures = cache.take_captures();

    let match_tree = cache.parser.match_captures(input, &mut captures)?;

    let ret = parser(match_tree);

    cache.put_captures(captures);

    ret
}

struct CacheEntry {
    matcher: Matcher,
    parser: CompiledParser,
    captures: Cell<Option<Captures>>,
}

impl CacheEntry {
    #[track_caller]
    fn from_matcher(matcher: Matcher) -> Self {
        let (regex, match_tree_template) = matcher.to_regex_and_template();
        let captures = regex.create_captures();
        Self {
            parser: CompiledParser {
                regex,
                match_tree_template,
            },
            matcher,
            captures: Cell::new(Some(captures)),
        }
    }

    fn take_captures(&self) -> Captures {
        self.captures
            .take()
            .unwrap_or_else(|| self.parser.regex.create_captures())
    }

    fn put_captures(&self, captures: Captures) {
        self.captures.set(Some(captures));
    }
}

impl std::fmt::Debug for CacheEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CacheEntry")
            .field("matcher", &self.matcher)
            .field("parser", &self.parser)
            .finish()
    }
}
