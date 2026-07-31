/// HealingOutcome: Immutable final assessment of tattoo healing result.
///
/// It answers: **What is the final healed state? Was the tattoo successful?**
///
/// HealingOutcome is an immutable final assessment record that documents the complete
/// healing journey from session completion to full healing maturation. It captures the
/// final state of the tattoo including color saturation, line definition, customer
/// satisfaction, and any permanent issues. This entity serves as the authoritative
/// conclusion for quality assessment and touch-up planning decisions.
///
/// Completeness Rules:
/// - All IDs must be non-empty
/// - final_assessment_date must be valid ISO 8601, in the past
/// - days_to_full_healing >= 0
/// - color_saturation must be valid (light/medium/heavy/overworked)
/// - line_definition must be valid (soft/crisp/blurry/lost)
/// - customer_satisfaction must be valid descriptor
/// - if final_result is Failed, permanent_issues must be non-empty
/// - created_at is hardcoded (ISO 8601)
/// - Immutable after creation
use std::fmt;

/// Describes the final result of the tattoo healing process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalResult {
    /// Healed perfectly, no issues at all
    Success,
    /// Healed well, minor issues present but acceptable
    SuccessWithMinorIssues,
    /// Healed but with noticeable issues, may need touch-up
    Compromised,
    /// Failed healing, significant issues, requires intervention
    Failed,
}

impl fmt::Display for FinalResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FinalResult::Success => write!(f, "Success"),
            FinalResult::SuccessWithMinorIssues => write!(f, "SuccessWithMinorIssues"),
            FinalResult::Compromised => write!(f, "Compromised"),
            FinalResult::Failed => write!(f, "Failed"),
        }
    }
}

impl FinalResult {
    /// Parse FinalResult from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "success" => Ok(FinalResult::Success),
            "success_with_minor_issues" | "successwithminorissues" => {
                Ok(FinalResult::SuccessWithMinorIssues)
            }
            "compromised" => Ok(FinalResult::Compromised),
            "failed" => Ok(FinalResult::Failed),
            other => Err(format!("Invalid final result: {}", other)),
        }
    }
}

/// HealingOutcome: Immutable final assessment of tattoo healing.
#[derive(Debug, Clone)]
pub struct HealingOutcome {
    /// Unique outcome ID
    id: String,

    /// Reference to HealingProfile
    healing_profile_id: String,

    /// Reference to booking
    booking_id: String,

    /// ISO 8601 date when final assessment was made
    final_assessment_date: String,

    /// Total days from session to full healing
    days_to_full_healing: u32,

    /// Final result of healing
    final_result: FinalResult,

    /// Color saturation: light/medium/heavy/overworked
    color_saturation: String,

    /// Line quality: soft/crisp/blurry/lost
    line_definition: String,

    /// Customer satisfaction level
    customer_satisfaction: String,

    /// Whether touch-up is recommended
    touch_up_recommended: bool,

    /// List of any permanent issues (scars, fading, color shift, etc.)
    permanent_issues: Vec<String>,

    /// Final assessment notes
    notes: String,

    /// Hardcoded creation timestamp (ISO 8601)
    created_at: String,
}

/// Error type for HealingOutcome operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealingOutcomeError {
    /// Outcome ID is empty or invalid
    InvalidId(String),

    /// Healing profile ID is empty or invalid
    InvalidHealingProfileId(String),

    /// Booking ID is empty or invalid
    InvalidBookingId(String),

    /// Assessment date is invalid or in the future
    InvalidAssessmentDate(String),

    /// Color saturation is invalid
    InvalidColorSaturation(String),

    /// Line definition is invalid
    InvalidLineDefinition(String),

    /// Customer satisfaction is invalid
    InvalidSatisfaction(String),

    /// Failed result requires permanent issues to be non-empty
    FailedWithoutIssues(String),
}

