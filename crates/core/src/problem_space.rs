/// ProblemSpace is the structured representation of what a customer wants to get tattooed.
///
/// It answers: **What does the customer actually want, under what conditions?**
///
/// Every field is required and has been validated to be non-contradictory.
/// No field is optional. Missing information means invalid ProblemSpace.
#[derive(Debug, Clone)]
pub struct ProblemSpace {
    /// Identifies the customer (can be anonymous or identified).
    pub customer_id: String,

    /// What does the customer want to see on their body?
    /// Must be specific enough to generate designs (not "something cool").
    pub aesthetic_intent: String,

    /// Reference images or artists the customer admires.
    /// Helps disambiguate aesthetic preference.
    pub references: Vec<String>,

    /// Where on the body should the tattoo be placed?
    /// Must be a named body location (e.g., "outer ankle", "upper back").
    /// Not vague ("somewhere visible") or contradictory.
    pub placement: String,

    /// Skin profile: type, condition, history.
    /// Examples: fair/dark, sensitive/resilient, existing scars, existing tattoos.
    pub skin_profile: String,

    /// Budget in cents (to avoid floating point).
    /// Must be > 0. Customer's hard constraint on cost.
    pub budget_cents: u32,

    /// Available time in weeks.
    /// Customer's scheduling constraint (not relative like "soon").
    pub available_weeks: u32,

    /// Health/medical factors.
    /// Allergies, keloid history, medications, conditions that affect tattooing.
    pub health_profile: String,

    /// Explicit constraints the customer brings.
    /// Cultural, professional, religious restrictions. Can be empty if none.
    pub constraints: String,

    /// Style preference or aesthetic category.
    /// Geometric, photorealistic, watercolor, script, etc.
    /// Helps inform design generation.
    pub style_preference: String,

    /// Size preference or constraints (rough estimate).
    /// "Small" (< 2x2), "Medium" (2x2 to 4x6), "Large" (> 4x6).
    /// Can be negotiable, but stated preference is captured.
    pub size_preference: String,
}

impl ProblemSpace {
    /// Construct a new ProblemSpace with validation.
    ///
    /// Returns Ok(ProblemSpace) if all fields are valid and non-contradictory.
    /// Returns Err with specific reason if any field is invalid or contradicts another.
    pub fn new(
        customer_id: String,
        aesthetic_intent: String,
        references: Vec<String>,
        placement: String,
        skin_profile: String,
        budget_cents: u32,
        available_weeks: u32,
        health_profile: String,
        constraints: String,
        style_preference: String,
        size_preference: String,
    ) -> Result<Self, ValidationError> {
        // Individual field validation
        validate_aesthetic_intent(&aesthetic_intent)?;
        validate_placement(&placement)?;
        validate_budget(budget_cents)?;
        validate_timeline(available_weeks)?;
        validate_size_preference(&size_preference)?;
        validate_style_preference(&style_preference)?;

        // Cross-field validation (invariants)
        validate_no_contradictions(
            budget_cents,
            &style_preference,
            &size_preference,
            available_weeks,
            &placement,
        )?;

        Ok(Self {
            customer_id,
            aesthetic_intent,
            references,
            placement,
            skin_profile,
            budget_cents,
            available_weeks,
            health_profile,
            constraints,
            style_preference,
            size_preference,
        })
    }

    /// Returns the budget as dollars (for readability).
    pub fn budget_dollars(&self) -> f64 {
        self.budget_cents as f64 / 100.0
    }
}

/// Validation errors that can occur during ProblemSpace construction.
#[derive(Debug, Clone)]
pub enum ValidationError {
    /// Aesthetic intent is too vague to work with.
    VagueAestheticIntent(String),

    /// Placement is not specific enough or contradictory.
    InvalidPlacement(String),

    /// Budget is zero or missing.
    InvalidBudget(String),

    /// Timeline is vague or missing.
    InvalidTimeline(String),

    /// Size preference is not a valid category.
    InvalidSizePreference(String),

    /// Style preference is not recognized.
    InvalidStylePreference(String),

