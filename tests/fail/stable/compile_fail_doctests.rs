fn main() {
    ///// lib.rs: crate docs
    use sscanf::sscanf;
    sscanf!("", "Too many placeholders: {}{}{}", usize);
    //~         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ more placeholders than types provided:
    //~                                          --> stable/compile_fail_doctests.rs:3:43
    //~                                           |
    //~                                         3 | "Too many placeholders: {}{}{}"
    //~                                           |                           ^^
    //~         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ more placeholders than types provided:
    //~                                          --> stable/compile_fail_doctests.rs:3:45
    //~                                           |
    //~                                         3 | "Too many placeholders: {}{}{}"
    //~                                           |                             ^^

    ///// macros.rs: sscanf_with_regex!
    use sscanf::sscanf_with_regex;
    let input = "...";
    sscanf_with_regex!(input, r"a(b{usize}c)+d"); // won't work, because the regex is split into "a(b", "c)+d" and the placeholder {usize}
    //~                       ^^^^^^^^^^^^^^^^^ invalid regex syntax in literal part: regex parse error:
    //~                                             a(b
    //~                                              ^
    //~                                         error: unclosed group:
    //~                                          --> stable/compile_fail_doctests.rs:4:33
    //~                                           |
    //~                                         4 | r"a(b{usize}c)+d"
    //~                                           |   ^^^

    ///// macros.rs: sscanf!
    // borrow from a temporary value: does not work
    use sscanf::sscanf;
    let result: &str = sscanf!(String::from("hello"), "{str}").unwrap();
    //~                        ^^^^^^^^^^^^^^^^^^^^^ error: temporary value dropped while borrowed
    //~                                              label: creates a temporary value which is freed while still in use

    ///// from_scanf.rs: FromScanf
    #[derive(sscanf::FromScanf)]
    #[sscanf("{first} {last}")]
    struct Name<'a, 'b> {
        first: &'a str,
        last: &'b str,
    }
    // ...same impl setup as above...
    let parsed;
    {
        let input = String::from("John Doe"); // locally owned string
        parsed = sscanf::sscanf!(input, "{Name}").unwrap();
        //~                      ^^^^^ error: `input` does not live long enough
        //~                            label: borrowed value does not live long enough
        // input is dropped here
    }
    println!("{} {}", parsed.first, parsed.last); // use after drop

    ////////////////////////////////////////////////////////////////////////////////
}
