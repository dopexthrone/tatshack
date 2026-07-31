/// ArtistSearchCriteria is what a customer provides when searching for an artist.
///
/// It answers: **What is the customer looking for in an artist?**
///
/// Every field is required and has been validated to be non-contradictory.
/// No field is optional. Missing or vague information means invalid ArtistSearchCriteria.
#[derive(Debug, Clone)]
pub struct ArtistSearchCriteria {
    /// Identifies the customer (can be anonymous or identified).
    pub customer_id: String,

    /// Tattoo styles the customer is interested in.
    /// Examples: "geometric", "watercolor", "photorealistic", "minimalist", etc.
    /// Must have at least one style preference.
    pub style_preferences: Vec<String>,

    /// Minimum budget in cents (customer's lower bound).
    /// Must be > 0. Represents minimum they're willing to spend.
    pub budget_range_min_cents: u32,

    /// Maximum budget in cents (customer's upper bound).
    /// Must be >= min budget. Represents maximum they're willing to spend.
    pub budget_range_max_cents: u32,

    /// Available time in weeks before they want the tattoo.
    /// Customer's scheduling constraint. Must be > 0.
    pub timeline_weeks: u32,

    /// Where on the body they want the tattoo.
    /// Must be a named body location (e.g., "outer ankle", "upper back").
    /// Not vague ("somewhere visible") or contradictory.
    pub placement_type: String,

    /// Customer's experience level with tattoos.
    /// Categories: "first-time", "experienced", "very-experienced".
    /// Affects artist recommendation (e.g., first-timer might need patience).
    pub experience_level: String,

    /// Geographic preference for the studio/artist location.
    /// Can be city name, region, or "remote" (willing to travel).
    /// Not empty or vague.
    pub geographic_preference: String,
}

impl ArtistSearchCriteria {
    /// Construct a new ArtistSearchCriteria with validation.
    ///
    /// Returns Ok(ArtistSearchCriteria) if all fields are valid and non-contradictory.
    /// Returns Err with specific reason if any field is invalid or contradicts another.
    pub fn new(
        customer_id: String,
        style_preferences: Vec<String>,
        budget_range_min_cents: u32,
        budget_range_max_cents: u32,
        timeline_weeks: u32,
        placement_type: String,
        experience_level: String,
        geographic_preference: String,
    ) -> Result<Self, ValidationError> {
        // Individual field validation
        validate_style_preferences(&style_preferences)?;
        validate_budget_range(budget_range_min_cents, budget_range_max_cents)?;
        validate_timeline(timeline_weeks)?;
        validate_placement_type(&placement_type)?;
        validate_experience_level(&experience_level)?;
        validate_geographic_preference(&geographic_preference)?;

        // Cross-field validation (invariants)
        validate_no_contradictions(
            budget_range_min_cents,
            budget_range_max_cents,
            timeline_weeks,
            &style_preferences,
        )?;

        Ok(Self {
            customer_id,
            style_preferences,
            budget_range_min_cents,
            budget_range_max_cents,
            timeline_weeks,
            placement_type,
            experience_level,
            geographic_preference,
        })
    }

    /// Returns the minimum budget as dollars (for readability).
    pub fn budget_min_dollars(&self) -> f64 {
        self.budget_range_min_cents as f64 / 100.0
    }

    /// Returns the maximum budget as dollars (for readability).
    pub fn budget_max_dollars(&self) -> f64 {
        self.budget_range_max_cents as f64 / 100.0
    }

    /// Returns the budget range as a formatted string.
    pub fn budget_range_display(&self) -> String {
        format!(
            "${:.2} - ${:.2}",
            self.budget_min_dollars(),
            self.budget_max_dollars()
        )
    }
}

/// Validation errors that can occur during ArtistSearchCriteria construction.
#[derive(Debug, Clone)]
pub enum ValidationError {
    /// No style preferences provided or contains invalid values.
    EmptyStylePreferences(String),

    /// Style preference contains unrecognized or invalid value.
    InvalidStylePreference(String),

    /// Budget range is invalid or contradictory.
    InvalidBudgetRange(String),

    /// Timeline is zero or missing.
    InvalidTimeline(String),

    /// Placement is not specific enough or contradictory.
    InvalidPlacementType(String),

