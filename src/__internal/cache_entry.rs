use regex_automata::util::captures::Captures;

use std::cell::Cell;

use crate::CompiledParser;

use crate::advanced::Matcher;

pub(crate) struct CacheEntry {
    pub(crate) matcher: Matcher,
    pub(crate) parser: CompiledParser,
    pub(crate) captures: Cell<Option<Captures>>,
}

impl CacheEntry {
    #[track_caller]
    pub(crate) fn from_matcher(matcher: Matcher) -> Self {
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

    pub(crate) fn take_captures(&self) -> Captures {
        self.captures
            .take()
            .unwrap_or_else(|| self.parser.regex.create_captures())
    }

    pub(crate) fn put_captures(&self, captures: Captures) {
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
