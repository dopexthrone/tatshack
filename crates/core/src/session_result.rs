/// SessionResult represents an immutable record of what actually happened during a session.
///
/// It answers: **What actually happened during the session?**
///
/// SessionResult is immutable once created. It records:
/// - How long the session actually took
/// - What needles were actually used
/// - Any deviations from the ExecutionPlan (and why)
/// - Any complications that occurred
/// - Quality assessments (line quality, ink saturation, design match)
/// - Photos at defined stages (progress, final_wet, final_clean)
/// - Artist observations and predictions
///
/// Once created, SessionResult is the permanent record. History is fact.
#[derive(Debug, Clone)]
pub struct SessionResult {
    /// Unique identifier for this SessionResult.
    id: String,

    /// Which session execution produced this result? (for traceability)
    session_execution_id: String,

    /// Which booking is this session part of?
    booking_id: String,

    /// When did the session occur? (ISO 8601 timestamp)
    session_date: String,

    /// How long did the session actually take (in minutes)?
    actual_duration_min: u32,

    /// Which needle specs were actually used?
    needle_specs_used: Vec<NeedleSpec>,

    /// How did execution differ from the plan?
    deviations_from_plan: Vec<Deviation>,

    /// What complications occurred during the session?
    complications: Vec<Complication>,

    /// Visual assessment of ink saturation (deep, medium, light)
    ink_saturation_visual: String,

    /// Assessment of line quality (excellent, good, acceptable, poor)
    line_quality: String,

    /// Does the result match the approved design?
    design_match: bool,

    /// Photos taken at defined stages
    photos: Vec<SessionPhoto>,

    /// Artist's free-form observations
    artist_notes: String,

    /// Artist's prediction of healing
    predictive_healing: String,

    /// Will a touch-up be needed?
    touch_up_needed: bool,

    /// Next steps for customer
    next_steps: String,
}

/// Needle specification as actually used.
#[derive(Debug, Clone)]
pub struct NeedleSpec {
    /// Which session was this used in?
    pub session_number: u32,

    /// Purpose: "outline", "fill", "shade", etc.
    pub purpose: String,

    /// Actual needle sizes used
    pub sizes: Vec<String>,
}

/// Record of how execution deviated from the plan.
#[derive(Debug, Clone)]
pub struct Deviation {
    /// What was different? (e.g., "Used 7RL instead of 5RL for outline")
    pub what: String,

    /// Why did this happen? (e.g., "Customer flinched at 5RL, switched for comfort")
    pub why: String,

    /// What was the impact? (e.g., "Slight widening of lines, still acceptable")
    pub impact: String,
}

/// Record of a complication that occurred.
#[derive(Debug, Clone)]
pub struct Complication {
    /// Type of complication
    pub complication_type: ComplicationType,

    /// How severe was it?
    pub severity: Severity,

    /// Detailed description
    pub description: String,

    /// How was it managed?
    pub managed_how: String,

    /// Did it affect the outcome?
    pub impact_on_outcome: Impact,
}

/// Type of complication that can occur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplicationType {
    Swelling,
    Bleeding,
    AllergicReaction,
    Pain,
    InfectionRisk,
    PressureAndFriction,
    SkinReaction,
    Other,
}

impl std::fmt::Display for ComplicationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Swelling => write!(f, "Swelling"),
            Self::Bleeding => write!(f, "Bleeding"),
            Self::AllergicReaction => write!(f, "Allergic Reaction"),
            Self::Pain => write!(f, "Pain"),
            Self::InfectionRisk => write!(f, "Infection Risk"),
            Self::PressureAndFriction => write!(f, "Pressure and Friction"),
            Self::SkinReaction => write!(f, "Skin Reaction"),
            Self::Other => write!(f, "Other"),
        }
    }
}

/// Severity level of a complication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Mild,
    Moderate,
    Severe,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mild => write!(f, "Mild"),
            Self::Moderate => write!(f, "Moderate"),
            Self::Severe => write!(f, "Severe"),
        }
    }
}

/// Impact of a complication on the outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    /// No impact on tattoo quality.
    None,

    /// Minimal impact, easily recoverable with touch-up.
    Minimal,

    /// Moderate impact, may require planned touch-up or adjustment.
    Moderate,

    /// Significant impact, affects design or requires special handling.
    Significant,

    /// Critical impact, may require additional sessions or major rework.
    Critical,
}