impl fmt::Display for HealingOutcomeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealingOutcomeError::InvalidId(msg) => write!(f, "InvalidId: {}", msg),
            HealingOutcomeError::InvalidHealingProfileId(msg) => {
                write!(f, "InvalidHealingProfileId: {}", msg)
            }
            HealingOutcomeError::InvalidBookingId(msg) => write!(f, "InvalidBookingId: {}", msg),
            HealingOutcomeError::InvalidAssessmentDate(msg) => {
                write!(f, "InvalidAssessmentDate: {}", msg)
            }
            HealingOutcomeError::InvalidColorSaturation(msg) => {
                write!(f, "InvalidColorSaturation: {}", msg)
            }
            HealingOutcomeError::InvalidLineDefinition(msg) => {
                write!(f, "InvalidLineDefinition: {}", msg)
            }
            HealingOutcomeError::InvalidSatisfaction(msg) => {
                write!(f, "InvalidSatisfaction: {}", msg)
            }
            HealingOutcomeError::FailedWithoutIssues(msg) => {
                write!(f, "FailedWithoutIssues: {}", msg)
            }
        }
    }
}

impl std::error::Error for HealingOutcomeError {}

/// Helper to validate ISO 8601 date format (YYYY-MM-DD).
fn validate_iso8601_date(date_str: &str) -> Result<(), HealingOutcomeError> {
    let trimmed = date_str.trim();
    if trimmed.len() != 10 {
        return Err(HealingOutcomeError::InvalidAssessmentDate(
            format!("Date must be YYYY-MM-DD format, got: {}", date_str),
        ));
    }

    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 {
        return Err(HealingOutcomeError::InvalidAssessmentDate(
            format!("Invalid date format: {}", date_str),
        ));
    }

    let year: u32 = parts[0]
        .parse()
        .map_err(|_| HealingOutcomeError::InvalidAssessmentDate(
            format!("Invalid year in date: {}", date_str),
        ))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| HealingOutcomeError::InvalidAssessmentDate(
            format!("Invalid month in date: {}", date_str),
        ))?;
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| HealingOutcomeError::InvalidAssessmentDate(
            format!("Invalid day in date: {}", date_str),
        ))?;

    if !(1..=12).contains(&month) {
        return Err(HealingOutcomeError::InvalidAssessmentDate(
            format!("Month must be 1-12, got: {}", month),
        ));
    }

    // Validate day against calendar rules
    let max_day_for_month = if month == 2 {
        let is_leap = year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100));
        if is_leap { 29 } else { 28 }
    } else if [4, 6, 9, 11].contains(&month) {
        30
    } else {
        31
    };

    if !(1..=max_day_for_month).contains(&day) {
        return Err(HealingOutcomeError::InvalidAssessmentDate(
            format!(
                "Day must be 1-{} for month {}, got: {}",
                max_day_for_month, month, day
            ),
        ));
    }

    // Reject dates >= "2026-07-31" (current time)
    if trimmed >= "2026-07-31" {
        return Err(HealingOutcomeError::InvalidAssessmentDate(
            format!(
                "Date {} is in the future or current day (past events only)",
                date_str
            ),
        ));
    }

    Ok(())
}

/// Helper to validate color saturation.
fn validate_color_saturation(saturation: &str) -> Result<(), HealingOutcomeError> {
    let lower = saturation.trim().to_lowercase();
    if !["light", "medium", "heavy", "overworked"].contains(&lower.as_str()) {
        return Err(HealingOutcomeError::InvalidColorSaturation(
            format!(
                "Color saturation must be light/medium/heavy/overworked, got: {}",
                saturation
            ),
        ));
    }
    Ok(())
}

/// Helper to validate line definition.
fn validate_line_definition(definition: &str) -> Result<(), HealingOutcomeError> {
    let lower = definition.trim().to_lowercase();
    if !["soft", "crisp", "blurry", "lost"].contains(&lower.as_str()) {
        return Err(HealingOutcomeError::InvalidLineDefinition(
            format!(
                "Line definition must be soft/crisp/blurry/lost, got: {}",
                definition
            ),
        ));
    }
    Ok(())
}

/// Helper to validate customer satisfaction.
fn validate_satisfaction(satisfaction: &str) -> Result<(), HealingOutcomeError> {
    let lower = satisfaction.trim().to_lowercase();
    let valid_values = [
        "very_unsatisfied",
        "unsatisfied",
        "neutral",
        "satisfied",
        "very_satisfied",
    ];

    // Also accept versions without underscores
    let normalized = lower.replace(' ', "_");
    if !valid_values.contains(&normalized.as_str()) {
        return Err(HealingOutcomeError::InvalidSatisfaction(
            format!(
                "Customer satisfaction must be very_unsatisfied/unsatisfied/neutral/satisfied/very_satisfied, got: {}",
                satisfaction
            ),
        ));
    }
    Ok(())
}

