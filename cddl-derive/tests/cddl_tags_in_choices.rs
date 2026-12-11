use ciborium::Value;

// A tagged type (here `tdate`, tag 0) inside a type choice or a group choice
// must be written with its tag and read back from tagged CBOR. serde's
// untagged and flatten support buffers values in a representation that can't
// hold a CBOR tag, so these types decode CBOR through `ciborium::Value`.

const DATE: &str = "2020-02-11T09:30:00Z";

fn tdate() -> Value {
  Value::Tag(0, Box::new(Value::Text(DATE.into())))
}

fn to_cbor<T: serde::Serialize>(value: &T) -> Vec<u8> {
  let mut buf = Vec::new();
  ciborium::into_writer(value, &mut buf).unwrap();
  buf
}

fn from_value<T: serde::de::DeserializeOwned>(value: Value) -> T {
  ciborium::from_reader(to_cbor(&value).as_slice()).unwrap()
}

fn as_value<T: serde::Serialize>(value: &T) -> Value {
  ciborium::from_reader(to_cbor(value).as_slice()).unwrap()
}

mod whole_file {
  use super::*;

  cddl_derive::cddl_typegen!("tests/fixtures/tags_in_choices.cddl");

  #[test]
  fn tagged_type_choice_round_trips() {
    let when: When = from_value(tdate());
    assert!(matches!(&when, When::Tdate(v) if v == DATE), "{when:?}");
    assert_eq!(as_value(&when), tdate());

    let map = Value::Map(vec![("value".into(), tdate())]);
    let when: When = from_value(map.clone());
    assert!(!matches!(when, When::Tdate(_)), "{when:?}");
    assert_eq!(as_value(&when), map);
  }

  #[test]
  fn tagged_group_choice_round_trips() {
    let exact = Value::Map(vec![("name".into(), "x".into()), ("when".into(), tdate())]);
    let action: Action = from_value(exact.clone());
    assert_eq!(as_value(&action), exact);

    let range = Value::Map(vec![("name".into(), "x".into()), ("start".into(), tdate())]);
    let action: Action = from_value(range.clone());
    assert_eq!(as_value(&action), range);
  }

  #[test]
  fn group_choice_struct_ignores_unknown_keys() {
    let input = Value::Map(vec![
      ("name".into(), "x".into()),
      ("extra".into(), Value::Integer(1.into())),
      ("when".into(), tdate()),
    ]);
    let action: Action = from_value(input);
    let expected = Value::Map(vec![("name".into(), "x".into()), ("when".into(), tdate())]);
    assert_eq!(as_value(&action), expected);
  }

  #[test]
  fn json_is_unchanged() {
    let when: When = serde_json::from_str(&format!("\"{DATE}\"")).unwrap();
    assert_eq!(serde_json::to_string(&when).unwrap(), format!("\"{DATE}\""));

    let json = format!(r#"{{"name":"x","when":"{DATE}"}}"#);
    let action: Action = serde_json::from_str(&json).unwrap();
    assert_eq!(serde_json::to_string(&action).unwrap(), json);
  }
}

mod per_rule {
  use super::*;

  #[cddl_derive::cddl(path = "tests/fixtures/tags_in_choices.cddl", rule = "when")]
  struct When;

  #[cddl_derive::cddl(path = "tests/fixtures/tags_in_choices.cddl", rule = "time-map")]
  struct TimeMap;

  #[cddl_derive::cddl(path = "tests/fixtures/tags_in_choices.cddl", rule = "action")]
  struct Action;

  #[test]
  fn tagged_type_choice_round_trips() {
    let when: When = from_value(tdate());
    assert_eq!(as_value(&when), tdate());

    let map = Value::Map(vec![("value".into(), tdate())]);
    let when: When = from_value(map.clone());
    assert_eq!(as_value(&when), map);
  }

  #[test]
  fn tagged_group_choice_round_trips() {
    let exact = Value::Map(vec![("name".into(), "x".into()), ("when".into(), tdate())]);
    let action: Action = from_value(exact.clone());
    assert_eq!(as_value(&action), exact);
  }
}
