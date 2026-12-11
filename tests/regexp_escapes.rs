#![cfg(feature = "std")]
#![cfg(feature = "cbor")]
#![cfg(not(target_arch = "wasm32"))]

use cddl::validator::{format_regex, validate_cbor_from_slice};

fn validate(cddl: &str, value: &str) -> Result<(), String> {
  let mut cbor = Vec::new();
  ciborium::into_writer(&value, &mut cbor).unwrap();
  validate_cbor_from_slice(cddl, &cbor, None).map_err(|e| e.to_string())
}

#[test]
fn letter_escapes_keep_their_backslash() {
  assert_eq!(format_regex(r"^\w+\s\d\b$").unwrap(), r"^\w+\s\d\b$");
  assert_eq!(format_regex(r"\p{L}\W\S\D").unwrap(), r"\p{L}\W\S\D");
}

#[test]
fn escaped_punctuation_is_unescaped_unless_it_is_a_metacharacter() {
  assert_eq!(
    format_regex(r"https?:\/\/a\.b\=c\:d").unwrap(),
    r"https?://a\.b=c:d"
  );
  assert_eq!(format_regex(r"\\w").unwrap(), r"\\w");
}

#[test]
fn class_escapes_match_in_the_validator() {
  validate(r#"a = tstr .regexp "^\\w+$""#, "ab").unwrap();
  validate(r#"a = tstr .regexp "^a\\sb$""#, "a b").unwrap();
  validate(r#"a = tstr .regexp "^\\d+$""#, "12").unwrap();
  assert!(validate(r#"a = tstr .regexp "^\\w+$""#, "a b").is_err());
}
