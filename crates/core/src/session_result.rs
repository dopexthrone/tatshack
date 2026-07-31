/// SessionResult: Immutable audit trail comparing ExecutionPlan vs SessionExecution.
///
/// It answers: **What was the final result? How did it compare to plan? Any complications?**
///
/// SessionResult is an immutable record that compares what was planned (ExecutionPlan) against
/// what actually happened (SessionExecution). It records deviations from the plan, any medical
/// or technical complications, quality assessments, and healing predictions. This entity serves
/// as the authoritative post-execution record for quality control and follow-up decisions.
///
/// Completeness Rules:
/// - All IDs must be non-empty
/// - session_date must be valid ISO 8601, in the past
/// - quality_assessment must be valid (1-5 or poor/fair/good/excellent)
/// - customer_satisfaction must be valid (very_unsatisfied, unsatisfied, neutral, satisfied, very_satisfied)
/// - If touch_up_needed is true, touch_up_reason must be non-empty
/// - At least zero deviations or complications allowed (perfect sessions exist)
/// - photos_of_final >= 0
/// - Immutable after creation
use std::fmt;

/// Describes the type of complication that occurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplicationType {
    /// Excessive bleeding during or after application
    Bleeding,
    /// Signs of infection or delayed healing issues
    Infection,
    /// Allergic reaction to ink or aftercare product
    Allergic,
    /// Customer pain tolerance exceeded expectations
    PainTolerance,
    /// Ink dispersed beyond intended boundaries
    InkBlowout,
    /// Skin rejection or expulsion of ink particles
    SkinRejection,
    /// Other complication not categorized above
    Other,
}

impl fmt::Display for ComplicationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComplicationType::Bleeding => write!(f, "Bleeding"),
            ComplicationType::Infection => write!(f, "Infection"),
            ComplicationType::Allergic => write!(f, "Allergic"),
            ComplicationType::PainTolerance => write!(f, "PainTolerance"),
            ComplicationType::InkBlowout => write!(f, "InkBlowout"),
            ComplicationType::SkinRejection => write!(f, "SkinRejection"),
            ComplicationType::Other => write!(f, "Other"),
        }
    }
}

impl ComplicationType {
    /// Parse complication type from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "bleeding" => Ok(ComplicationType::Bleeding),
            "infection" => Ok(ComplicationType::Infection),
            "allergic" => Ok(ComplicationType::Allergic),
            "pain_tolerance" | "paintolerance" => Ok(ComplicationType::PainTolerance),
            "ink_blowout" | "inkblowout" => Ok(ComplicationType::InkBlowout),
            "skin_rejection" | "skinrejection" => Ok(ComplicationType::SkinRejection),
            "other" => Ok(ComplicationType::Other),
            other => Err(format!("Invalid complication type: {}", other)),
        }
    }
}

/// Describes the severity level of a complication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Minor issue, likely self-resolving
    Mild,
    /// Moderate issue requiring attention or aftercare adjustment
    Moderate,
    /// Severe issue requiring intervention or medical follow-up
    Severe,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Mild => write!(f, "Mild"),
            Severity::Moderate => write!(f, "Moderate"),
            Severity::Severe => write!(f, "Severe"),
        }
    }
}

impl Severity {
    /// Parse severity from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "mild" => Ok(Severity::Mild),
            "moderate" => Ok(Severity::Moderate),
            "severe" => Ok(Severity::Severe),
            other => Err(format!("Invalid severity level: {}", other)),
        }
    }
}

/// Records a specific deviation from the ExecutionPlan.
#[derive(Debug, Clone)]
pub struct Deviation {
    /// What differed from plan?
    what: String,
    /// Why did it differ?
    why: String,
    /// Impact: minor/moderate/significant
    impact: String,
}