    /// Experience level is not recognized.
    InvalidExperienceLevel(String),

    /// Geographic preference is empty or vague.
    InvalidGeographicPreference(String),

    /// Multiple fields contradict each other (e.g., complex style + 1 week timeline).
    Contradiction(String),
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyStylePreferences(msg) => write!(f, "Empty style preferences: {}", msg),
            Self::InvalidStylePreference(msg) => write!(f, "Invalid style preference: {}", msg),
            Self::InvalidBudgetRange(msg) => write!(f, "Invalid budget range: {}", msg),
            Self::InvalidTimeline(msg) => write!(f, "Invalid timeline: {}", msg),
            Self::InvalidPlacementType(msg) => write!(f, "Invalid placement type: {}", msg),
            Self::InvalidExperienceLevel(msg) => write!(f, "Invalid experience level: {}", msg),
            Self::InvalidGeographicPreference(msg) => {
                write!(f, "Invalid geographic preference: {}", msg)
            }
            Self::Contradiction(msg) => write!(f, "Contradiction: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Style preferences must be non-empty and contain recognized styles.
fn validate_style_preferences(preferences: &[String]) -> Result<(), ValidationError> {
    if preferences.is_empty() {
        return Err(ValidationError::EmptyStylePreferences(
            "Customer must specify at least one style preference".to_string(),
        ));
    }

    let recognized_styles = [
        "geometric",
        "photorealistic",
        "watercolor",
        "script",
        "tribal",
        "minimalist",
        "abstract",
        "realism",
        "line art",
        "neo-traditional",
        "traditional",
        "blackwork",
        "dotwork",
        "fineline",
        "illustrative",
        "surrealism",
        "japanese",
        "oriental",
    ];

    for style in preferences {
        let style_lower = style.to_lowercase();
        if !recognized_styles.iter().any(|s| s == &style_lower) {
            return Err(ValidationError::InvalidStylePreference(format!(
                "'{}' is not a recognized style. Try: geometric, photorealistic, watercolor, script, minimalist, etc.",
                style
            )));
        }
    }

    Ok(())
}

/// Budget range must have min > 0, max >= min, and reasonable bounds.
fn validate_budget_range(min_cents: u32, max_cents: u32) -> Result<(), ValidationError> {
    if min_cents == 0 {
        return Err(ValidationError::InvalidBudgetRange(
            "Minimum budget cannot be zero. Tattoos have a minimum cost.".to_string(),
        ));
    }

    if max_cents < min_cents {
        return Err(ValidationError::InvalidBudgetRange(
            "Maximum budget must be >= minimum budget.".to_string(),
        ));
    }

    // Sanity check: budget over $100k is unrealistic
    if max_cents > 10_000_000 {
        return Err(ValidationError::InvalidBudgetRange(
            "Maximum budget seems unrealistically high. Double-check the amount.".to_string(),
        ));
    }

    Ok(())
}

/// Timeline must be a concrete number of weeks, not zero.
fn validate_timeline(weeks: u32) -> Result<(), ValidationError> {
    if weeks == 0 {
        return Err(ValidationError::InvalidTimeline(
            "Timeline cannot be zero weeks. Provide a concrete timeframe.".to_string(),
        ));
    }

    // Sanity check: 5+ year wait is unusual but possible
    if weeks > 260 {
        return Err(ValidationError::InvalidTimeline(
            "Timeline over 5 years is unusual. Confirm this is correct.".to_string(),
        ));
    }

    Ok(())
}

/// Placement must be a named body location, not vague.
fn validate_placement_type(placement: &str) -> Result<(), ValidationError> {
    let placement = placement.trim().to_lowercase();

    if placement.is_empty() {
        return Err(ValidationError::InvalidPlacementType(
            "Placement cannot be empty".to_string(),
        ));
    }

    // Reject vague placements
    let vague_placements = ["somewhere", "anywhere", "idk", "to be decided", "not sure"];
    if vague_placements.iter().any(|p| placement.contains(p)) {
        return Err(ValidationError::InvalidPlacementType(
            "Placement too vague. Name the specific body location.".to_string(),
        ));
    }

    // Known valid placements (non-exhaustive, but a guard against typos)
    let valid_placements = [
        "forearm",
        "arm",
        "upper arm",
        "bicep",
        "wrist",
        "hand",
        "finger",
        "chest",
        "upper chest",
        "lower chest",
        "ribcage",
        "side",
        "back",
        "upper back",
        "lower back",
        "spine",
        "shoulder",
        "shoulder blade",
        "thigh",
        "calf",
        "shin",
        "ankle",
        "foot",
        "toe",
        "neck",
        "behind ear",
        "ear",
        "stomach",
        "abdomen",
        "hip",
        "outer ankle",
        "inner ankle",
        "outer thigh",
        "inner thigh",
    ];

    if !valid_placements.iter().any(|p| placement.contains(p)) {
        return Err(ValidationError::InvalidPlacementType(
            format!(
                "'{}' is not a recognized placement. Be specific: ankle, forearm, chest, etc.",
                placement
            ),
        ));
    }

    Ok(())
}

/// Experience level must be recognized.
fn validate_experience_level(level: &str) -> Result<(), ValidationError> {
    let valid_levels = ["first-time", "experienced", "very-experienced"];
    if !valid_levels.contains(&level.to_lowercase().as_str()) {
        return Err(ValidationError::InvalidExperienceLevel(
            "Experience level must be 'first-time', 'experienced', or 'very-experienced'."
                .to_string(),
        ));
    }
    Ok(())
}

/// Geographic preference must not be empty or vague.
fn validate_geographic_preference(preference: &str) -> Result<(), ValidationError> {
    let preference = preference.trim();

    if preference.is_empty() {
        return Err(ValidationError::InvalidGeographicPreference(
            "Geographic preference cannot be empty".to_string(),
        ));
    }

    // Reject extremely vague preferences
    let vague_preferences = ["anywhere", "idk", "not sure", "to be decided"];
    if vague_preferences.iter().any(|p| preference.to_lowercase().contains(p)) {
        return Err(ValidationError::InvalidGeographicPreference(
            "Geographic preference too vague. Specify city, region, or 'remote'.".to_string(),
        ));
    }

    Ok(())
}

/// Check for contradictions between fields.
fn validate_no_contradictions(
    budget_min_cents: u32,
    budget_max_cents: u32,
    timeline_weeks: u32,
    style_preferences: &[String],
) -> Result<(), ValidationError> {
    let budget_max_dollars = budget_max_cents as f64 / 100.0;
    let style_names: Vec<String> = style_preferences.iter().map(|s| s.to_lowercase()).collect();

    // High-complexity styles + very tight timeline = contradiction
    let high_complexity_styles = ["photorealistic", "realism", "japanese", "oriental"];
    let has_high_complexity = high_complexity_styles
        .iter()
        .any(|style| style_names.iter().any(|s| s.contains(style)));

    if has_high_complexity && timeline_weeks < 4 {
        return Err(ValidationError::Contradiction(
            "High-complexity styles (photorealistic, realism, Japanese) need multi-session \
             healing time (4+ weeks). Options: (1) extend timeline, (2) choose a simpler style."
                .to_string(),
        ));
    }

    // Photorealistic + very low budget = contradiction
    if style_names.iter().any(|s| s.contains("photorealistic")) && budget_max_dollars < 300.0 {
        return Err(ValidationError::Contradiction(
            "Photorealistic tattoos require significant budget ($300+). \
             Options: (1) increase budget, (2) choose a simpler style."
                .to_string(),
        ));
    }

    // Budget range makes no sense: max is much lower than min
    let budget_min_dollars = budget_min_cents as f64 / 100.0;
    if budget_max_dollars < budget_min_dollars * 1.5 && budget_min_cents > 5000 {
        // Only flag if min is high and range is very tight
        // This is a soft warning, not a hard error
        // Removed: users might want exact budget
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_artist_search_criteria() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string(), "minimalist".to_string()],
            10000,  // $100
            50000,  // $500
            12,     // 12 weeks
            "outer ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_ok());
        let criteria = result.unwrap();
        assert_eq!(criteria.budget_min_dollars(), 100.0);
        assert_eq!(criteria.budget_max_dollars(), 500.0);
    }

    #[test]
    fn test_empty_style_preferences() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec![],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::EmptyStylePreferences(_) => (),
            e => panic!("Expected EmptyStylePreferences, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_style_preference() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["xyz-invalid-style".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidStylePreference(_) => (),
            e => panic!("Expected InvalidStylePreference, got {:?}", e),
        }
    }

