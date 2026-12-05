use crate::{FromScanf, advanced::*};

/// A parser that can be reused to parse multiple inputs.
///
/// This type is typically created via [`sscanf_parser`](crate::sscanf_parser). Though it can be constructed directly,
/// for example for custom types.
///
/// ### Caveats
/// - Types that borrow from the input (like `&str`) must share the same lifetime across all inputs. To parse
///   inputs with different lifetimes, create multiple `Parser` instances.
pub struct Parser<'input, T> {
    regex: regex_automata::meta::Regex,
    match_tree_template: MatchTreeTemplate,
    parse_fn: Box<dyn Fn(Match<'_, 'input>) -> Option<T> + Send + Sync>,
}

impl<'input, T> Parser<'input, T> {
    /// Create a new parser around type `T`.
    ///
    /// For a single input, use the convenience function [`sscanf::parse`](crate::parse).
    ///
    /// This type is mostly used if you need to cache the parser for multiple uses.
    pub fn new() -> Self
    where
        T: FromScanf<'input>,
    {
        Self::with_options(Default::default())
    }

    /// Create a new parser around type `T` with the given format options.
    pub fn with_options(options: FormatOptions) -> Self
    where
        T: FromScanf<'input>,
    {
        let matcher = T::get_matcher(&options);
        let parse_fn = move |match_tree: Match<'_, 'input>| T::from_match(match_tree, &options);
        Self::from_matcher(matcher, parse_fn)
    }

    /// Create a parser directly from a `Matcher`.
    ///
    /// Prefer [`Parser::new`], which constructs the matcher and parser from `T` to ensure consistency.
    /// This method is exposed for situations without a single `T`, like the `sscanf!` macro.
    #[track_caller]
    pub fn from_matcher(
        matcher: Matcher,
        parse_fn: impl Fn(Match<'_, 'input>) -> Option<T> + 'static + Send + Sync,
    ) -> Self {
        let (regex, match_tree_template) = matcher.into_regex();
        Self {
            regex,
            match_tree_template,
            parse_fn: Box::new(parse_fn),
        }
    }

    /// Parse the given input string into a value of type `T`.
    pub fn parse(&self, input: &'input str) -> Option<T> {
        let mut captures = self.regex.create_captures();
        self.regex.captures(input, &mut captures);
        let match_tree = Match::new(
            &self.match_tree_template,
            &captures,
            input,
            captures.get_group(0)?,
            Context::Root.into(),
        );
        (self.parse_fn)(match_tree)
    }
}

impl<'input, T: FromScanf<'input>> Default for Parser<'input, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> std::fmt::Debug for Parser<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(&format!("Parser<{}>", std::any::type_name::<T>()))
            .field("regex", &self.regex)
            .field("match_tree_template", &self.match_tree_template)
            .finish()
    }
}