impl HealingOutcome {
    /// Create a new HealingOutcome with comprehensive validation.
    pub fn new(
        id: String,
        healing_profile_id: String,
        booking_id: String,
        final_assessment_date: String,
        days_to_full_healing: u32,
        final_result: FinalResult,
        color_saturation: String,
        line_definition: String,
        customer_satisfaction: String,
        touch_up_recommended: bool,
        permanent_issues: Vec<String>,
        notes: String,
    ) -> Result<Self, HealingOutcomeError> {
        // Validate IDs
        if id.trim().is_empty() {
            return Err(HealingOutcomeError::InvalidId(
                "Outcome ID cannot be empty".to_string(),
            ));
        }

        if healing_profile_id.trim().is_empty() {
            return Err(HealingOutcomeError::InvalidHealingProfileId(
                "Healing profile ID cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(HealingOutcomeError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate dates
        validate_iso8601_date(&final_assessment_date)?;

        // Validate days to healing
        // Note: days_to_full_healing can be 0 (already fully healed at assessment)

        // Validate quality metrics
        validate_color_saturation(&color_saturation)?;
        validate_line_definition(&line_definition)?;
        validate_satisfaction(&customer_satisfaction)?;

        // Enforce constraint: Failed result requires permanent issues
        if final_result == FinalResult::Failed && permanent_issues.is_empty() {
            return Err(HealingOutcomeError::FailedWithoutIssues(
                "Failed result requires at least one permanent issue to be documented".to_string(),
            ));
        }

        Ok(Self {
            id,
            healing_profile_id,
            booking_id,
            final_assessment_date,
            days_to_full_healing,
            final_result,
            color_saturation,
            line_definition,
            customer_satisfaction,
            touch_up_recommended,
            permanent_issues,
            notes,
            created_at: "2026-07-31T00:00:00Z".to_string(),
        })
    }

    /// Determine if the tattoo was healed successfully.
    /// Returns true if result is Success OR (SuccessWithMinorIssues AND no permanent issues).
    pub fn was_healed_successfully(&self) -> bool {
        match self.final_result {
            FinalResult::Success => true,
            FinalResult::SuccessWithMinorIssues => self.permanent_issues.is_empty(),
            FinalResult::Compromised | FinalResult::Failed => false,
        }
    }

    /// Calculate overall quality score (0-100) based on saturation, line quality, and result.
    pub fn overall_quality_score(&self) -> u8 {
        let mut base_score: u8 = match self.final_result {
            FinalResult::Success => 95,
            FinalResult::SuccessWithMinorIssues => 75,
            FinalResult::Compromised => 50,
            FinalResult::Failed => 20,
        };

        // Adjust for color saturation
        let saturation_lower = self.color_saturation.trim().to_lowercase();
        let saturation_penalty = match saturation_lower.as_str() {
            "light" => 5,
            "medium" => 0,
            "heavy" => 0,
            "overworked" => 20,
            _ => 0,
        };
        base_score = base_score.saturating_sub(saturation_penalty);

        // Adjust for line definition
        let definition_lower = self.line_definition.trim().to_lowercase();
        let definition_penalty = match definition_lower.as_str() {
            "crisp" => 0,
            "soft" => 3,
            "blurry" => 10,
            "lost" => 30,
            _ => 0,
        };
        base_score = base_score.saturating_sub(definition_penalty);

        // Apply permanent issues penalty
        let issues_penalty = (self.permanent_issues.len() as u8).saturating_mul(5);
        base_score = base_score.saturating_sub(issues_penalty);

        base_score.min(100)
    }

    /// Get a human-readable summary of the final outcome.
    pub fn get_summary(&self) -> String {
        let mut summary = String::new();

        summary.push_str(&format!("Final Result: {}. ", self.final_result));
        summary.push_str(&format!(
            "Healing completed in {} days. ",
            self.days_to_full_healing
        ));

        summary.push_str(&format!(
            "Color saturation: {}. Line definition: {}. ",
            self.color_saturation, self.line_definition
        ));

        summary.push_str(&format!(
            "Customer satisfaction: {}. ",
            self.customer_satisfaction
        ));

        if !self.permanent_issues.is_empty() {
            summary.push_str(&format!(
                "Permanent issues: {}. ",
                self.permanent_issues.join(", ")
            ));
        } else {
            summary.push_str("No permanent issues. ");
        }

        if self.touch_up_recommended {
            summary.push_str("Touch-up recommended. ");
        } else {
            summary.push_str("No touch-up needed. ");
        }

        summary.push_str(&format!("Quality score: {}/100.", self.overall_quality_score()));

        summary.trim_end().to_string()
    }

    /// Get outcome ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get healing profile ID reference.
    pub fn healing_profile_id(&self) -> &str {
        &self.healing_profile_id
    }

    /// Get booking ID reference.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get final assessment date.
    pub fn final_assessment_date(&self) -> &str {
        &self.final_assessment_date
    }

    /// Get days to full healing.
    pub fn days_to_full_healing(&self) -> u32 {
        self.days_to_full_healing
    }

    /// Get final result.
    pub fn final_result(&self) -> FinalResult {
        self.final_result
    }

    /// Get color saturation.
    pub fn color_saturation(&self) -> &str {
        &self.color_saturation
    }

    /// Get line definition.
    pub fn line_definition(&self) -> &str {
        &self.line_definition
    }

    /// Get customer satisfaction.
    pub fn customer_satisfaction(&self) -> &str {
        &self.customer_satisfaction
    }

    /// Is touch-up recommended?
    pub fn touch_up_recommended(&self) -> bool {
        self.touch_up_recommended
    }

    /// Get permanent issues list.
    pub fn permanent_issues(&self) -> &[String] {
        &self.permanent_issues
    }

    /// Get assessment notes.
    pub fn notes(&self) -> &str {
        &self.notes
    }

    /// Get creation timestamp.
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============================================================================
    // Test Helpers
    // ============================================================================

    fn create_valid_outcome() -> Result<HealingOutcome, HealingOutcomeError> {
        HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Excellent healing, no complications.".to_string(),
        )
    }

    // ============================================================================
    // Valid Outcome Creation Tests
    // ============================================================================

    #[test]
    fn test_create_success_outcome() {
        let outcome = create_valid_outcome();
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.id(), "outcome_001");
        assert_eq!(o.final_result(), FinalResult::Success);
        assert!(o.was_healed_successfully());
    }

    #[test]
    fn test_create_success_with_minor_issues_no_permanent() {
        let outcome = HealingOutcome::new(
            "outcome_002".to_string(),
            "profile_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30".to_string(),
            42,
            FinalResult::SuccessWithMinorIssues,
            "light".to_string(),
            "soft".to_string(),
            "satisfied".to_string(),
            false,
            vec![],
            "Minor healing variations, acceptable.".to_string(),
        );
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.final_result(), FinalResult::SuccessWithMinorIssues);
        assert!(o.was_healed_successfully());
    }

