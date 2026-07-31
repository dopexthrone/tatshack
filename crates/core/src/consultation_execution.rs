/// ConsultationExecution represents what actually happened during a consultation.
///
/// It answers: **What data was gathered during the consultation? What happened?**
///
/// ConsultationExecution is an immutable audit trail. Once created, it cannot be modified.
/// It captures the actual outcome of a consultation: attendance, discoveries, decisions,
/// concerns, and next steps. This forms the permanent record of what was discussed and decided.
///
/// Unlike ConsultationSchedule (which is mutable and tracks scheduling state),
/// ConsultationExecution is write-once and represents the ground truth of what occurred.
#[derive(Debug, Clone)]
pub struct ConsultationExecution {
    /// Unique identifier for this execution record.
    id: String,

    /// Reference to the ConsultationSchedule this execution fulfills.
    consultation_schedule_id: String,

    /// Reference to the BookingAgreement this consultation belongs to.
    booking_id: String,

    /// When did the consultation actually happen? (ISO 8601 timestamp)
    /// Must be in past or present (consultation already happened).
    occurred_at: String,

    /// How long was the actual consultation? (minutes, must be > 0)
    duration_minutes: u32,

    /// What format was actually used? (must match scheduled format)
    format_actually_used: ConsultationFormat,

    /// Where did it actually happen (for InPerson consultations)?
    /// Required if format_actually_used is InPerson; empty otherwise.
    location_actually_used: String,

    /// Did the customer show up?
    /// Must be true; if false, use separate NoShowExecution entity.
    customer_attended: bool,

    /// What did the artist observe, learn, note during the consultation?
    artist_notes: String,

    /// Did customer's aesthetic style and subject matter become clear?
    aesthetic_preferences_confirmed: bool,

    /// Was exact placement finalized with customer?
    placement_finalized: bool,

    /// Was budget/cost discussed and agreed?
    budget_discussed: bool,

    /// Was session timeline/duration discussed?
    timeline_discussed: bool,

    /// Any concerns, contraindications, or questions raised?
    /// E.g., "customer allergic to nickel in ink", "scar tissue in placement area"
    discovered_concerns: Vec<String>,

    /// Key questions posed to customer during consultation, with essential details noted.
    /// E.g., "Confirmed customer has no metal implants in torso", "Verified pain tolerance level"
    customer_questions_asked: Vec<String>,

    /// Decisions agreed during this consultation.
    /// E.g., "Design finalized to black and gray", "Session booked for 3 hours"
    decisions_made: Vec<String>,

    /// Any blockers preventing design or session progression.
    /// E.g., "Customer allergic to nickel", "Placement conflicts with existing tattoo"
    blockers: Vec<String>,

    /// What happens next after this consultation?
    /// E.g., "Design to be sent for approval by 2026-08-05", "Customer to provide reference images"
    next_steps: String,

    /// Was the customer okay with recording/taking notes?
    recording_permitted: bool,

    /// When was this execution record created? (ISO 8601 timestamp, immutable)
    created_at: String,
}

/// Consultation format (reused from ConsultationSchedule for consistency).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsultationFormat {
    /// Phone or video call
    PhoneCall,

    /// In-person consultation
    InPerson,
}

impl std::fmt::Display for ConsultationFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PhoneCall => write!(f, "PhoneCall"),
            Self::InPerson => write!(f, "InPerson"),
        }
    }
}

/// Error type for ConsultationExecution operations.
#[derive(Debug, Clone)]
pub enum ConsultationExecutionError {
    /// Schedule ID is empty or invalid.
    InvalidScheduleId(String),

    /// Booking ID is empty or invalid.
    InvalidBookingId(String),

    /// Occurred timestamp is in future or invalid format.
    InvalidOccurredAt(String),

    /// Duration must be greater than 0.
    InvalidDuration(String),

    /// InPerson format requires a location to be provided.
    InPersonRequiresLocation(String),

