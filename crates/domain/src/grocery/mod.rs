use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroceryCategory {
    Produce,
    Meat,
    Dairy,
    Frozen,
    Bakery,
    CannedAndDryGoods,
    Beverages,
    Household,
    Other,
}

impl GroceryCategory {
    pub const ALL: [Self; 9] = [
        Self::Produce,
        Self::Meat,
        Self::Dairy,
        Self::Frozen,
        Self::Bakery,
        Self::CannedAndDryGoods,
        Self::Beverages,
        Self::Household,
        Self::Other,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Produce => "Produce",
            Self::Meat => "Meat",
            Self::Dairy => "Dairy",
            Self::Frozen => "Frozen",
            Self::Bakery => "Bakery",
            Self::CannedAndDryGoods => "Canned & Dry Goods",
            Self::Beverages => "Beverages",
            Self::Household => "Household",
            Self::Other => "Other",
        }
    }

    pub fn parse(value: &str) -> Result<Self, GroceryError> {
        match value {
            "Produce" => Ok(Self::Produce),
            "Meat" => Ok(Self::Meat),
            "Dairy" => Ok(Self::Dairy),
            "Frozen" => Ok(Self::Frozen),
            "Bakery" => Ok(Self::Bakery),
            "Canned & Dry Goods" => Ok(Self::CannedAndDryGoods),
            "Beverages" => Ok(Self::Beverages),
            "Household" => Ok(Self::Household),
            "Other" => Ok(Self::Other),
            _ => Err(GroceryError::InvalidCategory),
        }
    }
}

impl fmt::Display for GroceryCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroceryItemInput {
    pub name: String,
    pub quantity: Option<String>,
    pub category: Option<GroceryCategory>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroceryError {
    InvalidName,
    InvalidQuantity,
    InvalidCategory,
    InvalidNotes,
    InvalidItemId,
}

impl fmt::Display for GroceryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => f.write_str("Item name must be between 1 and 120 characters"),
            Self::InvalidQuantity => f.write_str("Quantity must be at most 40 characters"),
            Self::InvalidCategory => f.write_str("Invalid grocery category"),
            Self::InvalidNotes => f.write_str("Notes must be at most 500 characters"),
            Self::InvalidItemId => f.write_str("Invalid grocery item ID"),
        }
    }
}

impl std::error::Error for GroceryError {}

impl GroceryItemInput {
    pub fn validate(mut self) -> Result<Self, GroceryError> {
        self.name = self.name.trim().to_string();

        if self.name.is_empty() || self.name.chars().count() > 120 {
            return Err(GroceryError::InvalidName);
        }

        self.quantity = self
            .quantity
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if self
            .quantity
            .as_ref()
            .is_some_and(|value| value.chars().count() > 40)
        {
            return Err(GroceryError::InvalidQuantity);
        }

        self.notes = self
            .notes
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if self
            .notes
            .as_ref()
            .is_some_and(|value| value.chars().count() > 500)
        {
            return Err(GroceryError::InvalidNotes);
        }

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_normalizes_optional_fields() {
        let input = GroceryItemInput {
            name: "  Milk  ".to_string(),
            quantity: Some("  2 litres  ".to_string()),
            category: Some(GroceryCategory::Dairy),
            notes: Some("  Whole milk  ".to_string()),
        }
        .validate()
        .unwrap();

        assert_eq!(input.name, "Milk");
        assert_eq!(input.quantity.as_deref(), Some("2 litres"));
        assert_eq!(input.notes.as_deref(), Some("Whole milk"));
    }

    #[test]
    fn empty_optional_fields_become_none() {
        let input = GroceryItemInput {
            name: "Eggs".to_string(),
            quantity: Some("  ".to_string()),
            category: None,
            notes: Some(String::new()),
        }
        .validate()
        .unwrap();

        assert_eq!(input.quantity, None);
        assert_eq!(input.notes, None);
    }

    #[test]
    fn rejects_empty_names() {
        let input = GroceryItemInput {
            name: "   ".to_string(),
            quantity: None,
            category: None,
            notes: None,
        };

        assert_eq!(input.validate(), Err(GroceryError::InvalidName));
    }

    #[test]
    fn category_round_trips() {
        for category in GroceryCategory::ALL {
            assert_eq!(GroceryCategory::parse(category.as_str()).unwrap(), category);
        }
    }
}