    /// Multiple fields contradict each other (e.g., low budget, high complexity).
    Contradiction(String),
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VagueAestheticIntent(msg) => write!(f, "Aesthetic intent too vague: {}", msg),
            Self::InvalidPlacement(msg) => write!(f, "Invalid placement: {}", msg),
            Self::InvalidBudget(msg) => write!(f, "Invalid budget: {}", msg),
            Self::InvalidTimeline(msg) => write!(f, "Invalid timeline: {}", msg),
            Self::InvalidSizePreference(msg) => write!(f, "Invalid size preference: {}", msg),
            Self::InvalidStylePreference(msg) => write!(f, "Invalid style preference: {}", msg),
            Self::Contradiction(msg) => write!(f, "Contradiction: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Aesthetic intent must be specific enough to inform design generation.
fn validate_aesthetic_intent(intent: &str) -> Result<(), ValidationError> {
    let intent = intent.trim();

    if intent.is_empty() {
        return Err(ValidationError::VagueAestheticIntent(
            "Aesthetic intent cannot be empty".to_string(),
        ));
    }

    // Reject common vague phrases
    let vague_phrases = ["something cool", "whatever", "i don't know", "surprise me"];
    if vague_phrases.iter().any(|phrase| intent.to_lowercase().contains(phrase)) {
        return Err(ValidationError::VagueAestheticIntent(
            "Intent is too vague. Be specific: what subject? what mood? what style?".to_string(),
        ));
    }

    // Must be at least somewhat specific
    if intent.len() < 10 {
        return Err(ValidationError::VagueAestheticIntent(
            "Intent is too short to be specific. Describe what you want to see.".to_string(),
        ));
    }

    Ok(())
}

/// Placement must be a named body location, not vague.
fn validate_placement(placement: &str) -> Result<(), ValidationError> {
    let placement = placement.trim().to_lowercase();

    if placement.is_empty() {
        return Err(ValidationError::InvalidPlacement(
            "Placement cannot be empty".to_string(),
        ));
    }

    // Reject vague placements
    let vague_placements = ["somewhere", "anywhere", "idk", "to be decided", "not sure"];
    if vague_placements.iter().any(|p| placement.contains(p)) {
        return Err(ValidationError::InvalidPlacement(
            "Placement too vague. Name the specific body location.".to_string(),
        ));
    }

    // Known valid placements (non-exhaustive, but a guard against typos)
    let valid_placements = [
        "forearm", "arm", "upper arm", "bicep", "wrist", "hand", "finger",
        "chest", "upper chest", "lower chest", "ribcage", "side",
        "back", "upper back", "lower back", "spine",
        "shoulder", "shoulder blade",
        "thigh", "calf", "shin", "ankle", "foot", "toe",
        "neck", "behind ear", "ear",
        "stomach", "abdomen",
    ];

    if !valid_placements.iter().any(|p| placement.contains(p)) {
        return Err(ValidationError::InvalidPlacement(
            format!("'{}' is not a recognized placement. Be specific: ankle, forearm, etc.", placement),
        ));
    }

    Ok(())
}

/// Budget must be a positive amount.
fn validate_budget(budget_cents: u32) -> Result<(), ValidationError> {
    if budget_cents == 0 {
        return Err(ValidationError::InvalidBudget(
            "Budget cannot be zero. Tattoos have a minimum cost.".to_string(),
        ));
    }

    // Sanity check: budget over $100k is unrealistic
    if budget_cents > 10_000_000 {
        return Err(ValidationError::InvalidBudget(
            "Budget seems unrealistically high. Double-check the amount.".to_string(),
        ));
    }

    Ok(())
}

/// Timeline must be a concrete number of weeks, not vague.
fn validate_timeline(weeks: u32) -> Result<(), ValidationError> {
    if weeks == 0 {
        return Err(ValidationError::InvalidTimeline(
            "Timeline cannot be zero weeks. Provide a concrete timeframe.".to_string(),
        ));
    }

    // Sanity check: 5+ year wait is unusual
    if weeks > 260 {
        return Err(ValidationError::InvalidTimeline(
            "Timeline over 5 years is unusual. Confirm this is correct.".to_string(),
        ));
    }

    Ok(())
}

/// Size preference must be a valid category.
fn validate_size_preference(size: &str) -> Result<(), ValidationError> {
    let valid_sizes = ["small", "medium", "large"];
    if !valid_sizes.contains(&size.to_lowercase().as_str()) {
        return Err(ValidationError::InvalidSizePreference(
            "Size must be 'small', 'medium', or 'large'.".to_string(),
        ));
    }
    Ok(())
}

/// Style preference must be recognized.
fn validate_style_preference(style: &str) -> Result<(), ValidationError> {
    let valid_styles = [
        "geometric", "photorealistic", "watercolor", "script", "tribal",
        "minimalist", "abstract", "realism", "line art", "neo-traditional",
    ];

    if !valid_styles.contains(&style.to_lowercase().as_str()) {
        return Err(ValidationError::InvalidStylePreference(
            format!(
                "'{}' is not a recognized style. Try: geometric, photorealistic, watercolor, script, etc.",
                style
            ),
        ));
    }

    Ok(())
}

/// Check for contradictions between fields.
fn validate_no_contradictions(
    budget_cents: u32,
    style: &str,
    size: &str,
    available_weeks: u32,
    placement: &str,
) -> Result<(), ValidationError> {
    let budget_dollars = budget_cents as f64 / 100.0;
    let style = style.to_lowercase();
    let size = size.to_lowercase();
    let placement = placement.to_lowercase();

    // Photorealistic + large + low budget = contradiction
    if style == "photorealistic" && size == "large" && budget_dollars < 500.0 {
        return Err(ValidationError::Contradiction(
            format!(
                "Photorealistic + large size requires budget > $500. Current: ${:.2}. \
                 Options: (1) reduce size, (2) simplify style, (3) increase budget.",
                budget_dollars
            ),
        ));
    }

    // High-detail styles + very tight timeline = contradiction
    if (style == "photorealistic" || style == "realism") && available_weeks < 4 {
        return Err(ValidationError::Contradiction(
            format!(
                "Photorealistic/realism styles need multi-session healing time (4+ weeks). \
                 Your timeline: {} weeks. Options: (1) extend timeline, (2) choose a simpler style.",
                available_weeks
            ),
        ));
    }

    // Ankle + photorealistic + small budget = contradiction
    if placement.contains("ankle") && style == "photorealistic" && budget_dollars < 400.0 {
        return Err(ValidationError::Contradiction(
            format!(
                "Photorealistic on ankle is challenging and costly ($400+ minimum). \
                 Your budget: ${:.2}. Options: (1) choose different placement, (2) increase budget, (3) simplify style.",
                budget_dollars
            ),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_problem_space() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala with fine lines".to_string(),
            vec![],
            "outer ankle".to_string(),
            "fair skin, no scars".to_string(),
            50000, // $500
            12,    // 12 weeks
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_ok());
        let ps = result.unwrap();
        assert_eq!(ps.budget_dollars(), 500.0);
    }

    #[test]
    fn test_vague_aesthetic_intent() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "something cool".to_string(),
            vec![],
            "ankle".to_string(),
            "fair".to_string(),
            50000,
            12,
            "none".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::VagueAestheticIntent(_) => (),
            e => panic!("Expected VagueAestheticIntent, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_placement() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "somewhere on my body".to_string(),
            "fair".to_string(),
            50000,
            12,
            "none".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_zero_budget() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "ankle".to_string(),
            "fair".to_string(),
            0, // Invalid: zero
            12,
            "none".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_contradiction_photorealistic_low_budget() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Photorealistic portrait".to_string(),
            vec![],
            "forearm".to_string(),
            "fair".to_string(),
            20000, // $200 - too low for photorealistic + large
            12,
            "none".to_string(),
            "".to_string(),
            "photorealistic".to_string(),
            "large".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(_) => (),
            e => panic!("Expected Contradiction, got {:?}", e),
        }
    }

    #[test]
    fn test_contradiction_photorealistic_tight_timeline() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Photorealistic portrait".to_string(),
            vec![],
            "chest".to_string(),
            "fair".to_string(),
            80000, // $800 - budget is fine
            2,     // 2 weeks - too tight for photorealistic
            "none".to_string(),
            "".to_string(),
            "photorealistic".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(msg) => {
                assert!(msg.contains("4+ weeks"));
                assert!(msg.contains("2 weeks"));
            }
            e => panic!("Expected Contradiction with timeline info, got {:?}", e),
        }
    }

    #[test]
    fn test_contradiction_ankle_photorealistic_low_budget() {
        let result = ProblemSpace::new(
            "customer_001".to_string(),
            "Photorealistic face on ankle".to_string(),
            vec![],
            "ankle".to_string(),
            "fair".to_string(),
            25000, // $250 - too low for photorealistic on ankle
            8,
            "none".to_string(),
            "".to_string(),
            "photorealistic".to_string(),
            "medium".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ValidationError::Contradiction(msg) => {
                assert!(msg.contains("ankle"));
                assert!(msg.contains("$250"));
            }
            e => panic!("Expected Contradiction with ankle/budget info, got {:?}", e),
        }
    }
}