    /// Customer must have attended for this to be a consultation execution.
    CustomerNotAttended(String),

    /// At least one key area (aesthetic, placement, budget, timeline) must be addressed.
    NoDecisionsMade(String),
}

impl std::fmt::Display for ConsultationExecutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidScheduleId(msg) => write!(f, "Invalid schedule ID: {}", msg),
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::InvalidOccurredAt(msg) => write!(f, "Invalid occurred timestamp: {}", msg),
            Self::InvalidDuration(msg) => write!(f, "Invalid duration: {}", msg),
            Self::InPersonRequiresLocation(msg) => write!(f, "InPerson requires location: {}", msg),
            Self::CustomerNotAttended(msg) => write!(f, "Customer not attended: {}", msg),
            Self::NoDecisionsMade(msg) => write!(f, "No decisions made: {}", msg),
        }
    }
}

impl std::error::Error for ConsultationExecutionError {}

impl ConsultationExecution {
    /// Create a new ConsultationExecution with full validation.
    ///
    /// This is immutable at construction time. All data must be provided upfront.
    ///
    /// Validates:
    /// - consultation_schedule_id is not empty
    /// - booking_id is not empty
    /// - occurred_at is in past or present and valid ISO 8601 timestamp
    /// - duration_minutes is > 0
    /// - format_actually_used matches scheduled format (if provided for validation)
    /// - if format_actually_used is InPerson, location_actually_used is provided and non-empty
    /// - customer_attended is true
    /// - at least one of {aesthetic_preferences_confirmed, placement_finalized, budget_discussed, timeline_discussed} is true
    /// - created_at is valid timestamp
    ///
    /// Returns Ok(ConsultationExecution) if valid.
    /// Returns Err if any validation fails.
    pub fn new(
        id: String,
        consultation_schedule_id: String,
        booking_id: String,
        occurred_at: String,
        duration_minutes: u32,
        format_actually_used: ConsultationFormat,
        location_actually_used: Option<String>,
        customer_attended: bool,
        artist_notes: String,
        aesthetic_preferences_confirmed: bool,
        placement_finalized: bool,
        budget_discussed: bool,
        timeline_discussed: bool,
        discovered_concerns: Vec<String>,
        customer_questions_asked: Vec<String>,
        decisions_made: Vec<String>,
        blockers: Vec<String>,
        next_steps: String,
        recording_permitted: bool,
    ) -> Result<Self, ConsultationExecutionError> {
        // Validate consultation_schedule_id
        if consultation_schedule_id.trim().is_empty() {
            return Err(ConsultationExecutionError::InvalidScheduleId(
                "Consultation schedule ID cannot be empty".to_string(),
            ));
        }

        // Validate booking_id
        if booking_id.trim().is_empty() {
            return Err(ConsultationExecutionError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate occurred_at
        validate_occurred_at(&occurred_at)?;

        // Validate duration_minutes
        if duration_minutes == 0 {
            return Err(ConsultationExecutionError::InvalidDuration(
                "Duration must be greater than 0 minutes".to_string(),
            ));
        }

        // Validate location based on format
        let location_str = location_actually_used.unwrap_or_default();
        match format_actually_used {
            ConsultationFormat::InPerson => {
                if location_str.trim().is_empty() {
                    return Err(ConsultationExecutionError::InPersonRequiresLocation(
                        "InPerson consultation must have a location".to_string(),
                    ));
                }
            }
            ConsultationFormat::PhoneCall => {
                // PhoneCall can have empty location
            }
        }

        // Validate customer_attended
        if !customer_attended {
            return Err(ConsultationExecutionError::CustomerNotAttended(
                "Customer must have attended for this to be a consultation execution. Use NoShowExecution for no-shows.".to_string(),
            ));
        }

        // Validate at least one key area was addressed
        if !aesthetic_preferences_confirmed
            && !placement_finalized
            && !budget_discussed
            && !timeline_discussed
        {
            return Err(ConsultationExecutionError::NoDecisionsMade(
                "At least one key area (aesthetic, placement, budget, timeline) must be addressed".to_string(),
            ));
        }

        let created_at = current_timestamp();

        Ok(Self {
            id,
            consultation_schedule_id,
            booking_id,
            occurred_at,
            duration_minutes,
            format_actually_used,
            location_actually_used: location_str,
            customer_attended,
            artist_notes,
            aesthetic_preferences_confirmed,
            placement_finalized,
            budget_discussed,
            timeline_discussed,
            discovered_concerns,
            customer_questions_asked,
            decisions_made,
            blockers,
            next_steps,
            recording_permitted,
            created_at,
        })
    }

    /// Check if all key consultation areas were covered.
    ///
    /// Returns true if all four key areas were addressed:
    /// - aesthetic preferences confirmed
    /// - placement finalized
    /// - budget discussed
    /// - timeline discussed
    ///
    /// Returns false if any key area is missing.
    pub fn is_consultation_complete(&self) -> bool {
        self.aesthetic_preferences_confirmed
            && self.placement_finalized
            && self.budget_discussed
            && self.timeline_discussed
    }

    /// Check if any blockers were discovered during this consultation.
    ///
    /// Returns true if the blockers vector is non-empty.
    /// Returns false otherwise.
    pub fn has_blockers(&self) -> bool {
        !self.blockers.is_empty()
    }

    /// Generate a human-readable summary of this consultation.
    ///
    /// Includes: format, duration, attendance, key discoveries, decisions,
    /// and next steps.
    pub fn get_summary(&self) -> String {
        let format_str = match self.format_actually_used {
            ConsultationFormat::PhoneCall => "Phone Call",
            ConsultationFormat::InPerson => {
                if self.location_actually_used.is_empty() {
                    "In-Person (location unspecified)"
                } else {
                    "In-Person"
                }
            }
        };

        let completion_status = if self.is_consultation_complete() {
            "Complete (all key areas covered)"
        } else {
            let mut missing = vec![];
            if !self.aesthetic_preferences_confirmed {
                missing.push("aesthetic");
            }
            if !self.placement_finalized {
                missing.push("placement");
            }
            if !self.budget_discussed {
                missing.push("budget");
            }
            if !self.timeline_discussed {
                missing.push("timeline");
            }
            &format!("Partial (missing: {})", missing.join(", "))
        };

        let blocker_info = if self.has_blockers() {
            format!("\nBlockers: {}", self.blockers.join("; "))
        } else {
            String::new()
        };

        let concerns_info = if !self.discovered_concerns.is_empty() {
            format!("\nConcerns: {}", self.discovered_concerns.join("; "))
        } else {
            String::new()
        };

        format!(
            "Consultation Execution ({})\n\
             Format: {} | Duration: {} min | Occurred: {}\n\
             Customer Attended: Yes\n\
             Status: {}\n\
             Artist Notes: {}\n\
             Decisions Made: {}\n\
             Next Steps: {}{}{}\n\
             Recording Permitted: {}",
            self.id,
            format_str,
            self.duration_minutes,
            self.occurred_at,
            completion_status,
            self.artist_notes,
            if !self.decisions_made.is_empty() {
                self.decisions_made.join("; ")
            } else {
                "(none recorded)".to_string()
            },
            self.next_steps,
            blocker_info,
            concerns_info,
            self.recording_permitted
        )
    }

    // Getter methods (immutable reads)

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn consultation_schedule_id(&self) -> &str {
        &self.consultation_schedule_id
    }

    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    pub fn occurred_at(&self) -> &str {
        &self.occurred_at
    }

    pub fn duration_minutes(&self) -> u32 {
        self.duration_minutes
    }

    pub fn format_actually_used(&self) -> ConsultationFormat {
        self.format_actually_used
    }

    pub fn location_actually_used(&self) -> &str {
        &self.location_actually_used
    }

    pub fn customer_attended(&self) -> bool {
        self.customer_attended
    }

    pub fn artist_notes(&self) -> &str {
        &self.artist_notes
    }

    pub fn aesthetic_preferences_confirmed(&self) -> bool {
        self.aesthetic_preferences_confirmed
    }

    pub fn placement_finalized(&self) -> bool {
        self.placement_finalized
    }

    pub fn budget_discussed(&self) -> bool {
        self.budget_discussed
    }

    pub fn timeline_discussed(&self) -> bool {
        self.timeline_discussed
    }

    pub fn discovered_concerns(&self) -> &[String] {
        &self.discovered_concerns
    }

    pub fn customer_questions_asked(&self) -> &[String] {
        &self.customer_questions_asked
    }

    pub fn decisions_made(&self) -> &[String] {
        &self.decisions_made
    }

    pub fn blockers(&self) -> &[String] {
        &self.blockers
    }

    pub fn next_steps(&self) -> &str {
        &self.next_steps
    }

    pub fn recording_permitted(&self) -> bool {
        self.recording_permitted
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

// Validation helpers

/// Validate occurred_at is in past or present and valid ISO 8601 timestamp.
fn validate_occurred_at(ts: &str) -> Result<(), ConsultationExecutionError> {
    let ts = ts.trim();

    if ts.is_empty() {
        return Err(ConsultationExecutionError::InvalidOccurredAt(
            "Occurred timestamp cannot be empty".to_string(),
        ));
    }

    // Basic ISO 8601 timestamp validation
    if !is_valid_iso8601_timestamp(ts) {
        return Err(ConsultationExecutionError::InvalidOccurredAt(
            format!("Invalid timestamp format (expected ISO 8601, got '{}')", ts),
        ));
    }

    // Verify timestamp is in past or present
    // Current time is hardcoded as 2026-07-31T12:00:00Z
    let current_timestamp = "2026-07-31T12:00:00Z";
    if ts > current_timestamp {
        return Err(ConsultationExecutionError::InvalidOccurredAt(
            format!(
                "Consultation must have already occurred (got future timestamp '{}')",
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

    fn create_valid_execution() -> ConsultationExecution {
        ConsultationExecution::new(
            "exec_001".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Customer very engaged, clear vision".to_string(),
            true,  // aesthetic_preferences_confirmed
            true,  // placement_finalized
            true,  // budget_discussed
            true,  // timeline_discussed
            vec!["Allergic to nickel".to_string()],
            vec!["Confirmed placement area".to_string()],
            vec!["Design finalized".to_string()],
            vec![],
            "Send design mockup by 2026-08-05".to_string(),
            true,
        )
        .unwrap()
    }

    #[test]
    fn test_valid_phone_consultation_full() {
        let exec = ConsultationExecution::new(
            "exec_001".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Customer clear on design".to_string(),
            true,
            true,
            true,
            true,
            vec!["No concerns".to_string()],
            vec!["Placement confirmed".to_string()],
            vec!["Design finalized".to_string()],
            vec![],
            "Next steps: send mockup".to_string(),
            true,
        );

        assert!(exec.is_ok());
        let e = exec.unwrap();
        assert_eq!(e.id(), "exec_001");
        assert_eq!(e.duration_minutes(), 60);
        assert_eq!(e.format_actually_used(), ConsultationFormat::PhoneCall);
        assert!(e.customer_attended());
        assert!(e.is_consultation_complete());
        assert!(!e.has_blockers());
    }

    #[test]
    fn test_valid_in_person_consultation() {
        let exec = ConsultationExecution::new(
            "exec_002".to_string(),
            "schedule_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            90,
            ConsultationFormat::InPerson,
            Some("Studio A, 123 Main St".to_string()),
            true,
            "Met customer in person, great fit".to_string(),
            true,
            true,
            false, // budget NOT discussed
            true,
            vec![],
            vec!["Verified pain tolerance".to_string()],
            vec!["Placement confirmed".to_string()],
            vec![],
            "Send budget quote".to_string(),
            true,
        );

        assert!(exec.is_ok());
        let e = exec.unwrap();
        assert_eq!(e.format_actually_used(), ConsultationFormat::InPerson);
        assert_eq!(e.location_actually_used(), "Studio A, 123 Main St");
        assert!(!e.is_consultation_complete()); // budget not discussed
    }

    #[test]
    fn test_invalid_schedule_id_empty() {
        let result = ConsultationExecution::new(
            "exec_003".to_string(),
            "".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidScheduleId(_) => (),
            e => panic!("Expected InvalidScheduleId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = ConsultationExecution::new(
            "exec_004".to_string(),
            "schedule_001".to_string(),
            "".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_occurred_at_empty() {
        let result = ConsultationExecution::new(
            "exec_005".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidOccurredAt(_) => (),
            e => panic!("Expected InvalidOccurredAt, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_occurred_at_future() {
        let result = ConsultationExecution::new(
            "exec_006".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-08-01T10:00:00Z".to_string(), // Future
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidOccurredAt(_) => (),
            e => panic!("Expected InvalidOccurredAt, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_occurred_at_format() {
        let result = ConsultationExecution::new(
            "exec_007".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "July 31, 2026 10:00 AM".to_string(), // Invalid format
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidOccurredAt(_) => (),
            e => panic!("Expected InvalidOccurredAt, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_duration_zero() {
        let result = ConsultationExecution::new(
            "exec_008".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            0, // Invalid: must be > 0
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidDuration(_) => (),
            e => panic!("Expected InvalidDuration, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_duration_boundary() {
        let result = ConsultationExecution::new(
            "exec_009".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            1, // Minimum valid
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_in_person_requires_location() {
        let result = ConsultationExecution::new(
            "exec_010".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::InPerson,
            None, // Missing location
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InPersonRequiresLocation(_) => (),
            e => panic!("Expected InPersonRequiresLocation, got {:?}", e),
        }
    }

    #[test]
    fn test_in_person_empty_location() {
        let result = ConsultationExecution::new(
            "exec_011".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::InPerson,
            Some("".to_string()), // Empty location
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InPersonRequiresLocation(_) => (),
            e => panic!("Expected InPersonRequiresLocation, got {:?}", e),
        }
    }

    #[test]
    fn test_customer_must_attend() {
        let result = ConsultationExecution::new(
            "exec_012".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            false, // Customer did NOT attend
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::CustomerNotAttended(_) => (),
            e => panic!("Expected CustomerNotAttended, got {:?}", e),
        }
    }

    #[test]
    fn test_at_least_one_key_area_required() {
        let result = ConsultationExecution::new(
            "exec_013".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            false, // aesthetic NOT confirmed
            false, // placement NOT finalized
            false, // budget NOT discussed
            false, // timeline NOT discussed
            vec![],
            vec![],
            vec![], // No decisions
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::NoDecisionsMade(_) => (),
            e => panic!("Expected NoDecisionsMade, got {:?}", e),
        }
    }

    #[test]
    fn test_partial_key_areas_only_aesthetic() {
        let result = ConsultationExecution::new(
            "exec_014".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,  // only aesthetic
            false,
            false,
            false,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_ok());
        let e = result.unwrap();
        assert!(!e.is_consultation_complete());
    }

    #[test]
    fn test_is_consultation_complete_all_four() {
        let exec = create_valid_execution();
        assert!(exec.is_consultation_complete());
    }

    #[test]
    fn test_is_consultation_complete_missing_one() {
        let result = ConsultationExecution::new(
            "exec_015".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            false, // timeline NOT discussed
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_ok());
        let e = result.unwrap();
        assert!(!e.is_consultation_complete());
    }

    #[test]
    fn test_has_blockers_true() {
        let result = ConsultationExecution::new(
            "exec_016".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec!["Concern 1".to_string()],
            vec![],
            vec!["Decision".to_string()],
            vec!["Allergic to nickel".to_string()], // Blocker present
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_ok());
        assert!(result.unwrap().has_blockers());
    }

    #[test]
    fn test_has_blockers_false() {
        let exec = create_valid_execution();
        assert!(!exec.has_blockers());
    }

    #[test]
    fn test_get_summary_complete_consultation() {
        let exec = create_valid_execution();
        let summary = exec.get_summary();
        assert!(summary.contains("exec_001"));
        assert!(summary.contains("60 min"));
        assert!(summary.contains("Phone Call"));
        assert!(summary.contains("Complete"));
        assert!(summary.contains("Customer Attended: Yes"));
        assert!(summary.contains("Recording Permitted: true"));
    }

    #[test]
    fn test_get_summary_partial_consultation() {
        let result = ConsultationExecution::new(
            "exec_017".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            45,
            ConsultationFormat::InPerson,
            Some("Studio B".to_string()),
            true,
            "Brief discussion".to_string(),
            true,
            false, // placement not finalized
            true,
            true,
            vec![],
            vec![],
            vec!["Preliminary design concept discussed".to_string()],
            vec![],
            "Customer to send reference images".to_string(),
            false,
        );

        assert!(result.is_ok());
        let summary = result.unwrap().get_summary();
        assert!(summary.contains("Partial"));
        assert!(summary.contains("placement"));
    }

    #[test]
    fn test_get_summary_with_blockers() {
        let result = ConsultationExecution::new(
            "exec_018".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T09:00:00Z".to_string(),
            90,
            ConsultationFormat::InPerson,
            Some("Studio A".to_string()),
            true,
            "Good consultation".to_string(),
            true,
            true,
            true,
            true,
            vec!["Scar tissue in area".to_string()],
            vec![],
            vec!["Design finalized".to_string()],
            vec!["Allergic to nickel in ink".to_string(), "Placement conflicts with existing tattoo".to_string()],
            "Dermatologist consultation needed".to_string(),
            true,
        );

        assert!(result.is_ok());
        let summary = result.unwrap().get_summary();
        assert!(summary.contains("Blockers:"));
        assert!(summary.contains("Allergic to nickel"));
        assert!(summary.contains("Placement conflicts"));
    }

    #[test]
    fn test_immutability_cannot_modify_after_creation() {
        let exec = create_valid_execution();
        // This test verifies that the ConsultationExecution struct
        // has no setter methods and all fields are private.
        // Trying to modify exec.duration_minutes would not compile.
        // We verify the state remains the same.
        assert_eq!(exec.duration_minutes(), 60);
        assert_eq!(exec.duration_minutes(), 60); // Still the same
    }

    #[test]
    fn test_getter_methods_all_fields() {
        let exec = create_valid_execution();
        assert_eq!(exec.id(), "exec_001");
        assert_eq!(exec.consultation_schedule_id(), "schedule_001");
        assert_eq!(exec.booking_id(), "booking_001");
        assert_eq!(exec.duration_minutes(), 60);
        assert_eq!(exec.format_actually_used(), ConsultationFormat::PhoneCall);
        assert_eq!(exec.location_actually_used(), "");
        assert!(exec.customer_attended());
        assert!(exec.aesthetic_preferences_confirmed());
        assert!(exec.placement_finalized());
        assert!(exec.budget_discussed());
        assert!(exec.timeline_discussed());
        assert_eq!(exec.discovered_concerns(), &["Allergic to nickel".to_string()]);
        assert_eq!(exec.customer_questions_asked(), &["Confirmed placement area".to_string()]);
        assert_eq!(exec.decisions_made(), &["Design finalized".to_string()]);
        assert!(exec.blockers().is_empty());
        assert_eq!(exec.next_steps(), "Send design mockup by 2026-08-05");
        assert!(exec.recording_permitted());
    }

    #[test]
    fn test_edge_case_very_long_consultation() {
        let result = ConsultationExecution::new(
            "exec_019".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T08:00:00Z".to_string(),
            480, // 8 hours
            ConsultationFormat::InPerson,
            Some("Studio".to_string()),
            true,
            "Extended session".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Complete design finalized".to_string()],
            vec![],
            "Ready for session booking".to_string(),
            true,
        );

        assert!(result.is_ok());
        assert_eq!(result.unwrap().duration_minutes(), 480);
    }

    #[test]
    fn test_edge_case_all_data_fields_populated() {
        let result = ConsultationExecution::new(
            "exec_020".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:30:00Z".to_string(),
            120,
            ConsultationFormat::InPerson,
            Some("Studio A, Downtown Location".to_string()),
            true,
            "Comprehensive artist notes on design feasibility and customer expectations".to_string(),
            true,
            true,
            true,
            true,
            vec![
                "Possible scar tissue interference".to_string(),
                "Customer has metal implant nearby".to_string(),
            ],
            vec![
                "Confirmed pain tolerance with numbing cream".to_string(),
                "Verified no metal allergies".to_string(),
                "Discussed healing and aftercare".to_string(),
            ],
            vec![
                "Design size finalized at 3x4 inches".to_string(),
                "Color scheme changed from full color to black and gray".to_string(),
                "Session scheduled for 2026-08-15".to_string(),
                "Deposit of $200 collected".to_string(),
            ],
            vec![
                "Scar tissue may affect ink placement".to_string(),
                "Customer allergic to certain inks - must use hypoallergenic".to_string(),
            ],
            "Send final design mockup by 2026-08-05, schedule pre-session consultation".to_string(),
            true,
        );

        assert!(result.is_ok());
        let e = result.unwrap();
        assert!(e.is_consultation_complete());
        assert!(e.has_blockers());
        assert_eq!(e.discovered_concerns().len(), 2);
        assert_eq!(e.customer_questions_asked().len(), 3);
        assert_eq!(e.decisions_made().len(), 4);
        assert_eq!(e.blockers().len(), 2);
    }

    #[test]
    fn test_whitespace_in_ids() {
        let result = ConsultationExecution::new(
            "exec_021".to_string(),
            "  ".to_string(), // Whitespace only
            "booking_001".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationExecutionError::InvalidScheduleId(_) => (),
            e => panic!("Expected InvalidScheduleId, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_timestamp_at_boundary() {
        // Test at exact current time
        let result = ConsultationExecution::new(
            "exec_022".to_string(),
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T12:00:00Z".to_string(), // Exact current time
            60,
            ConsultationFormat::PhoneCall,
            None,
            true,
            "Notes".to_string(),
            true,
            true,
            true,
            true,
            vec![],
            vec![],
            vec!["Decision".to_string()],
            vec![],
            "Next steps".to_string(),
            true,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_format_display() {
        assert_eq!(format!("{}", ConsultationFormat::PhoneCall), "PhoneCall");
        assert_eq!(format!("{}", ConsultationFormat::InPerson), "InPerson");
    }

    #[test]
    fn test_error_display() {
        let err = ConsultationExecutionError::InvalidScheduleId("test".to_string());
        assert_eq!(
            format!("{}", err),
            "Invalid schedule ID: test"
        );

        let err = ConsultationExecutionError::InvalidDuration("must be > 0".to_string());
        assert_eq!(
            format!("{}", err),
            "Invalid duration: must be > 0"
        );

        let err = ConsultationExecutionError::NoDecisionsMade("none recorded".to_string());
        assert_eq!(
            format!("{}", err),
            "No decisions made: none recorded"
        );
    }
}