    #[test]
    fn test_create_success_with_minor_issues_with_permanent() {
        let outcome = HealingOutcome::new(
            "outcome_003".to_string(),
            "profile_003".to_string(),
            "booking_003".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::SuccessWithMinorIssues,
            "medium".to_string(),
            "crisp".to_string(),
            "satisfied".to_string(),
            false,
            vec!["slight color fade".to_string()],
            "Healed well with minor fading.".to_string(),
        );
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.final_result(), FinalResult::SuccessWithMinorIssues);
        assert!(!o.was_healed_successfully());
    }

    #[test]
    fn test_create_compromised_outcome() {
        let outcome = HealingOutcome::new(
            "outcome_004".to_string(),
            "profile_004".to_string(),
            "booking_004".to_string(),
            "2026-07-30".to_string(),
            50,
            FinalResult::Compromised,
            "light".to_string(),
            "blurry".to_string(),
            "neutral".to_string(),
            true,
            vec!["fading".to_string(), "blurry lines".to_string()],
            "Healed but with noticeable issues.".to_string(),
        );
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.final_result(), FinalResult::Compromised);
        assert!(!o.was_healed_successfully());
        assert!(o.touch_up_recommended());
    }

    #[test]
    fn test_create_failed_outcome_requires_permanent_issues() {
        let outcome = HealingOutcome::new(
            "outcome_005".to_string(),
            "profile_005".to_string(),
            "booking_005".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec!["severe scarring".to_string(), "ink expulsion".to_string()],
            "Failed to heal properly.".to_string(),
        );
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.final_result(), FinalResult::Failed);
        assert!(!o.was_healed_successfully());
    }

    // ============================================================================
    // Invalid ID Tests
    // ============================================================================

    #[test]
    fn test_invalid_empty_outcome_id() {
        let outcome = HealingOutcome::new(
            "".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidId(_)));
        }
    }

    #[test]
    fn test_invalid_empty_healing_profile_id() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidHealingProfileId(_)));
        }
    }

    #[test]
    fn test_invalid_empty_booking_id() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidBookingId(_)));
        }
    }

    // ============================================================================
    // Invalid Date Tests
    // ============================================================================

    #[test]
    fn test_invalid_future_date() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-08-01".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidAssessmentDate(_)));
        }
    }

    #[test]
    fn test_invalid_date_format() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "07/30/2026".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidAssessmentDate(_)));
        }
    }

    #[test]
    fn test_invalid_date_invalid_month() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-13-01".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidAssessmentDate(_)));
        }
    }

    #[test]
    fn test_invalid_date_invalid_day() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-02-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidAssessmentDate(_)));
        }
    }

    // ============================================================================
    // Color Saturation Validation Tests
    // ============================================================================

    #[test]
    fn test_valid_color_saturations() {
        for saturation in &["light", "medium", "heavy", "overworked"] {
            let outcome = HealingOutcome::new(
                "outcome_001".to_string(),
                "profile_001".to_string(),
                "booking_001".to_string(),
                "2026-07-30".to_string(),
                45,
                FinalResult::Success,
                saturation.to_string(),
                "crisp".to_string(),
                "very_satisfied".to_string(),
                false,
                vec![],
                "Test".to_string(),
            );
            assert!(outcome.is_ok(), "Failed for saturation: {}", saturation);
        }
    }

    #[test]
    fn test_invalid_color_saturation() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "ultra_bright".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidColorSaturation(_)));
        }
    }

    // ============================================================================
    // Line Definition Validation Tests
    // ============================================================================

    #[test]
    fn test_valid_line_definitions() {
        for definition in &["soft", "crisp", "blurry", "lost"] {
            let outcome = HealingOutcome::new(
                "outcome_001".to_string(),
                "profile_001".to_string(),
                "booking_001".to_string(),
                "2026-07-30".to_string(),
                45,
                FinalResult::Success,
                "medium".to_string(),
                definition.to_string(),
                "very_satisfied".to_string(),
                false,
                vec![],
                "Test".to_string(),
            );
            assert!(outcome.is_ok(), "Failed for definition: {}", definition);
        }
    }

    #[test]
    fn test_invalid_line_definition() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "razor_sharp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidLineDefinition(_)));
        }
    }

    // ============================================================================
    // Customer Satisfaction Validation Tests
    // ============================================================================

    #[test]
    fn test_valid_satisfactions() {
        for satisfaction in &[
            "very_unsatisfied",
            "unsatisfied",
            "neutral",
            "satisfied",
            "very_satisfied",
        ] {
            let outcome = HealingOutcome::new(
                "outcome_001".to_string(),
                "profile_001".to_string(),
                "booking_001".to_string(),
                "2026-07-30".to_string(),
                45,
                FinalResult::Success,
                "medium".to_string(),
                "crisp".to_string(),
                satisfaction.to_string(),
                false,
                vec![],
                "Test".to_string(),
            );
            assert!(outcome.is_ok(), "Failed for satisfaction: {}", satisfaction);
        }
    }

    #[test]
    fn test_invalid_satisfaction() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "ecstatic".to_string(),
            false,
            vec![],
            "Test".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::InvalidSatisfaction(_)));
        }
    }

    // ============================================================================
    // Failed Result Constraint Tests
    // ============================================================================

    #[test]
    fn test_failed_without_permanent_issues() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec![],
            "Failed".to_string(),
        );
        assert!(outcome.is_err());
        if let Err(e) = outcome {
            assert!(matches!(e, HealingOutcomeError::FailedWithoutIssues(_)));
        }
    }

    #[test]
    fn test_failed_with_permanent_issues() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec!["severe issues".to_string()],
            "Failed".to_string(),
        );
        assert!(outcome.is_ok());
    }

    // ============================================================================
    // was_healed_successfully() Logic Tests
    // ============================================================================

    #[test]
    fn test_was_healed_successfully_success() {
        let outcome = create_valid_outcome().unwrap();
        assert!(outcome.was_healed_successfully());
    }

    #[test]
    fn test_was_healed_successfully_minor_no_permanent() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::SuccessWithMinorIssues,
            "medium".to_string(),
            "crisp".to_string(),
            "satisfied".to_string(),
            false,
            vec![],
            "Minor issues only.".to_string(),
        )
        .unwrap();
        assert!(outcome.was_healed_successfully());
    }

    #[test]
    fn test_was_healed_successfully_minor_with_permanent() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::SuccessWithMinorIssues,
            "medium".to_string(),
            "crisp".to_string(),
            "satisfied".to_string(),
            false,
            vec!["fading".to_string()],
            "Minor with permanent.".to_string(),
        )
        .unwrap();
        assert!(!outcome.was_healed_successfully());
    }

    #[test]
    fn test_was_healed_successfully_compromised() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            50,
            FinalResult::Compromised,
            "light".to_string(),
            "blurry".to_string(),
            "neutral".to_string(),
            true,
            vec![],
            "Compromised.".to_string(),
        )
        .unwrap();
        assert!(!outcome.was_healed_successfully());
    }

    #[test]
    fn test_was_healed_successfully_failed() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec!["severe issue".to_string()],
            "Failed.".to_string(),
        )
        .unwrap();
        assert!(!outcome.was_healed_successfully());
    }

    // ============================================================================
    // overall_quality_score() Calculation Tests
    // ============================================================================

    #[test]
    fn test_quality_score_perfect() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Perfect healing.".to_string(),
        )
        .unwrap();
        let score = outcome.overall_quality_score();
        assert!(score >= 90, "Perfect score should be >= 90, got {}", score);
    }

    #[test]
    fn test_quality_score_with_saturation_penalty() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "overworked".to_string(),
            "crisp".to_string(),
            "satisfied".to_string(),
            false,
            vec![],
            "Overworked saturation.".to_string(),
        )
        .unwrap();
        let score = outcome.overall_quality_score();
        assert!(score < 90, "Overworked should reduce score, got {}", score);
        assert!(score >= 70, "Should still be acceptable, got {}", score);
    }

    #[test]
    fn test_quality_score_with_definition_penalty() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "blurry".to_string(),
            "satisfied".to_string(),
            false,
            vec![],
            "Blurry lines.".to_string(),
        )
        .unwrap();
        let score = outcome.overall_quality_score();
        assert!(score < 90, "Blurry should reduce score, got {}", score);
    }

    #[test]
    fn test_quality_score_with_permanent_issues() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::SuccessWithMinorIssues,
            "medium".to_string(),
            "crisp".to_string(),
            "satisfied".to_string(),
            false,
            vec!["fading".to_string(), "scarring".to_string()],
            "Has issues.".to_string(),
        )
        .unwrap();
        let score = outcome.overall_quality_score();
        assert!(score <= 65, "Multiple issues should reduce score significantly, got {}", score);
    }

    #[test]
    fn test_quality_score_failed() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec!["severe issue".to_string()],
            "Failed.".to_string(),
        )
        .unwrap();
        let score = outcome.overall_quality_score();
        assert!(score < 30, "Failed result should have very low score, got {}", score);
    }

    // ============================================================================
    // Summary Generation Tests
    // ============================================================================

    #[test]
    fn test_get_summary_success() {
        let outcome = create_valid_outcome().unwrap();
        let summary = outcome.get_summary();
        assert!(summary.contains("Success"));
        assert!(summary.contains("45 days"));
        assert!(summary.contains("Quality score"));
        assert!(!summary.contains("Permanent issues:"));
    }

    #[test]
    fn test_get_summary_with_permanent_issues() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Compromised,
            "light".to_string(),
            "blurry".to_string(),
            "neutral".to_string(),
            true,
            vec!["fading".to_string(), "scarring".to_string()],
            "Has issues.".to_string(),
        )
        .unwrap();
        let summary = outcome.get_summary();
        assert!(summary.contains("Compromised"));
        assert!(summary.contains("fading"));
        assert!(summary.contains("scarring"));
        assert!(summary.contains("Touch-up recommended"));
    }

    #[test]
    fn test_get_summary_failed() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Failed,
            "overworked".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            vec!["severe issue".to_string()],
            "Failed completely.".to_string(),
        )
        .unwrap();
        let summary = outcome.get_summary();
        assert!(summary.contains("Failed"));
        assert!(summary.contains("severe issue"));
    }

    // ============================================================================
    // Immutability Verification Tests
    // ============================================================================

    #[test]
    fn test_immutability_after_creation() {
        let outcome = create_valid_outcome().unwrap();
        let id_1 = outcome.id().to_string();
        let created_1 = outcome.created_at().to_string();

        // Verify we can't modify after creation
        assert_eq!(id_1, "outcome_001");
        assert_eq!(created_1, "2026-07-31T00:00:00Z");
    }

    // ============================================================================
    // Edge Cases
    // ============================================================================

    #[test]
    fn test_zero_days_to_healing() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            0,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "Already healed.".to_string(),
        );
        assert!(outcome.is_ok());
    }

    #[test]
    fn test_empty_notes() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "medium".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec![],
            "".to_string(),
        );
        assert!(outcome.is_ok());
    }

    #[test]
    fn test_many_permanent_issues() {
        let issues = vec![
            "fading".to_string(),
            "scarring".to_string(),
            "color shift".to_string(),
            "line blurring".to_string(),
            "ink rejection".to_string(),
        ];
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            60,
            FinalResult::Compromised,
            "light".to_string(),
            "lost".to_string(),
            "very_unsatisfied".to_string(),
            true,
            issues.clone(),
            "Multiple issues.".to_string(),
        );
        assert!(outcome.is_ok());
        let o = outcome.unwrap();
        assert_eq!(o.permanent_issues().len(), 5);
    }

    #[test]
    fn test_whitespace_trimming_in_validation() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "  medium  ".to_string(),
            "  crisp  ".to_string(),
            "  very_satisfied  ".to_string(),
            false,
            vec![],
            "Whitespace test.".to_string(),
        );
        assert!(outcome.is_ok());
    }

    #[test]
    fn test_case_insensitive_validation() {
        let outcome = HealingOutcome::new(
            "outcome_001".to_string(),
            "profile_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            45,
            FinalResult::Success,
            "MEDIUM".to_string(),
            "CRISP".to_string(),
            "VERY_SATISFIED".to_string(),
            false,
            vec![],
            "Case test.".to_string(),
        );
        assert!(outcome.is_ok());
    }

    #[test]
    fn test_final_result_display() {
        assert_eq!(FinalResult::Success.to_string(), "Success");
        assert_eq!(
            FinalResult::SuccessWithMinorIssues.to_string(),
            "SuccessWithMinorIssues"
        );
        assert_eq!(FinalResult::Compromised.to_string(), "Compromised");
        assert_eq!(FinalResult::Failed.to_string(), "Failed");
    }

    #[test]
    fn test_final_result_parse() {
        assert_eq!(FinalResult::parse("success").unwrap(), FinalResult::Success);
        assert_eq!(
            FinalResult::parse("success_with_minor_issues").unwrap(),
            FinalResult::SuccessWithMinorIssues
        );
        assert_eq!(
            FinalResult::parse("compromised").unwrap(),
            FinalResult::Compromised
        );
        assert_eq!(FinalResult::parse("failed").unwrap(), FinalResult::Failed);
        assert!(FinalResult::parse("invalid").is_err());
    }

    #[test]
    fn test_getters() {
        let outcome = HealingOutcome::new(
            "outcome_123".to_string(),
            "profile_456".to_string(),
            "booking_789".to_string(),
            "2026-07-15".to_string(),
            30,
            FinalResult::Success,
            "heavy".to_string(),
            "crisp".to_string(),
            "very_satisfied".to_string(),
            false,
            vec!["none".to_string()],
            "Perfect outcome".to_string(),
        )
        .unwrap();

        assert_eq!(outcome.id(), "outcome_123");
        assert_eq!(outcome.healing_profile_id(), "profile_456");
        assert_eq!(outcome.booking_id(), "booking_789");
        assert_eq!(outcome.final_assessment_date(), "2026-07-15");
        assert_eq!(outcome.days_to_full_healing(), 30);
        assert_eq!(outcome.final_result(), FinalResult::Success);
        assert_eq!(outcome.color_saturation(), "heavy");
        assert_eq!(outcome.line_definition(), "crisp");
        assert_eq!(outcome.customer_satisfaction(), "very_satisfied");
        assert!(!outcome.touch_up_recommended());
        assert_eq!(outcome.permanent_issues(), &["none".to_string()]);
        assert_eq!(outcome.notes(), "Perfect outcome");
        assert_eq!(outcome.created_at(), "2026-07-31T00:00:00Z");
    }
}