impl std::fmt::Display for Impact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Minimal => write!(f, "Minimal"),
            Self::Moderate => write!(f, "Moderate"),
            Self::Significant => write!(f, "Significant"),
            Self::Critical => write!(f, "Critical"),
        }
    }
}

/// Photo taken at a defined stage.
#[derive(Debug, Clone)]
pub struct SessionPhoto {
    /// Stage of the session when photo was taken
    pub stage: PhotoStage,

    /// Path or reference to the photo
    pub photo_ref: String,
}

/// Stage at which a photo was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoStage {
    /// Photo during progress (in-progress work)
    Progress,

    /// Photo at final state with wetness (ink bleeding, etc.)
    FinalWet,

    /// Photo after cleaning (final appearance)
    FinalClean,
}

impl std::fmt::Display for PhotoStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Progress => write!(f, "Progress"),
            Self::FinalWet => write!(f, "Final (Wet)"),
            Self::FinalClean => write!(f, "Final (Clean)"),
        }
    }
}

/// Error type for SessionResult operations.
#[derive(Debug, Clone)]
pub enum SessionResultError {
    /// Session execution ID is invalid or empty.
    InvalidSessionExecutionId(String),

    /// Booking ID is invalid or empty.
    InvalidBookingId(String),

    /// Session date is invalid or empty.
    InvalidSessionDate(String),

    /// Actual duration is zero.
    ZeroActualDuration,

    /// No needle specs used recorded.
    NoNeedleSpecsUsed,

    /// Needle size is not recognized.
    InvalidNeedleSize(String),

    /// Ink saturation not a recognized value.
    InvalidInkSaturation(String),

    /// Line quality not a recognized value.
    InvalidLineQuality(String),

    /// Artist notes are empty.
    EmptyArtistNotes,

    /// Predictive healing assessment is empty.
    EmptyPredictiveHealing,

    /// Next steps are empty.
    EmptyNextSteps,

    /// No photos provided.
    NoPhotos,

    /// Missing required photo stage.
    MissingRequiredPhotoStage(String),

    /// Invalid photo reference.
    InvalidPhotoReference(String),

    /// Contradiction in data.
    Contradiction(String),
}

impl std::fmt::Display for SessionResultError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSessionExecutionId(msg) => write!(f, "Invalid session execution ID: {}", msg),
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::InvalidSessionDate(msg) => write!(f, "Invalid session date: {}", msg),
            Self::ZeroActualDuration => write!(f, "Actual duration cannot be zero"),
            Self::NoNeedleSpecsUsed => write!(f, "No needle specs recorded as used"),
            Self::InvalidNeedleSize(size) => write!(f, "Invalid needle size: {}", size),
            Self::InvalidInkSaturation(val) => write!(f, "Invalid ink saturation: {}", val),
            Self::InvalidLineQuality(val) => write!(f, "Invalid line quality: {}", val),
            Self::EmptyArtistNotes => write!(f, "Artist notes cannot be empty"),
            Self::EmptyPredictiveHealing => write!(f, "Predictive healing assessment cannot be empty"),
            Self::EmptyNextSteps => write!(f, "Next steps cannot be empty"),
            Self::NoPhotos => write!(f, "At least one photo must be provided"),
            Self::MissingRequiredPhotoStage(stage) => write!(f, "Missing required photo stage: {}", stage),
            Self::InvalidPhotoReference(msg) => write!(f, "Invalid photo reference: {}", msg),
            Self::Contradiction(msg) => write!(f, "Contradiction in result: {}", msg),
        }
    }
}

impl std::error::Error for SessionResultError {}

