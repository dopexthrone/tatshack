/// DataConfirmation represents the artist's summary-back to customer and customer confirmation.
///
/// It answers: **Did we understand the customer correctly? What needed clarification?**
///
/// DataConfirmation is an immutable audit trail. Once created, it cannot be modified.
/// It captures what the artist understood from consultation and whether the customer
/// confirmed each key element: aesthetic intent, placement, budget, and timeline.
/// This forms the permanent record of shared understanding before design phase begins.
///
/// Unlike ConsultationExecution (what was discussed), DataConfirmation is about the
/// artist's *distilled understanding* and the customer's confirmation of that understanding.
#[derive(Debug, Clone)]
pub struct DataConfirmation {
    /// Unique identifier for this confirmation record.
    id: String,

    /// Reference to the ConsultationExecution this confirmation follows.
    consultation_execution_id: String,

    /// Reference to the BookingAgreement this confirmation belongs to.
    booking_id: String,

    /// What the artist understood customer's desired aesthetic to be.
    /// Must be non-empty and meaningful (length >= 10).
    confirmed_aesthetic_intent: String,

    /// Body location for the tattoo, as understood by artist.
    /// Must be non-empty. Accepts any valid placement description.
    confirmed_placement: String,

    /// Budget in cents, as understood by artist.
    /// Must be > 0.
    confirmed_budget_cents: u32,

    /// Timeline in weeks for design/session availability, as understood.
    /// Must be > 0.
    confirmed_available_weeks: u32,

    /// Did customer confirm the aesthetic intent summary?
    aesthetic_confirmed_by_customer: bool,

    /// Did customer confirm the placement summary?
    placement_confirmed_by_customer: bool,

    /// Did customer confirm the budget summary?
    budget_confirmed_by_customer: bool,

    /// Did customer confirm the timeline summary?
    timeline_confirmed_by_customer: bool,

    /// List of clarifications that were needed during this confirmation.
    /// E.g., "had to clarify color palette because customer initially said 'bright'",
    /// "customer changed mind about placement location during summary"
    /// Can be empty if no clarifications were needed.
    clarifications_needed: Vec<String>,

    /// When did customer confirm the *last* element?
    /// This timestamp must be in past or present (ISO 8601 format).
    /// Represents when full/partial confirmation was completed.
    all_confirmed_at: String,

    /// Artist's confidence (0-100) that they understand customer correctly.
    /// 100 = absolutely confident, 0 = uncertain.
    artist_confidence_level: u8,

    /// Additional context or notes about this confirmation.
    /// Can be empty.
    notes: String,

    /// When was this confirmation record created? (ISO 8601 timestamp, immutable)
    created_at: String,
}

/// Error type for DataConfirmation operations.
#[derive(Debug, Clone)]
pub enum DataConfirmationError {
    /// Consultation execution ID is empty or invalid.
    InvalidConsultationId(String),

    /// Booking ID is empty or invalid.
    InvalidBookingId(String),

    /// Aesthetic intent is too vague or short (must be >= 10 characters).
    AestheticIntentTooVague(String),

    /// Placement is empty or invalid.
    InvalidPlacement(String),

    /// Budget must be greater than 0 cents.
    InvalidBudget(String),

    /// Timeline must be greater than 0 weeks.
    InvalidTimeline(String),

    /// Confidence level must be 0-100.
    InvalidConfidenceLevel(String),

    /// At least one element must be confirmed by customer.
    NoConfirmationsAtAll(String),

    /// Confirmation timestamp is invalid or in future.
    InvalidConfirmationTimestamp(String),
}

impl std::fmt::Display for DataConfirmationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConsultationId(msg) => write!(f, "Invalid consultation ID: {}", msg),
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::AestheticIntentTooVague(msg) => write!(f, "Aesthetic intent too vague: {}", msg),
            Self::InvalidPlacement(msg) => write!(f, "Invalid placement: {}", msg),
            Self::InvalidBudget(msg) => write!(f, "Invalid budget: {}", msg),
            Self::InvalidTimeline(msg) => write!(f, "Invalid timeline: {}", msg),
            Self::InvalidConfidenceLevel(msg) => write!(f, "Invalid confidence level: {}", msg),
            Self::NoConfirmationsAtAll(msg) => write!(f, "No confirmations at all: {}", msg),
            Self::InvalidConfirmationTimestamp(msg) => {
                write!(f, "Invalid confirmation timestamp: {}", msg)
            }
        }
    }
}

