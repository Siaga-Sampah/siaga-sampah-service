use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Clone, Copy, Deserialize, Validate, ToSchema)]
pub struct PaginationQuery {
    #[serde(default = "default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    #[serde(default = "default_per_page")]
    #[validate(range(min = 1, max = 100))]
    pub per_page: u32,
}

impl Default for PaginationQuery {
    fn default() -> Self {
        Self {
            page: default_page(),
            per_page: default_per_page(),
        }
    }
}

impl PaginationQuery {
    pub const fn limit(&self) -> i64 {
        self.per_page as i64
    }

    pub fn offset(&self) -> i64 {
        i64::from(self.page.saturating_sub(1)) * i64::from(self.per_page)
    }
}

pub fn default_page() -> u32 {
    1
}

pub fn default_per_page() -> u32 {
    20
}

#[cfg(test)]
mod tests {
    use validator::Validate as _;

    use super::PaginationQuery;

    #[test]
    fn deserializes_with_defaults() {
        let query: PaginationQuery = serde_json::from_str("{}").expect("defaults");
        assert_eq!(query.page, 1);
        assert_eq!(query.per_page, 20);
        assert_eq!(query.offset(), 0);
    }

    #[test]
    fn rejects_out_of_range_values() {
        let zero_page = PaginationQuery {
            page: 0,
            per_page: 20,
        };
        assert!(zero_page.validate().is_err());

        let too_large = PaginationQuery {
            page: 1,
            per_page: 101,
        };
        assert!(too_large.validate().is_err());
    }

    #[test]
    fn computes_limit_and_offset() {
        let query = PaginationQuery {
            page: 3,
            per_page: 25,
        };
        assert_eq!(query.limit(), 25);
        assert_eq!(query.offset(), 50);
    }
}