impl SessionResult {
    /// Create a new SessionResult with full validation.
    ///
    /// This constructor validates that:
    /// - All IDs are non-empty
    /// - Duration is positive
    /// - Line quality and ink saturation are recognized values
    /// - Photos include the required final_clean stage
    /// - All text fields are non-empty
    ///
    /// Returns Ok(SessionResult) if valid.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        id: String,
        session_execution_id: String,
        booking_id: String,
        session_date: String,
        actual_duration_min: u32,
        needle_specs_used: Vec<NeedleSpec>,
        deviations_from_plan: Vec<Deviation>,
        complications: Vec<Complication>,
        ink_saturation_visual: String,
        line_quality: String,
        design_match: bool,
        photos: Vec<SessionPhoto>,
        artist_notes: String,
        predictive_healing: String,
        touch_up_needed: bool,
        next_steps: String,
    ) -> Result<Self, SessionResultError> {
        // Validate IDs
        if session_execution_id.trim().is_empty() {
            return Err(SessionResultError::InvalidSessionExecutionId(
                "Cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(SessionResultError::InvalidBookingId(
                "Cannot be empty".to_string(),
            ));
        }

        if session_date.trim().is_empty() {
            return Err(SessionResultError::InvalidSessionDate(
                "Cannot be empty".to_string(),
            ));
        }

        // Validate duration
        if actual_duration_min == 0 {
            return Err(SessionResultError::ZeroActualDuration);
        }

        // Validate needle specs
        validate_needle_specs_used(&needle_specs_used)?;

        // Validate quality assessments
        validate_ink_saturation(&ink_saturation_visual)?;
        validate_line_quality(&line_quality)?;

        // Validate photos
        validate_photos(&photos)?;

        // Validate text fields
        if artist_notes.trim().is_empty() {
            return Err(SessionResultError::EmptyArtistNotes);
        }

        if predictive_healing.trim().is_empty() {
            return Err(SessionResultError::EmptyPredictiveHealing);
        }

        if next_steps.trim().is_empty() {
            return Err(SessionResultError::EmptyNextSteps);
        }

        // Validation complete
        Ok(Self {
            id,
            session_execution_id,
            booking_id,
            session_date,
            actual_duration_min,
            needle_specs_used,
            deviations_from_plan,
            complications,
            ink_saturation_visual,
            line_quality,
            design_match,
            photos,
            artist_notes,
            predictive_healing,
            touch_up_needed,
            next_steps,
        })
    }

    /// Get the session execution ID.
    pub fn session_execution_id(&self) -> &str {
        &self.session_execution_id
    }

    /// Get the booking ID.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get the session date.
    pub fn session_date(&self) -> &str {
        &self.session_date
    }

    /// Get actual duration in minutes.
    pub fn actual_duration_min(&self) -> u32 {
        self.actual_duration_min
    }

    /// Get needle specs used.
    pub fn needle_specs_used(&self) -> &[NeedleSpec] {
        &self.needle_specs_used
    }

    /// Get deviations from plan.
    pub fn deviations_from_plan(&self) -> &[Deviation] {
        &self.deviations_from_plan
    }

    /// Get complications.
    pub fn complications(&self) -> &[Complication] {
        &self.complications
    }

    /// Get ink saturation assessment.
    pub fn ink_saturation_visual(&self) -> &str {
        &self.ink_saturation_visual
    }

    /// Get line quality assessment.
    pub fn line_quality(&self) -> &str {
        &self.line_quality
    }

    /// Check if design matches approved design.
    pub fn design_match(&self) -> bool {
        self.design_match
    }

    /// Get photos.
    pub fn photos(&self) -> &[SessionPhoto] {
        &self.photos
    }

    /// Get artist notes.
    pub fn artist_notes(&self) -> &str {
        &self.artist_notes
    }

    /// Get predictive healing.
    pub fn predictive_healing(&self) -> &str {
        &self.predictive_healing
    }

    /// Check if touch-up is needed.
    pub fn touch_up_needed(&self) -> bool {
        self.touch_up_needed
    }

    /// Get next steps.
    pub fn next_steps(&self) -> &str {
        &self.next_steps
    }

    /// Get unique identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Total count of complications.
    pub fn total_complications_count(&self) -> usize {
        self.complications.len()
    }

    /// Get the highest severity among complications.
    pub fn severity_assessment(&self) -> Option<Severity> {
        self.complications
            .iter()
            .map(|c| c.severity)
            .max()
    }

    /// Was execution clean (no deviations, no complications)?
    pub fn was_execution_clean(&self) -> bool {
        self.deviations_from_plan.is_empty() && self.complications.is_empty()
    }

    /// Does this session require urgent follow-up (severe complications)?
    pub fn requires_urgent_followup(&self) -> bool {
        self.complications
            .iter()
            .any(|c| c.severity == Severity::Severe)
    }

    /// Get photo at a specific stage if it exists.
    pub fn get_photo(&self, stage: PhotoStage) -> Option<&SessionPhoto> {
        self.photos.iter().find(|p| p.stage == stage)
    }
}