impl Deviation {
    /// Create a new deviation.
    pub fn new(what: String, why: String, impact: String) -> Result<Self, String> {
        if what.trim().is_empty() {
            return Err("Deviation 'what' cannot be empty".to_string());
        }
        if why.trim().is_empty() {
            return Err("Deviation 'why' cannot be empty".to_string());
        }
        if impact.trim().is_empty() {
            return Err("Deviation 'impact' cannot be empty".to_string());
        }

        let impact_lower = impact.trim().to_lowercase();
        if !["minor", "moderate", "significant"].contains(&impact_lower.as_str()) {
            return Err(format!(
                "Impact must be minor/moderate/significant, got: {}",
                impact
            ));
        }

        Ok(Self { what, why, impact })
    }

    /// Get what differed.
    pub fn what(&self) -> &str {
        &self.what
    }

    /// Get why it differed.
    pub fn why(&self) -> &str {
        &self.why
    }

    /// Get impact assessment.
    pub fn impact(&self) -> &str {
        &self.impact
    }
}

/// Records a medical or technical complication.
#[derive(Debug, Clone)]
pub struct Complication {
    /// Type of complication
    complication_type: ComplicationType,
    /// Severity level
    severity: Severity,
    /// How was it managed?
    management: String,
    /// Did it resolve during session or will it need aftercare?
    likely_healed: bool,
}

impl Complication {
    /// Create a new complication record.
    pub fn new(
        complication_type: ComplicationType,
        severity: Severity,
        management: String,
        likely_healed: bool,
    ) -> Result<Self, String> {
        if management.trim().is_empty() {
            return Err("Complication management cannot be empty".to_string());
        }

        Ok(Self {
            complication_type,
            severity,
            management,
            likely_healed,
        })
    }

    /// Get complication type.
    pub fn complication_type(&self) -> ComplicationType {
        self.complication_type
    }

    /// Get severity.
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// Get management description.
    pub fn management(&self) -> &str {
        &self.management
    }

    /// Was the complication likely healed by session end?
    pub fn likely_healed(&self) -> bool {
        self.likely_healed
    }
}

/// SessionResult: Immutable record of post-execution assessment.
#[derive(Debug, Clone)]
pub struct SessionResult {
    /// Unique result record ID
    id: String,

    /// Reference to SessionExecution
    execution_id: String,

    /// Reference to ExecutionPlan
    plan_id: String,

    /// Reference to booking
    booking_id: String,

    /// ISO 8601 date when session happened (past date)
    session_date: String,

    /// Did execution match plan?
    plan_vs_actual_match: bool,

    /// List of deviations from plan
    deviations_recorded: Vec<Deviation>,

    /// List of recorded complications
    complications_recorded: Vec<Complication>,

    /// Quality assessment: 1-5 or poor/fair/good/excellent
    quality_assessment: String,

    /// Customer satisfaction: very_unsatisfied/unsatisfied/neutral/satisfied/very_satisfied
    customer_satisfaction: String,

    /// Artist's final assessment of the result
    artist_notes_on_result: String,

    /// Prediction of how this will heal
    healed_prediction: String,

    /// Will touch-up likely be needed?
    touch_up_needed: bool,

    /// If touch_up_needed, reason for touch-up
    touch_up_reason: String,

    /// Number of final photos taken
    photos_of_final: u32,

    /// Hardcoded creation timestamp (ISO 8601)
    created_at: String,
}

/// Error type for SessionResult operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionResultError {
    /// Result record ID is empty or invalid
    InvalidId(String),

    /// Execution ID is empty or invalid
    InvalidExecutionId(String),

    /// Plan ID is empty or invalid
    InvalidPlanId(String),

    /// Booking ID is empty or invalid
    InvalidBookingId(String),

    /// Session date is invalid or in the future
    InvalidSessionDate(String),

    /// Quality assessment is not valid (not 1-5 or poor/fair/good/excellent)
    InvalidQuality(String),

    /// Customer satisfaction is not valid
    InvalidSatisfaction(String),

    /// Touch-up needed but reason is empty
    TouchUpNeededButNoReason(String),

    /// Invalid complication type
    InvalidComplication(String),

    /// Invalid severity level
    InvalidSeverity(String),

    /// Artist notes on result cannot be empty
    EmptyArtistNotes(String),

    /// Healing prediction cannot be empty
    EmptyHealingPrediction(String),
}

