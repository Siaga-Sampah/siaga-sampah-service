use serde::{Deserialize, Deserializer};

/// Distinguishes an omitted field (`None`) from an explicit `null` (`Some(None)`)
/// and a value (`Some(Some(value))`) in PATCH bodies.
pub fn double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::double_option;

    #[derive(Debug, Deserialize)]
    struct Patch {
        #[serde(default, deserialize_with = "double_option")]
        name: Option<Option<String>>,
    }

    #[test]
    fn distinguishes_omitted_null_and_value() {
        let omitted: Patch = serde_json::from_str("{}").expect("omitted");
        assert_eq!(omitted.name, None);

        let cleared: Patch = serde_json::from_str(r#"{"name": null}"#).expect("null");
        assert_eq!(cleared.name, Some(None));

        let set: Patch = serde_json::from_str(r#"{"name": "Budi"}"#).expect("value");
        assert_eq!(set.name, Some(Some("Budi".to_owned())));
    }
}