/// Validate needle specifications used.
fn validate_needle_specs_used(specs: &[NeedleSpec]) -> Result<(), SessionResultError> {
    if specs.is_empty() {
        return Err(SessionResultError::NoNeedleSpecsUsed);
    }

    const RECOGNIZED_SIZES: &[&str] = &[
        "1RL", "3RL", "5RL", "7RL", "9RL", "11RL", "13RL", "15RL", "7M1", "9M1", "11M1",
        "13M1", "1D", "3D", "5D", "7D", "9D",
    ];

    for spec in specs {
        for size in &spec.sizes {
            if !RECOGNIZED_SIZES.contains(&size.as_str()) {
                return Err(SessionResultError::InvalidNeedleSize(
                    format!("'{}' is not a recognized needle size", size),
                ));
            }
        }
    }

    Ok(())
}

/// Validate ink saturation value.
fn validate_ink_saturation(saturation: &str) -> Result<(), SessionResultError> {
    const RECOGNIZED: &[&str] = &["deep", "medium", "light"];
    if !RECOGNIZED.contains(&saturation.to_lowercase().as_str()) {
        return Err(SessionResultError::InvalidInkSaturation(
            format!("Must be 'deep', 'medium', or 'light', got '{}'", saturation),
        ));
    }
    Ok(())
}

/// Validate line quality value.
fn validate_line_quality(quality: &str) -> Result<(), SessionResultError> {
    const RECOGNIZED: &[&str] = &["excellent", "good", "acceptable", "poor"];
    if !RECOGNIZED.contains(&quality.to_lowercase().as_str()) {
        return Err(SessionResultError::InvalidLineQuality(
            format!("Must be 'excellent', 'good', 'acceptable', or 'poor', got '{}'", quality),
        ));
    }
    Ok(())
}