impl fmt::Display for SessionResultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionResultError::InvalidId(msg) => write!(f, "InvalidId: {}", msg),
            SessionResultError::InvalidExecutionId(msg) => write!(f, "InvalidExecutionId: {}", msg),
            SessionResultError::InvalidPlanId(msg) => write!(f, "InvalidPlanId: {}", msg),
            SessionResultError::InvalidBookingId(msg) => write!(f, "InvalidBookingId: {}", msg),
            SessionResultError::InvalidSessionDate(msg) => write!(f, "InvalidSessionDate: {}", msg),
            SessionResultError::InvalidQuality(msg) => write!(f, "InvalidQuality: {}", msg),
            SessionResultError::InvalidSatisfaction(msg) => {
                write!(f, "InvalidSatisfaction: {}", msg)
            }
            SessionResultError::TouchUpNeededButNoReason(msg) => {
                write!(f, "TouchUpNeededButNoReason: {}", msg)
            }
            SessionResultError::InvalidComplication(msg) => {
                write!(f, "InvalidComplication: {}", msg)
            }
            SessionResultError::InvalidSeverity(msg) => write!(f, "InvalidSeverity: {}", msg),
            SessionResultError::EmptyArtistNotes(msg) => {
                write!(f, "EmptyArtistNotes: {}", msg)
            }
            SessionResultError::EmptyHealingPrediction(msg) => {
                write!(f, "EmptyHealingPrediction: {}", msg)
            }
        }
    }
}

impl std::error::Error for SessionResultError {}

/// Helper to validate ISO 8601 date format (YYYY-MM-DD).
fn validate_iso8601_date(date_str: &str) -> Result<(), String> {
    let trimmed = date_str.trim();
    if trimmed.len() != 10 {
        return Err(format!("Date must be YYYY-MM-DD format, got: {}", date_str));
    }

    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 {
        return Err(format!("Invalid date format: {}", date_str));
    }

    let year: u32 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid year in date: {}", date_str))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| format!("Invalid month in date: {}", date_str))?;
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| format!("Invalid day in date: {}", date_str))?;

    if !(1..=12).contains(&month) {
        return Err(format!("Month must be 1-12, got: {}", month));
    }

    // Validate day against calendar rules for the given month
    let max_day_for_month = if month == 2 {
        // Check leap year: divisible by 400 OR (divisible by 4 AND not 100)
        let is_leap = year % 400 == 0 || (year % 4 == 0 && year % 100 != 0);
        if is_leap { 29 } else { 28 }
    } else if [4, 6, 9, 11].contains(&month) {
        30
    } else {
        31
    };

    if !(1..=max_day_for_month).contains(&day) {
        return Err(format!(
            "Day must be 1-{} for month {}, got: {}",
            max_day_for_month, month, day
        ));
    }

    // Reject dates >= "2026-07-31" (current time)
    // Use lexicographic comparison on YYYY-MM-DD strings
    if trimmed >= "2026-07-31" {
        return Err(format!("Date {} is in the future or current day (past events only)", date_str));
    }

    Ok(())
}

/// Helper to validate quality assessment.
fn validate_quality(quality: &str) -> Result<(), String> {
    let lower = quality.trim().to_lowercase();
    if lower.chars().all(|c| c.is_numeric()) {
        let num: u8 = lower
            .parse()
            .map_err(|_| format!("Invalid numeric quality: {}", quality))?;
        if !(1..=5).contains(&num) {
            return Err(format!("Numeric quality must be 1-5, got: {}", num));
        }
    } else if !["poor", "fair", "good", "excellent"].contains(&lower.as_str()) {
        return Err(format!(
            "Quality must be 1-5 or poor/fair/good/excellent, got: {}",
            quality
        ));
    }
    Ok(())
}