    #[test]
    fn test_zero_budget_min() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            0, // Invalid: zero
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidBudgetRange(_) => (),
            e => panic!("Expected InvalidBudgetRange, got {:?}", e),
        }
    }

    #[test]
    fn test_budget_max_less_than_min() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            50000,
            10000, // max < min
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidBudgetRange(_) => (),
            e => panic!("Expected InvalidBudgetRange, got {:?}", e),
        }
    }

    #[test]
    fn test_unrealistic_budget() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            11_000_000, // > $100k
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_zero_timeline() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            0, // Invalid: zero
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidTimeline(_) => (),
            e => panic!("Expected InvalidTimeline, got {:?}", e),
        }
    }

    #[test]
    fn test_excessive_timeline() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            261, // > 5 years
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_empty_placement() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidPlacementType(_) => (),
            e => panic!("Expected InvalidPlacementType, got {:?}", e),
        }
    }

    #[test]
    fn test_vague_placement() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "somewhere on my body".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidPlacementType(_) => (),
            e => panic!("Expected InvalidPlacementType, got {:?}", e),
        }
    }

    #[test]
    fn test_unrecognized_placement() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "xyz-place".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_experience_level() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "somewhat-experienced".to_string(), // Invalid
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidExperienceLevel(_) => (),
            e => panic!("Expected InvalidExperienceLevel, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_geographic_preference() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::InvalidGeographicPreference(_) => (),
            e => panic!("Expected InvalidGeographicPreference, got {:?}", e),
        }
    }

    #[test]
    fn test_vague_geographic_preference() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "anywhere".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_valid_remote_preference() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "remote".to_string(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_contradiction_photorealistic_low_budget() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["photorealistic".to_string()],
            5000,
            20000, // $200 max - too low for photorealistic
            12,
            "forearm".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(_) => (),
            e => panic!("Expected Contradiction, got {:?}", e),
        }
    }

    #[test]
    fn test_contradiction_photorealistic_short_timeline() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["photorealistic".to_string()],
            10000,
            100000,
            1, // 1 week - too short
            "forearm".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(_) => (),
            e => panic!("Expected Contradiction, got {:?}", e),
        }
    }

    #[test]
    fn test_contradiction_japanese_short_timeline() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["japanese".to_string()],
            10000,
            100000,
            2, // 2 weeks - too short
            "back".to_string(),
            "experienced".to_string(),
            "Tokyo".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_budget_range_display() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["geometric".to_string()],
            10000,
            50000,
            12,
            "ankle".to_string(),
            "first-time".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_ok());
        let criteria = result.unwrap();
        assert_eq!(criteria.budget_range_display(), "$100.00 - $500.00");
    }

    #[test]
    fn test_multiple_style_preferences() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec![
                "geometric".to_string(),
                "minimalist".to_string(),
                "line art".to_string(),
            ],
            10000,
            50000,
            12,
            "forearm".to_string(),
            "experienced".to_string(),
            "Seattle, WA".to_string(),
        );

        assert!(result.is_ok());
        let criteria = result.unwrap();
        assert_eq!(criteria.style_preferences.len(), 3);
    }

    #[test]
    fn test_experienced_customer() {
        let result = ArtistSearchCriteria::new(
            "customer_002".to_string(),
            vec!["realism".to_string(), "photorealistic".to_string()],
            50000,
            200000,
            8,
            "upper back".to_string(),
            "very-experienced".to_string(),
            "Los Angeles, CA".to_string(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_small_simple_tattoo() {
        let result = ArtistSearchCriteria::new(
            "customer_003".to_string(),
            vec!["minimalist".to_string()],
            5000,
            15000,
            4,
            "wrist".to_string(),
            "first-time".to_string(),
            "New York, NY".to_string(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_case_insensitive_validation() {
        let result = ArtistSearchCriteria::new(
            "customer_001".to_string(),
            vec!["GEOMETRIC".to_string(), "Minimalist".to_string()],
            10000,
            50000,
            12,
            "Outer Ankle".to_string(),
            "FIRST-TIME".to_string(),
            "Portland, OR".to_string(),
        );

        assert!(result.is_ok());
    }
}