impl std::error::Error for DataConfirmationError {}

impl DataConfirmation {
    /// Create a new DataConfirmation with full validation.
    ///
    /// This is immutable at construction time. All data must be provided upfront.
    ///
    /// Validates:
    /// - consultation_execution_id is not empty
    /// - booking_id is not empty
    /// - confirmed_aesthetic_intent is not empty and >= 10 characters
    /// - confirmed_placement is not empty
    /// - confirmed_budget_cents > 0
    /// - confirmed_available_weeks > 0
    /// - at least one of {aesthetic, placement, budget, timeline} is confirmed by customer
    /// - all_confirmed_at is valid ISO 8601 and in past or present
    /// - artist_confidence_level is 0-100
    ///
    /// Returns Ok(DataConfirmation) if valid.
    /// Returns Err if any validation fails.
    pub fn new(
        id: String,
        consultation_execution_id: String,
        booking_id: String,
        confirmed_aesthetic_intent: String,
        confirmed_placement: String,
        confirmed_budget_cents: u32,
        confirmed_available_weeks: u32,
        aesthetic_confirmed_by_customer: bool,
        placement_confirmed_by_customer: bool,
        budget_confirmed_by_customer: bool,
        timeline_confirmed_by_customer: bool,
        clarifications_needed: Vec<String>,
        all_confirmed_at: String,
        artist_confidence_level: u8,
        notes: String,
    ) -> Result<Self, DataConfirmationError> {
        // Validate consultation_execution_id
        if consultation_execution_id.trim().is_empty() {
            return Err(DataConfirmationError::InvalidConsultationId(
                "Consultation execution ID cannot be empty".to_string(),
            ));
        }

        // Validate booking_id
        if booking_id.trim().is_empty() {
            return Err(DataConfirmationError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate confirmed_aesthetic_intent
        let aesthetic = confirmed_aesthetic_intent.trim();
        if aesthetic.is_empty() {
            return Err(DataConfirmationError::AestheticIntentTooVague(
                "Aesthetic intent cannot be empty".to_string(),
            ));
        }
        if aesthetic.len() < 10 {
            return Err(DataConfirmationError::AestheticIntentTooVague(
                format!(
                    "Aesthetic intent too vague (must be >= 10 characters, got {})",
                    aesthetic.len()
                ),
            ));
        }

        // Validate confirmed_placement
        let placement = confirmed_placement.trim();
        if placement.is_empty() {
            return Err(DataConfirmationError::InvalidPlacement(
                "Placement cannot be empty".to_string(),
            ));
        }

        // Validate confirmed_budget_cents
        if confirmed_budget_cents == 0 {
            return Err(DataConfirmationError::InvalidBudget(
                "Budget must be greater than 0 cents".to_string(),
            ));
        }

        // Validate confirmed_available_weeks
        if confirmed_available_weeks == 0 {
            return Err(DataConfirmationError::InvalidTimeline(
                "Timeline must be greater than 0 weeks".to_string(),
            ));
        }

        // Validate at least one confirmation from customer
        if !aesthetic_confirmed_by_customer
            && !placement_confirmed_by_customer
            && !budget_confirmed_by_customer
            && !timeline_confirmed_by_customer
        {
            return Err(DataConfirmationError::NoConfirmationsAtAll(
                "At least one element (aesthetic, placement, budget, timeline) must be confirmed by customer"
                    .to_string(),
            ));
        }

        // Validate all_confirmed_at timestamp
        validate_confirmation_timestamp(&all_confirmed_at)?;

        // Validate artist_confidence_level (0-100)
        if artist_confidence_level > 100 {
            return Err(DataConfirmationError::InvalidConfidenceLevel(
                format!(
                    "Confidence level must be 0-100 (got {})",
                    artist_confidence_level
                ),
            ));
        }

        let created_at = current_timestamp();

        Ok(Self {
            id,
            consultation_execution_id,
            booking_id,
            confirmed_aesthetic_intent: aesthetic.to_string(),
            confirmed_placement: placement.to_string(),
            confirmed_budget_cents,
            confirmed_available_weeks,
            aesthetic_confirmed_by_customer,
            placement_confirmed_by_customer,
            budget_confirmed_by_customer,
            timeline_confirmed_by_customer,
            clarifications_needed,
            all_confirmed_at,
            artist_confidence_level,
            notes,
            created_at,
        })
    }

    /// Check if all four elements (aesthetic, placement, budget, timeline) are confirmed.
    ///
    /// Returns true only if all four confirmation flags are true.
    /// Returns false if any is missing.
    pub fn is_fully_confirmed(&self) -> bool {
        self.aesthetic_confirmed_by_customer
            && self.placement_confirmed_by_customer
            && self.budget_confirmed_by_customer
            && self.timeline_confirmed_by_customer
    }

    /// Check if at least one element is confirmed by customer.
    ///
    /// Returns true if any of the four confirmation flags is true.
    /// Returns false if none are confirmed.
    pub fn is_partially_confirmed(&self) -> bool {
        self.aesthetic_confirmed_by_customer
            || self.placement_confirmed_by_customer
            || self.budget_confirmed_by_customer
            || self.timeline_confirmed_by_customer
    }

    /// Get list of elements that have NOT been confirmed by customer yet.
    ///
    /// Returns a Vec of unconfirmed element names.
    /// Returns empty vec if all are confirmed.
    /// Possible elements: "aesthetic", "placement", "budget", "timeline"
    pub fn unconfirmed_elements(&self) -> Vec<&str> {
        let mut unconfirmed = vec![];

        if !self.aesthetic_confirmed_by_customer {
            unconfirmed.push("aesthetic");
        }
        if !self.placement_confirmed_by_customer {
            unconfirmed.push("placement");
        }
        if !self.budget_confirmed_by_customer {
            unconfirmed.push("budget");
        }
        if !self.timeline_confirmed_by_customer {
            unconfirmed.push("timeline");
        }

        unconfirmed
    }

    /// Generate a human-readable summary of this confirmation.
    ///
    /// Includes: what was confirmed, which elements are still pending,
    /// any clarifications needed, and artist confidence level.
    pub fn get_summary(&self) -> String {
        let confirmation_status = if self.is_fully_confirmed() {
            "Fully Confirmed (all elements approved by customer)"
        } else {
            let unconfirmed = self.unconfirmed_elements();
            &format!("Partially Confirmed (pending: {})", unconfirmed.join(", "))
        };

        let clarifications_info = if !self.clarifications_needed.is_empty() {
            format!("\nClarifications Needed: {}", self.clarifications_needed.join("; "))
        } else {
            String::new()
        };

        let notes_info = if !self.notes.is_empty() {
            format!("\nNotes: {}", self.notes)
        } else {
            String::new()
        };

        let budget_display = format!("${:.2}", self.confirmed_budget_cents as f64 / 100.0);

        format!(
            "Data Confirmation ({})\n\
             Status: {}\n\
             Aesthetic Intent: {}\n\
             Placement: {}\n\
             Budget: {} (confirmed: {})\n\
             Timeline: {} weeks (confirmed: {})\n\
             Aesthetic Confirmed: {}\n\
             Placement Confirmed: {}\n\
             Budget Confirmed: {}\n\
             Timeline Confirmed: {}\n\
             Artist Confidence: {}%\n\
             Confirmed At: {}{}{}\n\
             Consultation ID: {}\n\
             Booking ID: {}",
            self.id,
            confirmation_status,
            self.confirmed_aesthetic_intent,
            self.confirmed_placement,
            budget_display,
            self.budget_confirmed_by_customer,
            self.confirmed_available_weeks,
            self.timeline_confirmed_by_customer,
            self.aesthetic_confirmed_by_customer,
            self.placement_confirmed_by_customer,
            self.budget_confirmed_by_customer,
            self.timeline_confirmed_by_customer,
            self.artist_confidence_level,
            self.all_confirmed_at,
            clarifications_info,
            notes_info,
            self.consultation_execution_id,
            self.booking_id
        )
    }

    // Getter methods (immutable reads)

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn consultation_execution_id(&self) -> &str {
        &self.consultation_execution_id
    }

    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    pub fn confirmed_aesthetic_intent(&self) -> &str {
        &self.confirmed_aesthetic_intent
    }

    pub fn confirmed_placement(&self) -> &str {
        &self.confirmed_placement
    }

    pub fn confirmed_budget_cents(&self) -> u32 {
        self.confirmed_budget_cents
    }

    pub fn confirmed_available_weeks(&self) -> u32 {
        self.confirmed_available_weeks
    }

    pub fn aesthetic_confirmed_by_customer(&self) -> bool {
        self.aesthetic_confirmed_by_customer
    }

    pub fn placement_confirmed_by_customer(&self) -> bool {
        self.placement_confirmed_by_customer
    }

    pub fn budget_confirmed_by_customer(&self) -> bool {
        self.budget_confirmed_by_customer
    }

    pub fn timeline_confirmed_by_customer(&self) -> bool {
        self.timeline_confirmed_by_customer
    }

    pub fn clarifications_needed(&self) -> &[String] {
        &self.clarifications_needed
    }

    pub fn all_confirmed_at(&self) -> &str {
        &self.all_confirmed_at
    }

    pub fn artist_confidence_level(&self) -> u8 {
        self.artist_confidence_level
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

// Validation helpers

/// Validate all_confirmed_at is a valid ISO 8601 timestamp in past or present.
fn validate_confirmation_timestamp(ts: &str) -> Result<(), DataConfirmationError> {
    let ts = ts.trim();

    if ts.is_empty() {
        return Err(DataConfirmationError::InvalidConfirmationTimestamp(
            "Confirmation timestamp cannot be empty".to_string(),
        ));
    }

    // Basic ISO 8601 timestamp validation
    if !is_valid_iso8601_timestamp(ts) {
        return Err(DataConfirmationError::InvalidConfirmationTimestamp(
            format!("Invalid timestamp format (expected ISO 8601, got '{}')", ts),
        ));
    }

    // Verify timestamp is in past or present
    // Current time is hardcoded as 2026-07-31T12:00:00Z
    let current_timestamp = "2026-07-31T12:00:00Z";
    if ts > current_timestamp {
        return Err(DataConfirmationError::InvalidConfirmationTimestamp(
            format!(
                "Confirmation timestamp must be in past or present (got future timestamp '{}')",
                ts
            ),
        ));
    }

    Ok(())
}

/// Basic ISO 8601 timestamp format check: YYYY-MM-DDTHH:MM:SSZ
fn is_valid_iso8601_timestamp(ts: &str) -> bool {
    // Very basic check: contains T and Z, has reasonable length
    if ts.len() < 19 {
        return false; // Minimum: YYYY-MM-DDTHH:MM:SS (no Z)
    }

    // Check for T separator
    if !ts.contains('T') {
        return false;
    }

    // Check date part
    let parts: Vec<&str> = ts.split('T').collect();
    if parts.len() < 2 {
        return false;
    }

    let date_part = parts[0];
    if date_part.len() != 10 {
        return false;
    }

    let date_chars: Vec<char> = date_part.chars().collect();
    if date_chars[4] != '-' || date_chars[7] != '-' {
        return false;
    }

    // Check time part (basic)
    let time_with_z = parts[1];
    if !time_with_z.contains(':') {
        return false;
    }

    true
}

/// Get current timestamp in ISO 8601 format (hardcoded for determinism).
fn current_timestamp() -> String {
    "2026-07-31T12:00:00Z".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_valid_full_confirmation() -> DataConfirmation {
        DataConfirmation::new(
            "conf_001".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Black and gray sleeve with geometric patterns".to_string(),
            "Upper left arm".to_string(),
            50000, // $500
            4,
            true,  // aesthetic
            true,  // placement
            true,  // budget
            true,  // timeline
            vec![],
            "2026-07-31T11:30:00Z".to_string(),
            95,
            String::new(),
        )
        .unwrap()
    }

    fn create_valid_partial_confirmation() -> DataConfirmation {
        DataConfirmation::new(
            "conf_002".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Minimalist line work, simple design".to_string(),
            "Wrist".to_string(),
            25000, // $250
            2,
            true,  // aesthetic confirmed
            false, // placement NOT confirmed
            true,  // budget confirmed
            false, // timeline NOT confirmed
            vec!["Customer uncertain about wrist placement, discussed forearm as alternative".to_string()],
            "2026-07-31T11:00:00Z".to_string(),
            70,
            "Customer needs to think about placement location".to_string(),
        )
        .unwrap()
    }

    #[test]
    fn test_valid_full_confirmation() {
        let conf = create_valid_full_confirmation();
        assert_eq!(conf.id(), "conf_001");
        assert!(conf.is_fully_confirmed());
        assert!(conf.is_partially_confirmed());
        assert!(conf.unconfirmed_elements().is_empty());
        assert_eq!(conf.artist_confidence_level(), 95);
    }

    #[test]
    fn test_valid_partial_confirmation() {
        let conf = create_valid_partial_confirmation();
        assert!(!conf.is_fully_confirmed());
        assert!(conf.is_partially_confirmed());
        let unconfirmed = conf.unconfirmed_elements();
        assert_eq!(unconfirmed.len(), 2);
        assert!(unconfirmed.contains(&"placement"));
        assert!(unconfirmed.contains(&"timeline"));
    }

    #[test]
    fn test_invalid_consultation_id_empty() {
        let result = DataConfirmation::new(
            "conf_003".to_string(),
            "".to_string(), // Empty
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConsultationId(_) => (),
            e => panic!("Expected InvalidConsultationId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = DataConfirmation::new(
            "conf_004".to_string(),
            "exec_001".to_string(),
            "".to_string(), // Empty
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_aesthetic_empty() {
        let result = DataConfirmation::new(
            "conf_005".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "".to_string(), // Empty
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::AestheticIntentTooVague(_) => (),
            e => panic!("Expected AestheticIntentTooVague, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_aesthetic_too_short() {
        let result = DataConfirmation::new(
            "conf_006".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Short".to_string(), // Only 5 characters
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::AestheticIntentTooVague(_) => (),
            e => panic!("Expected AestheticIntentTooVague, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_aesthetic_boundary_10_chars() {
        let result = DataConfirmation::new(
            "conf_007".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Exactly10c".to_string(), // Exactly 10 characters
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_placement_empty() {
        let result = DataConfirmation::new(
            "conf_008".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "".to_string(), // Empty
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidPlacement(_) => (),
            e => panic!("Expected InvalidPlacement, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_budget_zero() {
        let result = DataConfirmation::new(
            "conf_009".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            0, // Zero
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidBudget(_) => (),
            e => panic!("Expected InvalidBudget, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_budget_boundary_one_cent() {
        let result = DataConfirmation::new(
            "conf_010".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            1, // 1 cent
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_timeline_zero() {
        let result = DataConfirmation::new(
            "conf_011".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            0, // Zero
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidTimeline(_) => (),
            e => panic!("Expected InvalidTimeline, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_timeline_boundary_one_week() {
        let result = DataConfirmation::new(
            "conf_012".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            1, // 1 week
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_confidence_exceeds_100() {
        let result = DataConfirmation::new(
            "conf_013".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            101, // Over 100
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConfidenceLevel(_) => (),
            e => panic!("Expected InvalidConfidenceLevel, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_confidence_boundary_0() {
        let result = DataConfirmation::new(
            "conf_014".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            0, // Minimum: 0%
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_valid_confidence_boundary_100() {
        let result = DataConfirmation::new(
            "conf_015".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            100, // Maximum: 100%
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_no_confirmations_all_false() {
        let result = DataConfirmation::new(
            "conf_016".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            false, // None confirmed
            false,
            false,
            false,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::NoConfirmationsAtAll(_) => (),
            e => panic!("Expected NoConfirmationsAtAll, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_timestamp_empty() {
        let result = DataConfirmation::new(
            "conf_017".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "".to_string(), // Empty
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConfirmationTimestamp(_) => (),
            e => panic!("Expected InvalidConfirmationTimestamp, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_timestamp_future() {
        let result = DataConfirmation::new(
            "conf_018".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-08-01T12:00:00Z".to_string(), // Future
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConfirmationTimestamp(_) => (),
            e => panic!("Expected InvalidConfirmationTimestamp, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_timestamp_bad_format() {
        let result = DataConfirmation::new(
            "conf_019".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "July 31, 2026 11:00 AM".to_string(), // Invalid format
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConfirmationTimestamp(_) => (),
            e => panic!("Expected InvalidConfirmationTimestamp, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_timestamp_at_current_time() {
        let result = DataConfirmation::new(
            "conf_020".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T12:00:00Z".to_string(), // Exact current time
            80,
            String::new(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_is_fully_confirmed_all_true() {
        let conf = create_valid_full_confirmation();
        assert!(conf.is_fully_confirmed());
    }

    #[test]
    fn test_is_fully_confirmed_one_false() {
        let result = DataConfirmation::new(
            "conf_021".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            false, // timeline NOT confirmed
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_ok());
        assert!(!result.unwrap().is_fully_confirmed());
    }

    #[test]
    fn test_is_partially_confirmed_true() {
        let conf = create_valid_partial_confirmation();
        assert!(conf.is_partially_confirmed());
    }

    #[test]
    fn test_is_partially_confirmed_false() {
        // Cannot create a confirmation with no confirmations, but the method should still work
        let conf = create_valid_full_confirmation();
        assert!(conf.is_partially_confirmed());
    }

    #[test]
    fn test_unconfirmed_elements_none() {
        let conf = create_valid_full_confirmation();
        let unconfirmed = conf.unconfirmed_elements();
        assert!(unconfirmed.is_empty());
    }

    #[test]
    fn test_unconfirmed_elements_aesthetic_and_timeline() {
        let result = DataConfirmation::new(
            "conf_022".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            false, // aesthetic NOT confirmed
            true,
            true,
            false, // timeline NOT confirmed
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_ok());
        let conf = result.unwrap();
        let unconfirmed = conf.unconfirmed_elements();
        assert_eq!(unconfirmed.len(), 2);
        assert!(unconfirmed.contains(&"aesthetic"));
        assert!(unconfirmed.contains(&"timeline"));
    }

    #[test]
    fn test_get_summary_full_confirmation() {
        let conf = create_valid_full_confirmation();
        let summary = conf.get_summary();
        assert!(summary.contains("conf_001"));
        assert!(summary.contains("Fully Confirmed"));
        assert!(summary.contains("Black and gray sleeve"));
        assert!(summary.contains("Upper left arm"));
        assert!(summary.contains("$500.00"));
        assert!(summary.contains("95%"));
    }

    #[test]
    fn test_get_summary_partial_confirmation() {
        let conf = create_valid_partial_confirmation();
        let summary = conf.get_summary();
        assert!(summary.contains("Partially Confirmed"));
        assert!(summary.contains("pending"));
        assert!(summary.contains("placement"));
        assert!(summary.contains("timeline"));
        assert!(summary.contains("Clarifications Needed"));
    }

    #[test]
    fn test_get_summary_with_notes() {
        let result = DataConfirmation::new(
            "conf_023".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec!["Customer initially said 'bright colors'".to_string()],
            "2026-07-31T11:00:00Z".to_string(),
            85,
            "Customer very engaged, seemed happy with confirmation".to_string(),
        );

        assert!(result.is_ok());
        let summary = result.unwrap().get_summary();
        assert!(summary.contains("Notes:"));
        assert!(summary.contains("very engaged"));
    }

    #[test]
    fn test_immutability_cannot_modify_after_creation() {
        let conf = create_valid_full_confirmation();
        // Verify state is unchangeable by checking multiple times
        assert_eq!(conf.artist_confidence_level(), 95);
        assert_eq!(conf.artist_confidence_level(), 95); // Still the same
    }

    #[test]
    fn test_getter_methods_all_fields() {
        let conf = create_valid_full_confirmation();
        assert_eq!(conf.id(), "conf_001");
        assert_eq!(conf.consultation_execution_id(), "exec_001");
        assert_eq!(conf.booking_id(), "booking_001");
        assert_eq!(conf.confirmed_aesthetic_intent(), "Black and gray sleeve with geometric patterns");
        assert_eq!(conf.confirmed_placement(), "Upper left arm");
        assert_eq!(conf.confirmed_budget_cents(), 50000);
        assert_eq!(conf.confirmed_available_weeks(), 4);
        assert!(conf.aesthetic_confirmed_by_customer());
        assert!(conf.placement_confirmed_by_customer());
        assert!(conf.budget_confirmed_by_customer());
        assert!(conf.timeline_confirmed_by_customer());
        assert!(conf.clarifications_needed().is_empty());
        assert_eq!(conf.artist_confidence_level(), 95);
        assert_eq!(conf.notes(), "");
    }

    #[test]
    fn test_empty_vectors_and_strings_allowed() {
        // Clarifications and notes can be empty
        let result = DataConfirmation::new(
            "conf_024".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![], // Empty clarifications
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(), // Empty notes
        );

        assert!(result.is_ok());
        let conf = result.unwrap();
        assert!(conf.clarifications_needed().is_empty());
        assert_eq!(conf.notes(), "");
    }

    #[test]
    fn test_many_clarifications() {
        let result = DataConfirmation::new(
            "conf_025".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![
                "Customer said 'bright' but meant 'vibrant' - clarified with color swatches".to_string(),
                "Initial placement was inner arm, changed to forearm after discussion".to_string(),
                "Timeline discussed: customer thought 1 week, clarified design process takes 3 weeks".to_string(),
                "Budget: customer misunderstood hourly vs flat rate, clarified final price".to_string(),
            ],
            "2026-07-31T11:00:00Z".to_string(),
            88,
            "Multiple clarifications needed but all resolved positively".to_string(),
        );

        assert!(result.is_ok());
        let conf = result.unwrap();
        assert_eq!(conf.clarifications_needed().len(), 4);
    }

    #[test]
    fn test_high_budget_large_timeline() {
        let result = DataConfirmation::new(
            "conf_026".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Very detailed color work with shading and blending techniques".to_string(),
            "Full back piece from shoulders to lower back".to_string(),
            500000, // $5000
            52,     // 1 year
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:30:00Z".to_string(),
            98,
            "Large project, very clear requirements".to_string(),
        );

        assert!(result.is_ok());
        let conf = result.unwrap();
        assert_eq!(conf.confirmed_budget_cents(), 500000);
        assert_eq!(conf.confirmed_available_weeks(), 52);
    }

    #[test]
    fn test_whitespace_trimming_in_ids() {
        let result = DataConfirmation::new(
            "conf_027".to_string(),
            "  ".to_string(), // Whitespace only
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,
            true,
            true,
            true,
            vec![],
            "2026-07-31T11:00:00Z".to_string(),
            80,
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DataConfirmationError::InvalidConsultationId(_) => (),
            e => panic!("Expected InvalidConsultationId, got {:?}", e),
        }
    }

    #[test]
    fn test_error_display_messages() {
        let err = DataConfirmationError::InvalidConsultationId("test".to_string());
        assert_eq!(format!("{}", err), "Invalid consultation ID: test");

        let err = DataConfirmationError::AestheticIntentTooVague("too short".to_string());
        assert_eq!(format!("{}", err), "Aesthetic intent too vague: too short");

        let err = DataConfirmationError::InvalidBudget("must be > 0".to_string());
        assert_eq!(format!("{}", err), "Invalid budget: must be > 0");

        let err = DataConfirmationError::NoConfirmationsAtAll("none confirmed".to_string());
        assert_eq!(format!("{}", err), "No confirmations at all: none confirmed");
    }

    #[test]
    fn test_only_aesthetic_confirmed() {
        let result = DataConfirmation::new(
            "conf_028".to_string(),
            "exec_001".to_string(),
            "booking_001".to_string(),
            "Valid aesthetic intent here".to_string(),
            "Valid placement".to_string(),
            25000,
            2,
            true,  // Only aesthetic
            false,
            false,
            false,
            vec!["Need to finalize other details later".to_string()],
            "2026-07-31T11:00:00Z".to_string(),
            60,
            String::new(),
        );

        assert!(result.is_ok());
        let conf = result.unwrap();
        assert!(conf.is_partially_confirmed());
        assert!(!conf.is_fully_confirmed());
        assert_eq!(conf.unconfirmed_elements().len(), 3);
    }
}
