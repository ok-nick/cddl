use serde_json::json;

// An inline map as a type choice alternative is a variant carrying a
// generated struct, so map values decode and keep their fields.

fn round_trip<T: serde::Serialize + serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
  let decoded: T = serde_json::from_value(value.clone()).unwrap();
  assert_eq!(serde_json::to_value(&decoded).unwrap(), value);

  let mut cbor = Vec::new();
  ciborium::into_writer(&value, &mut cbor).unwrap();
  let decoded: T = ciborium::from_reader(cbor.as_slice()).unwrap();
  let mut reencoded = Vec::new();
  ciborium::into_writer(&decoded, &mut reencoded).unwrap();
  assert_eq!(reencoded, cbor);
  decoded
}

mod whole_file {
  use super::*;

  cddl_derive::cddl_typegen!("tests/fixtures/inline_map_choices.cddl");

  #[test]
  fn inline_map_alternative_round_trips() {
    let t: T = round_trip(json!({ "value": "x" }));
    assert!(matches!(&t, T::Value(map) if map.value == "x"), "{t:?}");
    let t: T = round_trip(json!("x"));
    assert!(matches!(t, T::Tstr(_)));
  }

  #[test]
  fn distinct_inline_maps_stay_distinct() {
    let pair: Pair = round_trip(json!({ "a": 1 }));
    assert!(matches!(pair, Pair::A(_)), "{pair:?}");
    let pair: Pair = round_trip(json!({ "b": "x" }));
    assert!(matches!(pair, Pair::B(_)), "{pair:?}");
  }
}

mod per_rule {
  use super::*;

  #[cddl_derive::cddl(path = "tests/fixtures/inline_map_choices.cddl", rule = "t")]
  struct T;

  #[test]
  fn inline_map_alternative_round_trips() {
    let _: T = round_trip(json!({ "value": "x" }));
    let _: T = round_trip(json!("x"));
  }
}
