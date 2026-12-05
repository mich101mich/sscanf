use super::CacheEntry;
use crate::advanced::Matcher;

use std::{cell::RefCell, rc::Rc};

/// A cache to store the compiled regex of a sscanf matcher.
///
/// ### Design choices
///
/// The vast majority of users (>99.9%) use sscanf in its simplest form: A format string containing 1-4 numbers or
/// similar basic types.
///
/// Before the 0.5.0 update, those users were benefiting from sscanf caching its regex in a lazy_static, allowing
/// repeated calls in e.g. loops or functions without recompiling the regex each time.
///
/// This was removed in 0.5.0, since statics can't access generics from the surrounding scope, so a sscanf call
/// in a generic function would have given the wrong result when called with a different type.
///
/// While the 0.5.0 changes greatly benefit the power users and make the code far more maintainable, they ultimately
/// make the performance worse for the vast majority of users, who do not care about the internals of sscanf.
///
/// To mitigate this, we introduce a call site cache that stores the compiled regex for one or more types. The key
/// to differentiating by type without needing the generic type in the static is to split the sscanf pipeline.
///
/// The current pipeline looks something like this:
/// 1. Call T::get_matcher to get a Matcher instance
/// 2. Compile the Matcher into a regex
/// 3. Use the regex to match the input string and extract the capture groups
/// 4. Call T::from_match to convert the capture groups into the desired type
///
/// Steps 1. and 4. are type-specific and thus need to be run on every call.\
/// Steps 3. and 4. are input-specific and thus need to be run on every call.
///
/// The key observation is that the Matcher type itself uniquely determines the regex **and** is independent of the
/// desired type and input string, meaning we can use it in our caching mechanism.
///
/// Thus, the new pipeline looks like this:
/// 1. Call T::get_matcher to get a Matcher instance
/// 2. Check the call site cache for a compiled regex corresponding to the Matcher
///    1. If not found, compile the Matcher into a regex and store it in the cache
///    2. If found, use the cached regex
/// 3. Use the regex to match the input string and extract the capture groups
/// 4. Call T::from_match to convert the capture groups into the desired type
#[derive(Debug, Default)]
pub struct ParserCache {
    inner: RefCell<[Option<Rc<CacheEntry>>; 10]>,
}

impl ParserCache {
    /// Creates a new, empty `ParserCache`.
    pub const fn new() -> Self {
        Self {
            inner: RefCell::new([const { None }; 10]),
        }
    }

    pub(super) fn get_entry(&self, matcher: &Matcher) -> Option<Rc<CacheEntry>> {
        self.inner
            .borrow()
            .iter()
            .flatten()
            .find(|entry| entry.matcher == *matcher)
            .map(Rc::clone)
    }

    pub(super) fn put_entry(&self, entry: Rc<CacheEntry>) {
        let mut cache = self.inner.borrow_mut();
        for slot in cache.iter_mut() {
            if let Some(existing) = slot {
                if existing.matcher == entry.matcher {
                    return; // Entry already exists, no need to insert
                }
            } else {
                // Empty slot found, insert the new entry here
                *slot = Some(entry);
                return;
            }
        }
        // The cache is full. There is nothing we can do but dropping the entry.
        // This is the sad slow path, where the regex is recompiling on every call.
        // We could mitigate this by having an unlimited cache, but that will cause its own issues.
        // Namely, since the get_matcher is user code, a user might (accidentally or maliciously) generate an endless
        // number of unique matchers, causing unbounded memory that is being held by static references.
    }
}