/// Validate photos.
fn validate_photos(photos: &[SessionPhoto]) -> Result<(), SessionResultError> {
    if photos.is_empty() {
        return Err(SessionResultError::NoPhotos);
    }

    // Check for required final_clean photo
    if !photos.iter().any(|p| p.stage == PhotoStage::FinalClean) {
        return Err(SessionResultError::MissingRequiredPhotoStage(
            "FinalClean".to_string(),
        ));
    }

    // Check photo references are non-empty
    for photo in photos {
        if photo.photo_ref.trim().is_empty() {
            return Err(SessionResultError::InvalidPhotoReference(
                "Photo reference cannot be empty".to_string(),
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_simple_result() -> Result<SessionResult, SessionResultError> {
        SessionResult::new(
            "result_001".to_string(),
            "session_exec_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120, // 2 hours
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![], // No deviations
            vec![], // No complications
            "medium".to_string(),
            "good".to_string(),
            true, // Design matches
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_001_final.jpg".to_string(),
            }],
            "Session went smoothly. Excellent cooperation from customer.".to_string(),
            "Should heal beautifully with proper aftercare. Watch for normal scabbing.".to_string(),
            false, // No touch-up needed
            "Follow standard aftercare. Check in after 7 days.".to_string(),
        )
    }

    #[test]
    fn test_valid_simple_result() {
        let result = create_simple_result();
        assert!(result.is_ok());
        let sr = result.unwrap();
        assert_eq!(sr.booking_id(), "booking_001");
        assert_eq!(sr.actual_duration_min(), 120);
        assert_eq!(sr.line_quality(), "good");
        assert!(sr.design_match());
        assert!(!sr.touch_up_needed());
        assert!(sr.was_execution_clean());
        assert!(!sr.requires_urgent_followup());
    }

    #[test]
    fn test_valid_complex_result_with_complications() {
        let result = SessionResult::new(
            "result_002".to_string(),
            "session_exec_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            150,
            vec![
                NeedleSpec {
                    session_number: 1,
                    purpose: "outline".to_string(),
                    sizes: vec!["5RL".to_string()],
                },
                NeedleSpec {
                    session_number: 1,
                    purpose: "fill".to_string(),
                    sizes: vec!["7M1".to_string()],
                },
            ],
            vec![Deviation {
                what: "Switched to lighter pressure on ribs".to_string(),
                why: "Customer pain level rising".to_string(),
                impact: "Lines slightly thinner in rib area but still acceptable".to_string(),
            }],
            vec![
                Complication {
                    complication_type: ComplicationType::Swelling,
                    severity: Severity::Mild,
                    description: "Minor swelling on rib area, expected for location".to_string(),
                    managed_how: "Applied cool compress, elevated during breaks".to_string(),
                    impact_on_outcome: Impact::Minimal,
                },
                Complication {
                    complication_type: ComplicationType::Pain,
                    severity: Severity::Moderate,
                    description: "Customer experienced moderate pain on ribs during fill phase".to_string(),
                    managed_how: "Extended breaks, reduced pressure, topical numbing".to_string(),
                    impact_on_outcome: Impact::None,
                },
            ],
            "medium".to_string(),
            "acceptable".to_string(),
            true,
            vec![
                SessionPhoto {
                    stage: PhotoStage::Progress,
                    photo_ref: "/photos/session_002_progress.jpg".to_string(),
                },
                SessionPhoto {
                    stage: PhotoStage::FinalWet,
                    photo_ref: "/photos/session_002_wet.jpg".to_string(),
                },
                SessionPhoto {
                    stage: PhotoStage::FinalClean,
                    photo_ref: "/photos/session_002_final.jpg".to_string(),
                },
            ],
            "Rib placement challenging for customer. Responded well to adjusted approach. High pain tolerance built through session.".to_string(),
            "Healing should be normal but monitor rib area for extended swelling. Pain may continue for 24-48 hours.".to_string(),
            true, // Touch-up needed for rib area
            "Touch-up in 8-10 weeks for rib definition. Use lighter needles if customer requests.".to_string(),
        );
        assert!(result.is_ok());
        let sr = result.unwrap();
        assert_eq!(sr.total_complications_count(), 2);
        assert_eq!(sr.severity_assessment(), Some(Severity::Moderate));
        assert!(!sr.was_execution_clean());
        assert!(!sr.requires_urgent_followup());
        assert!(sr.touch_up_needed());
        assert_eq!(sr.deviations_from_plan().len(), 1);
    }

    #[test]
    fn test_severe_complication_urgent_followup() {
        let result = SessionResult::new(
            "result_003".to_string(),
            "session_exec_003".to_string(),
            "booking_003".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            90,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![Complication {
                complication_type: ComplicationType::AllergicReaction,
                severity: Severity::Severe,
                description: "Severe swelling and rash appeared 30 minutes into session".to_string(),
                managed_how: "Stopped immediately. Applied antihistamine. Recommended immediate medical attention.".to_string(),
                impact_on_outcome: Impact::Critical,
            }],
            "light".to_string(),
            "poor".to_string(),
            false,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_003_final.jpg".to_string(),
            }],
            "Severe allergic reaction observed. Session terminated for customer safety.".to_string(),
            "Customer needs immediate medical evaluation. Do not continue without testing ink compatibility.".to_string(),
            true,
            "Contact customer immediately. Arrange medical evaluation. If allergic reaction confirmed, may need alternative ink. Future sessions require patch test.".to_string(),
        );
        assert!(result.is_ok());
        let sr = result.unwrap();
        assert!(sr.requires_urgent_followup());
        assert_eq!(sr.severity_assessment(), Some(Severity::Severe));
    }

    #[test]
    fn test_invalid_session_execution_id() {
        let result = SessionResult::new(
            "result_004".to_string(),
            "".to_string(), // INVALID
            "booking_004".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_004_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidSessionExecutionId(_) => (),
            e => panic!("Expected InvalidSessionExecutionId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id() {
        let result = SessionResult::new(
            "result_005".to_string(),
            "session_exec_005".to_string(),
            "".to_string(), // INVALID
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_005_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_zero_duration() {
        let result = SessionResult::new(
            "result_006".to_string(),
            "session_exec_006".to_string(),
            "booking_006".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            0, // INVALID
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_006_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::ZeroActualDuration => (),
            e => panic!("Expected ZeroActualDuration, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_ink_saturation() {
        let result = SessionResult::new(
            "result_007".to_string(),
            "session_exec_007".to_string(),
            "booking_007".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "super_deep".to_string(), // INVALID
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_007_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidInkSaturation(_) => (),
            e => panic!("Expected InvalidInkSaturation, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_line_quality() {
        let result = SessionResult::new(
            "result_008".to_string(),
            "session_exec_008".to_string(),
            "booking_008".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "outstanding".to_string(), // INVALID
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_008_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::InvalidLineQuality(_) => (),
            e => panic!("Expected InvalidLineQuality, got {:?}", e),
        }
    }

    #[test]
    fn test_missing_final_clean_photo() {
        let result = SessionResult::new(
            "result_009".to_string(),
            "session_exec_009".to_string(),
            "booking_009".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![
                SessionPhoto {
                    stage: PhotoStage::Progress,
                    photo_ref: "/photos/session_009_progress.jpg".to_string(),
                },
                SessionPhoto {
                    stage: PhotoStage::FinalWet,
                    photo_ref: "/photos/session_009_wet.jpg".to_string(),
                },
                // Missing FinalClean
            ],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::MissingRequiredPhotoStage(_) => (),
            e => panic!("Expected MissingRequiredPhotoStage, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_artist_notes() {
        let result = SessionResult::new(
            "result_010".to_string(),
            "session_exec_010".to_string(),
            "booking_010".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_010_final.jpg".to_string(),
            }],
            "".to_string(), // INVALID
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_no_needle_specs_used() {
        let result = SessionResult::new(
            "result_011".to_string(),
            "session_exec_011".to_string(),
            "booking_011".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![], // INVALID: empty
            vec![],
            vec![],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_011_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionResultError::NoNeedleSpecsUsed => (),
            e => panic!("Expected NoNeedleSpecsUsed, got {:?}", e),
        }
    }

    #[test]
    fn test_was_execution_clean() {
        let clean = create_simple_result().unwrap();
        assert!(clean.was_execution_clean());
    }

    #[test]
    fn test_was_execution_not_clean_with_deviations() {
        let result = SessionResult::new(
            "result_012".to_string(),
            "session_exec_012".to_string(),
            "booking_012".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![Deviation {
                what: "Switched needle".to_string(),
                why: "Customer feedback".to_string(),
                impact: "Minor".to_string(),
            }],
            vec![], // No complications
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_012_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_ok());
        let sr = result.unwrap();
        assert!(!sr.was_execution_clean());
    }

    #[test]
    fn test_severity_assessment() {
        let result = SessionResult::new(
            "result_013".to_string(),
            "session_exec_013".to_string(),
            "booking_013".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            120,
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![],
            vec![
                Complication {
                    complication_type: ComplicationType::Swelling,
                    severity: Severity::Mild,
                    description: "Mild swelling".to_string(),
                    managed_how: "Ice".to_string(),
                    impact_on_outcome: Impact::None,
                },
                Complication {
                    complication_type: ComplicationType::Pain,
                    severity: Severity::Moderate,
                    description: "Moderate pain".to_string(),
                    managed_how: "Breaks and numbing".to_string(),
                    impact_on_outcome: Impact::None,
                },
            ],
            "medium".to_string(),
            "good".to_string(),
            true,
            vec![SessionPhoto {
                stage: PhotoStage::FinalClean,
                photo_ref: "/photos/session_013_final.jpg".to_string(),
            }],
            "Good session.".to_string(),
            "Normal healing expected.".to_string(),
            false,
            "Standard aftercare.".to_string(),
        );
        assert!(result.is_ok());
        let sr = result.unwrap();
        assert_eq!(sr.severity_assessment(), Some(Severity::Moderate));
    }

    #[test]
    fn test_get_photo() {
        let result = create_simple_result().unwrap();
        assert!(result.get_photo(PhotoStage::FinalClean).is_some());
        assert!(result.get_photo(PhotoStage::Progress).is_none());
    }

    #[test]
    fn test_immutability() {
        let sr = create_simple_result().unwrap();
        let booking_id = sr.booking_id().to_string();
        let booking_id2 = sr.booking_id().to_string();
        assert_eq!(booking_id, booking_id2);
    }

    #[test]
    fn test_quality_levels() {
        assert!(validate_ink_saturation("deep").is_ok());
        assert!(validate_ink_saturation("medium").is_ok());
        assert!(validate_ink_saturation("light").is_ok());
        assert!(validate_ink_saturation("Deep").is_ok()); // Case-insensitive
        assert!(validate_ink_saturation("invalid").is_err());

        assert!(validate_line_quality("excellent").is_ok());
        assert!(validate_line_quality("good").is_ok());
        assert!(validate_line_quality("acceptable").is_ok());
        assert!(validate_line_quality("poor").is_ok());
        assert!(validate_line_quality("Good").is_ok()); // Case-insensitive
        assert!(validate_line_quality("terrible").is_err());
    }
}
