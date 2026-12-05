//! Internal utilities for the `sscanf` crate. Public since they are used by the sscanf_macro generated code.

use crate::advanced::{Match, Matcher};

use std::{rc::Rc, thread::LocalKey};

mod cache_entry;
mod parser_cache;
use cache_entry::CacheEntry;
pub use parser_cache::ParserCache;

/// Internal implementation of the `sscanf` parsing logic.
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
