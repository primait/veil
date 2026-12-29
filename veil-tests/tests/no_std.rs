#![no_std]

extern crate alloc;

use core::fmt;
use veil::{Redact, Redactable};

// Keep String and format! out of scope to exercise the derives without the std prelude.
#[derive(Redact)]
struct Account {
    #[redact]
    id: Option<u32>,
}

#[derive(Redact)]
enum Event {
    #[redact(variant)]
    Login(#[redact(fixed = 3)] u32),
}

#[derive(Redactable)]
struct Token(&'static str);

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[test]
fn redact_without_std() {
    assert_eq!(
        alloc::format!("{:?}", Account { id: Some(42) }),
        "Account { id: Some(**) }"
    );
    assert_eq!(alloc::format!("{:?}", Event::Login(42)), "*****(***)");
}

#[test]
fn redactable_without_std() {
    let token = Token("abc-123");
    assert_eq!(token.redact(), "***-***");

    let mut buffer = alloc::string::String::new();
    token.redact_into(&mut buffer).unwrap();
    assert_eq!(buffer, "***-***");
}