/// Helper to validate customer satisfaction.
fn validate_satisfaction(satisfaction: &str) -> Result<(), String> {
    let lower = satisfaction.trim().to_lowercase();
    if ![
        "very_unsatisfied",
        "unsatisfied",
        "neutral",
        "satisfied",
        "very_satisfied",
    ]
    .contains(&lower.as_str())
    {
        return Err(format!(
            "Satisfaction must be one of: very_unsatisfied/unsatisfied/neutral/satisfied/very_satisfied, got: {}",
            satisfaction
        ));
    }
    Ok(())
}

impl SessionResult {
    /// Create a new SessionResult with full validation.
    ///
    /// This constructor validates that:
    /// - All IDs are non-empty
    /// - session_date is valid ISO 8601 and in the past
    /// - quality_assessment is valid (1-5 or poor/fair/good/excellent)
    /// - customer_satisfaction is valid
    /// - If touch_up_needed is true, touch_up_reason must be non-empty
    /// - Artist notes and healing prediction are non-empty
    /// - photos_of_final >= 0
    ///
    /// Returns Ok(SessionResult) if valid.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        id: String,
        execution_id: String,
        plan_id: String,
        booking_id: String,
        session_date: String,
        plan_vs_actual_match: bool,
        deviations_recorded: Vec<Deviation>,
        complications_recorded: Vec<Complication>,
        quality_assessment: String,
        customer_satisfaction: String,
        artist_notes_on_result: String,
        healed_prediction: String,
        touch_up_needed: bool,
        touch_up_reason: String,
        photos_of_final: u32,
    ) -> Result<Self, SessionResultError> {
        // Validate IDs
        if id.trim().is_empty() {
            return Err(SessionResultError::InvalidId(
                "Result record ID cannot be empty".to_string(),
            ));
        }

        if execution_id.trim().is_empty() {
            return Err(SessionResultError::InvalidExecutionId(
                "Execution ID cannot be empty".to_string(),
            ));
        }

        if plan_id.trim().is_empty() {
            return Err(SessionResultError::InvalidPlanId(
                "Plan ID cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(SessionResultError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate session date
        validate_iso8601_date(&session_date).map_err(SessionResultError::InvalidSessionDate)?;

        // Validate quality
        validate_quality(&quality_assessment)
            .map_err(SessionResultError::InvalidQuality)?;

        // Validate satisfaction
        validate_satisfaction(&customer_satisfaction)
            .map_err(SessionResultError::InvalidSatisfaction)?;

        // Validate artist notes
        if artist_notes_on_result.trim().is_empty() {
            return Err(SessionResultError::EmptyArtistNotes(
                "Artist notes on result cannot be empty".to_string(),
            ));
        }

        // Validate healing prediction
        if healed_prediction.trim().is_empty() {
            return Err(SessionResultError::EmptyHealingPrediction(
                "Healing prediction cannot be empty".to_string(),
            ));
        }

        // Validate touch-up reason if needed
        if touch_up_needed && touch_up_reason.trim().is_empty() {
            return Err(SessionResultError::TouchUpNeededButNoReason(
                "Touch-up reason must be provided when touch_up_needed is true".to_string(),
            ));
        }

        Ok(Self {
            id,
            execution_id,
            plan_id,
            booking_id,
            session_date,
            plan_vs_actual_match,
            deviations_recorded,
            complications_recorded,
            quality_assessment,
            customer_satisfaction,
            artist_notes_on_result,
            healed_prediction,
            touch_up_needed,
            touch_up_reason,
            photos_of_final,
            created_at: "2026-07-31T00:00:00Z".to_string(),
        })
    }

    /// Was execution completely clean (no deviations, no complications, good+ quality)?
    pub fn was_execution_clean(&self) -> bool {
        self.deviations_recorded.is_empty()
            && self.complications_recorded.is_empty()
            && (self.quality_assessment == "good"
                || self.quality_assessment == "excellent"
                || self.quality_assessment == "4"
                || self.quality_assessment == "5")
    }

    /// Does this result require urgent follow-up (severe complications)?
    pub fn requires_urgent_followup(&self) -> bool {
        self.complications_recorded
            .iter()
            .any(|c| c.severity == Severity::Severe)
    }

    /// Overall severity assessment: none/minor/moderate/severe
    pub fn severity_assessment(&self) -> String {
        if self.complications_recorded.is_empty() && self.deviations_recorded.is_empty() {
            return "none".to_string();
        }

        let max_complication_severity = self
            .complications_recorded
            .iter()
            .map(|c| c.severity)
            .max()
            .unwrap_or(Severity::Mild);

        let has_significant_deviation = self
            .deviations_recorded
            .iter()
            .any(|d| d.impact.to_lowercase() == "significant");

        match (max_complication_severity, has_significant_deviation) {
            (Severity::Severe, _) => "severe".to_string(),
            (Severity::Moderate, true) => "severe".to_string(),
            (Severity::Moderate, false) => "moderate".to_string(),
            (Severity::Mild, true) => "moderate".to_string(),
            (Severity::Mild, false) => "minor".to_string(),
        }
    }

    /// Get a human-readable summary of the result.
    pub fn get_summary(&self) -> String {
        let mut summary = String::new();

        if self.plan_vs_actual_match {
            summary.push_str("Execution matched plan. ");
        } else {
            summary.push_str("Execution deviated from plan. ");
        }

        summary.push_str(&format!(
            "Quality: {}. Customer satisfaction: {}. ",
            self.quality_assessment, self.customer_satisfaction
        ));

        if !self.deviations_recorded.is_empty() {
            summary.push_str(&format!("{} deviations recorded. ", self.deviations_recorded.len()));
        }

        if !self.complications_recorded.is_empty() {
            summary.push_str(&format!(
                "{} complications ({} severe). ",
                self.complications_recorded.len(),
                self.complications_recorded
                    .iter()
                    .filter(|c| c.severity == Severity::Severe)
                    .count()
            ));
        }

        if self.touch_up_needed {
            summary.push_str("Touch-up recommended. ");
        }

        summary.push_str(&format!(
            "Severity: {}. Photos: {}.",
            self.severity_assessment(),
            self.photos_of_final
        ));

        summary.trim_end().to_string()
    }

    /// Get result record ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get execution ID reference.
    pub fn execution_id(&self) -> &str {
        &self.execution_id
    }

    /// Get plan ID reference.
    pub fn plan_id(&self) -> &str {
        &self.plan_id
    }

    /// Get booking ID reference.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get session date.
    pub fn session_date(&self) -> &str {
        &self.session_date
    }

    /// Did execution match plan?
    pub fn plan_vs_actual_match(&self) -> bool {
        self.plan_vs_actual_match
    }

    /// Get deviations recorded.
    pub fn deviations_recorded(&self) -> &[Deviation] {
        &self.deviations_recorded
    }

    /// Get complications recorded.
    pub fn complications_recorded(&self) -> &[Complication] {
        &self.complications_recorded
    }

    /// Get quality assessment.
    pub fn quality_assessment(&self) -> &str {
        &self.quality_assessment
    }

    /// Get customer satisfaction.
    pub fn customer_satisfaction(&self) -> &str {
        &self.customer_satisfaction
    }

    /// Get artist notes on result.
    pub fn artist_notes_on_result(&self) -> &str {
        &self.artist_notes_on_result
    }

    /// Get healing prediction.
    pub fn healed_prediction(&self) -> &str {
        &self.healed_prediction
    }

    /// Will touch-up be needed?
    pub fn touch_up_needed(&self) -> bool {
        self.touch_up_needed
    }

    /// Get touch-up reason.
    pub fn touch_up_reason(&self) -> &str {
        &self.touch_up_reason
    }

    /// Get number of final photos.
    pub fn photos_of_final(&self) -> u32 {
        self.photos_of_final
    }

    /// Get creation timestamp.
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_simple_result() -> Result<SessionResult, SessionResultError> {
        SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "excellent".to_string(),
            "very_satisfied".to_string(),
            "Perfect execution, minimal bleeding, clean lines.".to_string(),
            "Should heal very well with standard aftercare.".to_string(),
            false,
            "".to_string(),
            5,
        )
    }

    #[test]
    fn test_create_valid_simple_result() {
        let result = create_simple_result();
        assert!(result.is_ok());
        let r = result.unwrap();
        assert_eq!(r.id(), "result_001");
        assert_eq!(r.execution_id(), "exec_001");
        assert!(r.plan_vs_actual_match());
    }

    #[test]
    fn test_invalid_id_empty() {
        let result = SessionResult::new(
            "".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidId(_) => (),
            e => panic!("Expected InvalidId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_execution_id_empty() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidExecutionId(_) => (),
            e => panic!("Expected InvalidExecutionId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_plan_id_empty() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidPlanId(_) => (),
            e => panic!("Expected InvalidPlanId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_session_date_future() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2027-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_was_execution_clean_perfect() {
        let result = create_simple_result().unwrap();
        assert!(result.was_execution_clean());
    }

    #[test]
    fn test_was_execution_clean_with_deviation() {
        let dev = Deviation::new(
            "Needle change".to_string(),
            "Customer request".to_string(),
            "minor".to_string(),
        )
        .unwrap();

        let result = SessionResult::new(
            "result_002".to_string(),
            "exec_002".to_string(),
            "plan_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30".to_string(),
            false,
            vec![dev],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good.".to_string(),
            "Will heal well.".to_string(),
            false,
            "".to_string(),
            3,
        )
        .unwrap();
        assert!(!result.was_execution_clean());
    }

    #[test]
    fn test_requires_urgent_followup_severe() {
        let comp = Complication::new(
            ComplicationType::Infection,
            Severity::Severe,
            "Prescribed antibiotics.".to_string(),
            false,
        )
        .unwrap();

        let result = SessionResult::new(
            "result_003".to_string(),
            "exec_003".to_string(),
            "plan_003".to_string(),
            "booking_003".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![comp],
            "good".to_string(),
            "neutral".to_string(),
            "Infection present.".to_string(),
            "Needs monitoring.".to_string(),
            false,
            "".to_string(),
            3,
        )
        .unwrap();
        assert!(result.requires_urgent_followup());
    }

    #[test]
    fn test_severity_assessment_none() {
        let r = create_simple_result().unwrap();
        assert_eq!(r.severity_assessment(), "none");
    }

    #[test]
    fn test_severity_assessment_minor() {
        let dev = Deviation::new(
            "Minor change".to_string(),
            "Feedback".to_string(),
            "minor".to_string(),
        )
        .unwrap();

        let r = SessionResult::new(
            "result_004".to_string(),
            "exec_004".to_string(),
            "plan_004".to_string(),
            "booking_004".to_string(),
            "2026-07-30".to_string(),
            false,
            vec![dev],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good.".to_string(),
            "Will heal.".to_string(),
            false,
            "".to_string(),
            3,
        )
        .unwrap();
        assert_eq!(r.severity_assessment(), "minor");
    }

    #[test]
    fn test_severity_assessment_moderate() {
        let comp = Complication::new(
            ComplicationType::Allergic,
            Severity::Moderate,
            "Cream applied.".to_string(),
            true,
        )
        .unwrap();

        let r = SessionResult::new(
            "result_005".to_string(),
            "exec_005".to_string(),
            "plan_005".to_string(),
            "booking_005".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![comp],
            "good".to_string(),
            "neutral".to_string(),
            "Good.".to_string(),
            "Will heal with care.".to_string(),
            false,
            "".to_string(),
            3,
        )
        .unwrap();
        assert_eq!(r.severity_assessment(), "moderate");
    }

    #[test]
    fn test_severity_assessment_severe() {
        let comp = Complication::new(
            ComplicationType::SkinRejection,
            Severity::Severe,
            "Referred.".to_string(),
            false,
        )
        .unwrap();

        let r = SessionResult::new(
            "result_006".to_string(),
            "exec_006".to_string(),
            "plan_006".to_string(),
            "booking_006".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![comp],
            "good".to_string(),
            "unsatisfied".to_string(),
            "Complication.".to_string(),
            "Medical monitoring.".to_string(),
            false,
            "".to_string(),
            2,
        )
        .unwrap();
        assert_eq!(r.severity_assessment(), "severe");
    }

    #[test]
    fn test_get_summary_perfect() {
        let r = create_simple_result().unwrap();
        let s = r.get_summary();
        assert!(s.contains("matched"));
        assert!(s.contains("excellent"));
        assert!(s.contains("very_satisfied"));
    }

    #[test]
    fn test_immutability() {
        let r = create_simple_result().unwrap();
        let id1 = r.id().to_string();
        let id2 = r.id().to_string();
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_all_getters() {
        let r = create_simple_result().unwrap();
        assert_eq!(r.id(), "result_001");
        assert_eq!(r.execution_id(), "exec_001");
        assert_eq!(r.plan_id(), "plan_001");
        assert_eq!(r.booking_id(), "booking_001");
        assert_eq!(r.session_date(), "2026-07-30");
        assert!(r.plan_vs_actual_match());
        assert_eq!(r.quality_assessment(), "excellent");
        assert_eq!(r.photos_of_final(), 5);
        assert!(!r.touch_up_needed());
    }

    #[test]
    fn test_deviation_creation() {
        let d = Deviation::new(
            "Uneven".to_string(),
            "Flinch".to_string(),
            "minor".to_string(),
        );
        assert!(d.is_ok());
        let dev = d.unwrap();
        assert_eq!(dev.what(), "Uneven");
        assert_eq!(dev.why(), "Flinch");
        assert_eq!(dev.impact(), "minor");
    }

    #[test]
    fn test_complication_creation() {
        let c = Complication::new(
            ComplicationType::Bleeding,
            Severity::Mild,
            "Pressure applied.".to_string(),
            true,
        );
        assert!(c.is_ok());
        let comp = c.unwrap();
        assert_eq!(comp.complication_type(), ComplicationType::Bleeding);
        assert_eq!(comp.severity(), Severity::Mild);
        assert!(comp.likely_healed());
    }

    #[test]
    fn test_complication_types_all() {
        let types = vec![
            ComplicationType::Bleeding,
            ComplicationType::Infection,
            ComplicationType::Allergic,
            ComplicationType::PainTolerance,
            ComplicationType::InkBlowout,
            ComplicationType::SkinRejection,
            ComplicationType::Other,
        ];
        for t in types {
            let c = Complication::new(t, Severity::Mild, "Managed.".to_string(), true);
            assert!(c.is_ok());
        }
    }

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Mild < Severity::Moderate);
        assert!(Severity::Moderate < Severity::Severe);
    }

    #[test]
    fn test_touch_up_needed_with_reason() {
        let r = SessionResult::new(
            "result_007".to_string(),
            "exec_007".to_string(),
            "plan_007".to_string(),
            "booking_007".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "fair".to_string(),
            "neutral".to_string(),
            "Good.".to_string(),
            "Good.".to_string(),
            true,
            "Color refresh in 8 weeks.".to_string(),
            3,
        );
        assert!(r.is_ok());
        let result = r.unwrap();
        assert!(result.touch_up_needed());
        assert_eq!(result.touch_up_reason(), "Color refresh in 8 weeks.");
    }

    #[test]
    fn test_created_at_hardcoded() {
        let r = create_simple_result().unwrap();
        assert_eq!(r.created_at(), "2026-07-31T00:00:00Z");
    }

    #[test]
    fn test_quality_parsing_all() {
        let qualities = vec!["poor", "fair", "good", "excellent", "1", "2", "3", "4", "5"];
        for q in qualities {
            let r = SessionResult::new(
                "id".to_string(),
                "e".to_string(),
                "p".to_string(),
                "b".to_string(),
                "2026-07-30".to_string(),
                true,
                vec![],
                vec![],
                q.to_string(),
                "satisfied".to_string(),
                "Note.".to_string(),
                "Healing.".to_string(),
                false,
                "".to_string(),
                1,
            );
            assert!(r.is_ok(), "Failed for quality: {}", q);
        }
    }

    #[test]
    fn test_photos_boundary() {
        let r0 = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            0,
        );
        assert!(r0.is_ok());

        let r100 = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            100,
        );
        assert!(r100.is_ok());
        assert_eq!(r100.unwrap().photos_of_final(), 100);
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_artist_notes() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::EmptyArtistNotes(_) => (),
            e => panic!("Expected EmptyArtistNotes, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_healing_prediction() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::EmptyHealingPrediction(_) => (),
            e => panic!("Expected EmptyHealingPrediction, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_quality_descriptor() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "stellar".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidQuality(_) => (),
            e => panic!("Expected InvalidQuality, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_satisfaction_descriptor() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "pretty_good".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidSatisfaction(_) => (),
            e => panic!("Expected InvalidSatisfaction, got {:?}", e),
        }
    }

    #[test]
    fn test_complex_multiple_deviations_and_complications() {
        let devs = vec![
            Deviation::new("Dev1".to_string(), "Why1".to_string(), "minor".to_string()).unwrap(),
            Deviation::new("Dev2".to_string(), "Why2".to_string(), "moderate".to_string()).unwrap(),
        ];
        let comps = vec![
            Complication::new(
                ComplicationType::Bleeding,
                Severity::Mild,
                "Handled.".to_string(),
                true,
            )
            .unwrap(),
            Complication::new(
                ComplicationType::Allergic,
                Severity::Moderate,
                "Treated.".to_string(),
                true,
            )
            .unwrap(),
        ];

        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-07-30".to_string(),
            false,
            devs,
            comps,
            "fair".to_string(),
            "neutral".to_string(),
            "Complex.".to_string(),
            "Monitor.".to_string(),
            false,
            "".to_string(),
            3,
        );
        assert!(r.is_ok());
        let result = r.unwrap();
        assert_eq!(result.deviations_recorded().len(), 2);
        assert_eq!(result.complications_recorded().len(), 2);
    }

    #[test]
    fn test_date_validation_boundary_current() {
        // 2026-07-31 is the current day (hardcoded created_at), so it should be rejected
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-07-31".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_err());
        match r.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_future_date_rejected() {
        // 2026-08-01 is in the future, so it should be rejected
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-08-01".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_err());
        match r.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_calendar_date_february_30() {
        // February doesn't have 30 days (2026 is not a leap year)
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-02-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_err());
        match r.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_leap_year_february() {
        // 2024 is a leap year, Feb 29 should be valid
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2024-02-29".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_ok());
    }

    #[test]
    fn test_invalid_non_leap_year_february_29() {
        // 2026 is not a leap year, Feb 29 should be invalid
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-02-29".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_err());
        match r.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_april_31() {
        // April only has 30 days
        let r = SessionResult::new(
            "id".to_string(),
            "e".to_string(),
            "p".to_string(),
            "b".to_string(),
            "2026-04-31".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Note.".to_string(),
            "Healing.".to_string(),
            false,
            "".to_string(),
            1,
        );
        assert!(r.is_err());
        match r.unwrap_err() {
            SessionResultError::InvalidSessionDate(_) => (),
            e => panic!("Expected InvalidSessionDate, got {:?}", e),
        }
    }

    #[test]
    fn test_complication_empty_management() {
        let c = Complication::new(
            ComplicationType::Bleeding,
            Severity::Mild,
            "".to_string(),
            true,
        );
        assert!(c.is_err());
    }

    #[test]
    fn test_deviation_invalid_impact() {
        let d = Deviation::new(
            "Change".to_string(),
            "Reason".to_string(),
            "catastrophic".to_string(),
        );
        assert!(d.is_err());
    }

    #[test]
    fn test_touch_up_needed_without_reason() {
        let result = SessionResult::new(
            "result_001".to_string(),
            "exec_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(),
            true,
            vec![],
            vec![],
            "good".to_string(),
            "satisfied".to_string(),
            "Good result.".to_string(),
            "Good healing expected.".to_string(),
            true,
            "".to_string(),
            3,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::TouchUpNeededButNoReason(_) => (),
            e => panic!("Expected TouchUpNeededButNoReason, got {:?}", e),
        }
    }
}
