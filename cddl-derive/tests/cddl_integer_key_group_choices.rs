use ciborium::Value;

// A group choice whose alternatives use integer literal keys, as in RFC 9052
// COSE headers (`? (5 => bstr // 6 => bstr)`), next to other integer and text
// keys.

fn to_cbor<T: serde::Serialize>(value: &T) -> Vec<u8> {
  let mut buf = Vec::new();
  ciborium::into_writer(value, &mut buf).unwrap();
  buf
}

fn from_value<T: serde::de::DeserializeOwned>(value: &Value) -> T {
  ciborium::from_reader(to_cbor(value).as_slice()).unwrap()
}

fn as_value<T: serde::Serialize>(value: &T) -> Value {
  ciborium::from_reader(to_cbor(value).as_slice()).unwrap()
}

fn sorted(v: Value) -> Value {
  match v {
    Value::Map(mut entries) => {
      entries.sort_by(|a, b| format!("{:?}", a.0).cmp(&format!("{:?}", b.0)));
      Value::Map(entries)
    }
    other => other,
  }
}

cddl_derive::cddl_typegen!("tests/fixtures/integer_key_group_choices.cddl");

fn int(n: u64) -> Value {
  Value::Integer(n.into())
}

#[test]
fn each_alternative_round_trips() {
  for key in [5, 6] {
    let input = Value::Map(vec![
      (int(1), Value::Integer((-7i64).into())),
      ("label".into(), "x".into()),
      (int(key), Value::Bytes(vec![1, 2, 3])),
    ]);
    let headers: Headers = from_value(&input);
    assert_eq!(sorted(as_value(&headers)), sorted(input), "key {key}");
  }
}

#[test]
fn absent_choice_round_trips() {
  let input = Value::Map(vec![(int(1), Value::Integer(3.into()))]);
  let headers: Headers = from_value(&input);
  assert_eq!(as_value(&headers), input);
}

#[test]
fn both_alternatives_at_once_are_rejected() {
  let input = Value::Map(vec![
    (int(5), Value::Bytes(vec![1])),
    (int(6), Value::Bytes(vec![2])),
  ]);
  let result: Result<Headers, _> = ciborium::from_reader(to_cbor(&input).as_slice());
  assert!(result.is_err());
}

#[test]
fn wildcard_entries_do_not_take_group_keys() {
  let input = Value::Map(vec![
    (int(5), Value::Bytes(vec![1, 2])),
    ("custom".into(), Value::Bool(true)),
  ]);
  let headers: OpenHeaders = from_value(&input);
  assert_eq!(headers.entries.len(), 1);
  assert!(headers.open_headers_group1.is_some());
  assert_eq!(sorted(as_value(&headers)), sorted(input));
}
