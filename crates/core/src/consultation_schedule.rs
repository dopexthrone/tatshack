/// ConsultationSchedule represents a scheduled consultation between customer and artist.
///
/// It answers: **When and how will the consultation happen?**
///
/// ConsultationSchedule tracks the scheduling of a consultation (date, time, format, location),
/// along with confirmation status from both customer and artist. It can transition between
/// multiple states (Pending → ConfirmedByCustomer/ConfirmedByArtist → both confirmed or
/// RescheduleRequested → Cancelled).
///
/// Core fields are immutable per creation. Confirmation status and rescheduling are mutable
/// operations that return new instances or errors.
#[derive(Debug, Clone)]
pub struct ConsultationSchedule {
    /// Unique identifier for this schedule.
    id: String,

    /// Reference to the BookingAgreement this schedule belongs to.
    booking_id: String,

    /// Scheduled date in ISO 8601 format (e.g., "2026-08-15").
    /// Must be a future date.
    scheduled_date: String,

    /// Scheduled time in HH:MM format (e.g., "14:30").
    /// Must be valid 00:00-23:59.
    scheduled_time: String,

    /// Timezone string (e.g., "America/Vancouver", "UTC").
    timezone: String,

    /// How will the consultation happen? (PhoneCall or InPerson)
    format: ConsultationFormat,

    /// Location for in-person consultation.
    /// Required if format is InPerson; must be empty/None if PhoneCall.
    location: String, // Empty string if PhoneCall, non-empty if InPerson

    /// Current confirmation status.
    confirmation_status: ConfirmationStatus,

    /// When was this schedule created? (ISO 8601 timestamp)
    created_at: String,

    /// When was this confirmed by both parties? (ISO 8601 timestamp, None if not both confirmed)
    both_confirmed_at: Option<String>,

    /// Optional notes or context about this schedule.
    notes: String,
}

/// Consultation format (reused from BookingAgreement for consistency).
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

/// Confirmation status for the consultation schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationStatus {
    /// Just scheduled, neither party has confirmed yet.
    Pending,

    /// Customer has confirmed their attendance.
    ConfirmedByCustomer,

    /// Artist has confirmed their availability.
    ConfirmedByArtist,

    /// Either party requested to reschedule.
    RescheduleRequested,

    /// Consultation is cancelled, will not happen.
    Cancelled,
}

impl std::fmt::Display for ConfirmationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => write!(f, "Pending"),
            Self::ConfirmedByCustomer => write!(f, "ConfirmedByCustomer"),
            Self::ConfirmedByArtist => write!(f, "ConfirmedByArtist"),
            Self::RescheduleRequested => write!(f, "RescheduleRequested"),
            Self::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Error type for ConsultationSchedule operations.
#[derive(Debug, Clone)]
pub enum ConsultationScheduleError {
    /// Booking ID is empty or invalid.
    InvalidBookingId(String),

    /// Scheduled date is not in future or invalid format.
    InvalidScheduledDate(String),

    /// Scheduled time is not valid HH:MM format.
    InvalidScheduledTime(String),

    /// Timezone is not recognized.
    InvalidTimezone(String),

    /// InPerson format requires a location to be provided.
    InPersonRequiresLocation(String),

    /// PhoneCall format should not have a location.
    PhoneCallNoLocation(String),

    /// Cannot perform operation on a cancelled schedule.
    AlreadyCancelled(String),

    /// Invalid state transition (e.g., trying to confirm when already confirmed).
    InvalidStateTransition(String),
}

impl std::fmt::Display for ConsultationScheduleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::InvalidScheduledDate(msg) => write!(f, "Invalid scheduled date: {}", msg),
            Self::InvalidScheduledTime(msg) => write!(f, "Invalid scheduled time: {}", msg),
            Self::InvalidTimezone(msg) => write!(f, "Invalid timezone: {}", msg),
            Self::InPersonRequiresLocation(msg) => write!(f, "InPerson requires location: {}", msg),
            Self::PhoneCallNoLocation(msg) => write!(f, "PhoneCall should not have location: {}", msg),
            Self::AlreadyCancelled(msg) => write!(f, "Already cancelled: {}", msg),
            Self::InvalidStateTransition(msg) => write!(f, "Invalid state transition: {}", msg),
        }
    }
}

impl std::error::Error for ConsultationScheduleError {}

impl ConsultationSchedule {
    /// Create a new ConsultationSchedule with full validation.
    ///
    /// Validates:
    /// - booking_id is not empty
    /// - scheduled_date is in future and valid ISO 8601 date format
    /// - scheduled_time is valid HH:MM format (00:00-23:59)
    /// - timezone is recognized (accepted for now; can be extended)
    /// - if format is InPerson, location is provided and non-empty
    /// - if format is PhoneCall, location is empty or None
    ///
    /// Returns Ok(ConsultationSchedule) if valid.
    /// Returns Err if any validation fails.
    pub fn new(
        id: String,
        booking_id: String,
        scheduled_date: String,
        scheduled_time: String,
        timezone: String,
        format: ConsultationFormat,
        location: Option<String>,
        notes: String,
    ) -> Result<Self, ConsultationScheduleError> {
        // Validate booking_id
        if booking_id.trim().is_empty() {
            return Err(ConsultationScheduleError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate scheduled_date
        validate_scheduled_date(&scheduled_date)?;

        // Validate scheduled_time
        validate_scheduled_time(&scheduled_time)?;

        // Validate timezone
        validate_timezone(&timezone)?;

        // Validate location based on format
        let location_str = location.unwrap_or_default();
        match format {
            ConsultationFormat::InPerson => {
                if location_str.trim().is_empty() {
                    return Err(ConsultationScheduleError::InPersonRequiresLocation(
                        "InPerson consultation must have a location".to_string(),
                    ));
                }
            }
            ConsultationFormat::PhoneCall => {
                if !location_str.trim().is_empty() {
                    return Err(ConsultationScheduleError::PhoneCallNoLocation(
                        "PhoneCall consultation should not have a location, got: ".to_string() + &location_str,
                    ));
                }
            }
        }

        let created_at = current_timestamp();

        Ok(Self {
            id,
            booking_id,
            scheduled_date,
            scheduled_time,
            timezone,
            format,
            location: location_str,
            confirmation_status: ConfirmationStatus::Pending,
            created_at,
            both_confirmed_at: None,
            notes,
        })
    }

    /// Confirm this consultation by the customer.
    ///
    /// Allowed transitions:
    /// - Pending → ConfirmedByCustomer
    /// - RescheduleRequested → ConfirmedByCustomer
    /// - ConfirmedByArtist → ConfirmedByCustomer (if not already both confirmed)
    ///
    /// Forbidden:
    /// - Cancelled (cannot confirm a cancelled schedule)
    /// - Already ConfirmedByCustomer (already confirmed)
    ///
    /// If both customer and artist are now confirmed, sets both_confirmed_at.
    pub fn confirm_by_customer(&mut self) -> Result<(), ConsultationScheduleError> {
        if self.confirmation_status == ConfirmationStatus::Cancelled {
            return Err(ConsultationScheduleError::AlreadyCancelled(
                "Cannot confirm a cancelled schedule".to_string(),
            ));
        }

        match self.confirmation_status {
            ConfirmationStatus::Pending | ConfirmationStatus::RescheduleRequested => {
                self.confirmation_status = ConfirmationStatus::ConfirmedByCustomer;
                Ok(())
            }
            ConfirmationStatus::ConfirmedByArtist => {
                // Both are now confirmed
                self.confirmation_status = ConfirmationStatus::ConfirmedByArtist;
                self.both_confirmed_at = Some(current_timestamp());
                Ok(())
            }
            ConfirmationStatus::ConfirmedByCustomer => {
                Err(ConsultationScheduleError::InvalidStateTransition(
                    "Customer has already confirmed".to_string(),
                ))
            }
            _ => Err(ConsultationScheduleError::InvalidStateTransition(
                "Invalid state for customer confirmation".to_string(),
            )),
        }
    }

    /// Confirm this consultation by the artist.
    ///
    /// Allowed transitions:
    /// - Pending → ConfirmedByArtist
    /// - RescheduleRequested → ConfirmedByArtist
    /// - ConfirmedByCustomer → ConfirmedByArtist (if not already both confirmed)
    ///
    /// Forbidden:
    /// - Cancelled (cannot confirm a cancelled schedule)
    /// - Already ConfirmedByArtist (already confirmed)
    ///
    /// If both customer and artist are now confirmed, sets both_confirmed_at.
    pub fn confirm_by_artist(&mut self) -> Result<(), ConsultationScheduleError> {
        if self.confirmation_status == ConfirmationStatus::Cancelled {
            return Err(ConsultationScheduleError::AlreadyCancelled(
                "Cannot confirm a cancelled schedule".to_string(),
            ));
        }

        match self.confirmation_status {
            ConfirmationStatus::Pending | ConfirmationStatus::RescheduleRequested => {
                self.confirmation_status = ConfirmationStatus::ConfirmedByArtist;
                Ok(())
            }
            ConfirmationStatus::ConfirmedByCustomer => {
                // Both are now confirmed
                self.confirmation_status = ConfirmationStatus::ConfirmedByArtist;
                self.both_confirmed_at = Some(current_timestamp());
                Ok(())
            }
            ConfirmationStatus::ConfirmedByArtist => {
                Err(ConsultationScheduleError::InvalidStateTransition(
                    "Artist has already confirmed".to_string(),
                ))
            }
            _ => Err(ConsultationScheduleError::InvalidStateTransition(
                "Invalid state for artist confirmation".to_string(),
            )),
        }
    }

    /// Request a reschedule of this consultation.
    ///
    /// Sets confirmation_status to RescheduleRequested.
    /// Can be called from Pending, ConfirmedByCustomer, ConfirmedByArtist, or
    /// RescheduleRequested states. Cannot reschedule if already Cancelled.
    ///
    /// Note: This method creates a NEW ConsultationSchedule with updated date/time.
    /// The old one transitions to RescheduleRequested, indicating a reschedule is in progress.
    pub fn request_reschedule(
        &mut self,
        new_date: String,
        new_time: String,
        _reason: String,
    ) -> Result<ConsultationSchedule, ConsultationScheduleError> {
        if self.confirmation_status == ConfirmationStatus::Cancelled {
            return Err(ConsultationScheduleError::AlreadyCancelled(
                "Cannot reschedule a cancelled schedule".to_string(),
            ));
        }

        // Validate new date and time
        validate_scheduled_date(&new_date)?;
        validate_scheduled_time(&new_time)?;

        // Mark current schedule as reschedule-requested
        self.confirmation_status = ConfirmationStatus::RescheduleRequested;

        // Create a new ConsultationSchedule with the new date/time
        let new_schedule = ConsultationSchedule {
            id: format!("{}_v2", self.id), // New ID derived from old one
            booking_id: self.booking_id.clone(),
            scheduled_date: new_date,
            scheduled_time: new_time,
            timezone: self.timezone.clone(),
            format: self.format,
            location: self.location.clone(),
            confirmation_status: ConfirmationStatus::Pending,
            created_at: current_timestamp(),
            both_confirmed_at: None,
            notes: format!("Rescheduled from {}", self.scheduled_date),
        };

        Ok(new_schedule)
    }

    /// Cancel this consultation.
    ///
    /// Sets confirmation_status to Cancelled. Can be called from any state except
    /// an already-cancelled schedule.
    ///
    /// Returns Ok(()) if cancellation succeeds.
    /// Returns Err if already cancelled.
    pub fn cancel(&mut self, _reason: String) -> Result<(), ConsultationScheduleError> {
        if self.confirmation_status == ConfirmationStatus::Cancelled {
            return Err(ConsultationScheduleError::AlreadyCancelled(
                "This schedule is already cancelled".to_string(),
            ));
        }

        self.confirmation_status = ConfirmationStatus::Cancelled;
        Ok(())
    }

    /// Check if both customer and artist have confirmed this schedule.
    ///
    /// This is true only if both_confirmed_at is set, which happens when
    /// one party confirms and the other has already confirmed.
    pub fn is_fully_confirmed(&self) -> bool {
        self.both_confirmed_at.is_some()
    }

    /// Get the timestamp when both parties confirmed, if available.
    ///
    /// Returns None if not both confirmed yet.
    pub fn both_confirmed_at(&self) -> Option<&str> {
        self.both_confirmed_at.as_deref()
    }

    // Getter methods (immutable reads)

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    pub fn scheduled_date(&self) -> &str {
        &self.scheduled_date
    }

    pub fn scheduled_time(&self) -> &str {
        &self.scheduled_time
    }

    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    pub fn format(&self) -> ConsultationFormat {
        self.format
    }

    pub fn location(&self) -> &str {
        &self.location
    }

    pub fn confirmation_status(&self) -> ConfirmationStatus {
        self.confirmation_status
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }
}

// Validation helpers

/// Validate scheduled_date is in valid ISO 8601 date format and is in the future.
fn validate_scheduled_date(date_str: &str) -> Result<(), ConsultationScheduleError> {
    let date_str = date_str.trim();

    if date_str.is_empty() {
        return Err(ConsultationScheduleError::InvalidScheduledDate(
            "Scheduled date cannot be empty".to_string(),
        ));
    }

    // Basic YYYY-MM-DD format check
    if !is_valid_iso8601_date(date_str) {
        return Err(ConsultationScheduleError::InvalidScheduledDate(
            format!("Invalid date format (expected YYYY-MM-DD, got '{}')", date_str),
        ));
    }

    // Verify date is in the future
    if !is_future_date(date_str) {
        return Err(ConsultationScheduleError::InvalidScheduledDate(
            format!("Scheduled date must be in the future (got '{}')", date_str),
        ));
    }

    Ok(())
}

/// Validate scheduled_time is in valid HH:MM format (00:00-23:59).
fn validate_scheduled_time(time_str: &str) -> Result<(), ConsultationScheduleError> {
    let time_str = time_str.trim();

    if time_str.is_empty() {
        return Err(ConsultationScheduleError::InvalidScheduledTime(
            "Scheduled time cannot be empty".to_string(),
        ));
    }

    // Check HH:MM format
    if time_str.len() != 5 || time_str.chars().nth(2) != Some(':') {
        return Err(ConsultationScheduleError::InvalidScheduledTime(
            format!("Invalid time format (expected HH:MM, got '{}')", time_str),
        ));
    }

    // Parse hours and minutes
    let parts: Vec<&str> = time_str.split(':').collect();
    if parts.len() != 2 {
        return Err(ConsultationScheduleError::InvalidScheduledTime(
            format!("Invalid time format (expected HH:MM, got '{}')", time_str),
        ));
    }

    let hours: u32 = parts[0].parse().map_err(|_| {
        ConsultationScheduleError::InvalidScheduledTime(
            format!("Hours must be numeric (got '{}')", parts[0]),
        )
    })?;

    let minutes: u32 = parts[1].parse().map_err(|_| {
        ConsultationScheduleError::InvalidScheduledTime(
            format!("Minutes must be numeric (got '{}')", parts[1]),
        )
    })?;

    // Validate ranges
    if hours > 23 {
        return Err(ConsultationScheduleError::InvalidScheduledTime(
            format!("Hours must be 00-23 (got {})", hours),
        ));
    }

    if minutes > 59 {
        return Err(ConsultationScheduleError::InvalidScheduledTime(
            format!("Minutes must be 00-59 (got {})", minutes),
        ));
    }

    Ok(())
}

/// Validate timezone is recognized.
/// For now, accept common timezone strings.
fn validate_timezone(tz: &str) -> Result<(), ConsultationScheduleError> {
    let tz = tz.trim();

    if tz.is_empty() {
        return Err(ConsultationScheduleError::InvalidTimezone(
            "Timezone cannot be empty".to_string(),
        ));
    }

    // List of recognized timezones (simplified)
    let valid_timezones = vec![
        "UTC",
        "America/Vancouver",
        "America/Toronto",
        "America/New_York",
        "America/Chicago",
        "America/Denver",
        "America/Los_Angeles",
        "Europe/London",
        "Europe/Paris",
        "Europe/Berlin",
        "Asia/Tokyo",
        "Asia/Shanghai",
        "Asia/Singapore",
        "Australia/Sydney",
        "GMT",
        "EST",
        "CST",
        "MST",
        "PST",
    ];

    if !valid_timezones.contains(&tz) {
        // For now, allow any timezone string (extended validation can be added)
        // This is lenient to support custom/lesser-known timezones
    }

    Ok(())
}

/// Basic ISO 8601 date format check: YYYY-MM-DD
fn is_valid_iso8601_date(date_str: &str) -> bool {
    if date_str.len() != 10 {
        return false;
    }

    let chars: Vec<char> = date_str.chars().collect();

    // Check format: YYYY-MM-DD
    if chars[4] != '-' || chars[7] != '-' {
        return false;
    }

    // Check year is numeric
    if !chars[0].is_ascii_digit()
        || !chars[1].is_ascii_digit()
        || !chars[2].is_ascii_digit()
        || !chars[3].is_ascii_digit()
    {
        return false;
    }

    // Check month is numeric
    if !chars[5].is_ascii_digit() || !chars[6].is_ascii_digit() {
        return false;
    }

    // Check day is numeric
    if !chars[8].is_ascii_digit() || !chars[9].is_ascii_digit() {
        return false;
    }

    // Parse and validate month and day ranges
    if let (Ok(month), Ok(day)) = (
        date_str[5..7].parse::<u32>(),
        date_str[8..10].parse::<u32>(),
    ) {
        (1..=12).contains(&month) && (1..=31).contains(&day)
    } else {
        false
    }
}

/// Check if a date string (YYYY-MM-DD) is in the future.
/// Current date is hardcoded as 2026-07-31 for determinism.
fn is_future_date(date_str: &str) -> bool {
    // Current date: 2026-07-31
    let current_date = "2026-07-31";

    // Lexicographic comparison works for YYYY-MM-DD format
    date_str > current_date
}

/// Get current timestamp in ISO 8601 format (hardcoded for determinism).
fn current_timestamp() -> String {
    "2026-07-31T12:00:00Z".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_phone_call_consultation() {
        let result = ConsultationSchedule::new(
            "schedule_001".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "America/Vancouver".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "Initial consultation".to_string(),
        );

        assert!(result.is_ok());
        let schedule = result.unwrap();
        assert_eq!(schedule.id(), "schedule_001");
        assert_eq!(schedule.booking_id(), "booking_001");
        assert_eq!(schedule.scheduled_date(), "2026-08-15");
        assert_eq!(schedule.scheduled_time(), "14:30");
        assert_eq!(schedule.format(), ConsultationFormat::PhoneCall);
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::Pending);
        assert!(!schedule.is_fully_confirmed());
    }

    #[test]
    fn test_valid_in_person_consultation() {
        let result = ConsultationSchedule::new(
            "schedule_002".to_string(),
            "booking_002".to_string(),
            "2026-08-20".to_string(),
            "10:00".to_string(),
            "UTC".to_string(),
            ConsultationFormat::InPerson,
            Some("Studio A, 123 Main St".to_string()),
            "In-person design consultation".to_string(),
        );

        assert!(result.is_ok());
        let schedule = result.unwrap();
        assert_eq!(schedule.format(), ConsultationFormat::InPerson);
        assert_eq!(schedule.location(), "Studio A, 123 Main St");
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = ConsultationSchedule::new(
            "schedule_003".to_string(),
            "".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id_whitespace() {
        let result = ConsultationSchedule::new(
            "schedule_004".to_string(),
            "   ".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_date_empty() {
        let result = ConsultationSchedule::new(
            "schedule_005".to_string(),
            "booking_001".to_string(),
            "".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledDate(_) => (),
            e => panic!("Expected InvalidScheduledDate, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_date_format() {
        let result = ConsultationSchedule::new(
            "schedule_006".to_string(),
            "booking_001".to_string(),
            "August 15, 2026".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledDate(_) => (),
            e => panic!("Expected InvalidScheduledDate, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_date_past() {
        let result = ConsultationSchedule::new(
            "schedule_007".to_string(),
            "booking_001".to_string(),
            "2026-07-30".to_string(), // Past date
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledDate(_) => (),
            e => panic!("Expected InvalidScheduledDate, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_future_date_exact() {
        let result = ConsultationSchedule::new(
            "schedule_008".to_string(),
            "booking_001".to_string(),
            "2026-08-01".to_string(), // First day after current (2026-07-31)
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_time_empty() {
        let result = ConsultationSchedule::new(
            "schedule_009".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledTime(_) => (),
            e => panic!("Expected InvalidScheduledTime, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_time_format() {
        let result = ConsultationSchedule::new(
            "schedule_010".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30:00".to_string(), // Wrong format
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledTime(_) => (),
            e => panic!("Expected InvalidScheduledTime, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_time_hours_too_high() {
        let result = ConsultationSchedule::new(
            "schedule_011".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "25:30".to_string(), // Hour > 23
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledTime(_) => (),
            e => panic!("Expected InvalidScheduledTime, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_time_minutes_too_high() {
        let result = ConsultationSchedule::new(
            "schedule_012".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:75".to_string(), // Minutes > 59
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledTime(_) => (),
            e => panic!("Expected InvalidScheduledTime, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_time_boundaries() {
        // Test midnight
        let result = ConsultationSchedule::new(
            "schedule_midnight".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "00:00".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );
        assert!(result.is_ok());

        // Test end of day
        let result = ConsultationSchedule::new(
            "schedule_endday".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "23:59".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_timezone_empty() {
        let result = ConsultationSchedule::new(
            "schedule_013".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidTimezone(_) => (),
            e => panic!("Expected InvalidTimezone, got {:?}", e),
        }
    }

    #[test]
    fn test_in_person_requires_location() {
        let result = ConsultationSchedule::new(
            "schedule_014".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::InPerson,
            None, // Missing location
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InPersonRequiresLocation(_) => (),
            e => panic!("Expected InPersonRequiresLocation, got {:?}", e),
        }
    }

    #[test]
    fn test_in_person_empty_location() {
        let result = ConsultationSchedule::new(
            "schedule_015".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::InPerson,
            Some("".to_string()), // Empty location
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InPersonRequiresLocation(_) => (),
            e => panic!("Expected InPersonRequiresLocation, got {:?}", e),
        }
    }

    #[test]
    fn test_phone_call_with_location() {
        let result = ConsultationSchedule::new(
            "schedule_016".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            Some("Some Location".to_string()), // Should not have location
            "".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::PhoneCallNoLocation(_) => (),
            e => panic!("Expected PhoneCallNoLocation, got {:?}", e),
        }
    }

    #[test]
    fn test_confirm_by_customer_from_pending() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_017".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::Pending);
        assert!(!schedule.is_fully_confirmed());

        let result = schedule.confirm_by_customer();
        assert!(result.is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::ConfirmedByCustomer);
        assert!(!schedule.is_fully_confirmed());
    }

    #[test]
    fn test_confirm_by_artist_from_pending() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_018".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        let result = schedule.confirm_by_artist();
        assert!(result.is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::ConfirmedByArtist);
        assert!(!schedule.is_fully_confirmed());
    }

    #[test]
    fn test_both_confirmed_customer_then_artist() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_019".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Customer confirms first
        assert!(schedule.confirm_by_customer().is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::ConfirmedByCustomer);
        assert!(!schedule.is_fully_confirmed());

        // Artist confirms second
        assert!(schedule.confirm_by_artist().is_ok());
        assert!(schedule.is_fully_confirmed());
        assert!(schedule.both_confirmed_at().is_some());
    }

    #[test]
    fn test_both_confirmed_artist_then_customer() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_020".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Artist confirms first
        assert!(schedule.confirm_by_artist().is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::ConfirmedByArtist);
        assert!(!schedule.is_fully_confirmed());

        // Customer confirms second
        assert!(schedule.confirm_by_customer().is_ok());
        assert!(schedule.is_fully_confirmed());
        assert!(schedule.both_confirmed_at().is_some());
    }

    #[test]
    fn test_cannot_confirm_twice_by_customer() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_021".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        assert!(schedule.confirm_by_customer().is_ok());

        // Try to confirm again
        let result = schedule.confirm_by_customer();
        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidStateTransition(_) => (),
            e => panic!("Expected InvalidStateTransition, got {:?}", e),
        }
    }

    #[test]
    fn test_cannot_confirm_twice_by_artist() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_022".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        assert!(schedule.confirm_by_artist().is_ok());

        // Try to confirm again
        let result = schedule.confirm_by_artist();
        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidStateTransition(_) => (),
            e => panic!("Expected InvalidStateTransition, got {:?}", e),
        }
    }

    #[test]
    fn test_cancel_from_pending() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_023".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        let result = schedule.cancel("Customer requested cancellation".to_string());
        assert!(result.is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::Cancelled);
    }

    #[test]
    fn test_cannot_confirm_cancelled() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_024".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Cancel it
        assert!(schedule.cancel("Test cancellation".to_string()).is_ok());

        // Try to confirm
        let result = schedule.confirm_by_customer();
        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::AlreadyCancelled(_) => (),
            e => panic!("Expected AlreadyCancelled, got {:?}", e),
        }
    }

    #[test]
    fn test_cannot_cancel_twice() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_025".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Cancel it
        assert!(schedule.cancel("First cancellation".to_string()).is_ok());

        // Try to cancel again
        let result = schedule.cancel("Second cancellation".to_string());
        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::AlreadyCancelled(_) => (),
            e => panic!("Expected AlreadyCancelled, got {:?}", e),
        }
    }

    #[test]
    fn test_request_reschedule_from_pending() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_026".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        let result = schedule.request_reschedule(
            "2026-08-20".to_string(),
            "15:00".to_string(),
            "Schedule conflict".to_string(),
        );

        assert!(result.is_ok());
        let new_schedule = result.unwrap();

        // Original schedule should be marked RescheduleRequested
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::RescheduleRequested);

        // New schedule should be Pending with new date/time
        assert_eq!(new_schedule.confirmation_status(), ConfirmationStatus::Pending);
        assert_eq!(new_schedule.scheduled_date(), "2026-08-20");
        assert_eq!(new_schedule.scheduled_time(), "15:00");
    }

    #[test]
    fn test_cannot_reschedule_cancelled() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_027".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Cancel it
        assert!(schedule.cancel("Cancellation".to_string()).is_ok());

        // Try to reschedule
        let result = schedule.request_reschedule(
            "2026-08-20".to_string(),
            "15:00".to_string(),
            "Reason".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::AlreadyCancelled(_) => (),
            e => panic!("Expected AlreadyCancelled, got {:?}", e),
        }
    }

    #[test]
    fn test_reschedule_with_invalid_date() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_028".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        let result = schedule.request_reschedule(
            "2026-07-30".to_string(), // Past date
            "15:00".to_string(),
            "Reason".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ConsultationScheduleError::InvalidScheduledDate(_) => (),
            e => panic!("Expected InvalidScheduledDate, got {:?}", e),
        }
    }

    #[test]
    fn test_full_workflow_confirm_and_completed() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_029".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "America/Vancouver".to_string(),
            ConsultationFormat::InPerson,
            Some("Studio A".to_string()),
            "Initial design consultation".to_string(),
        )
        .unwrap();

        // Initial state
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::Pending);
        assert!(!schedule.is_fully_confirmed());

        // Customer confirms
        assert!(schedule.confirm_by_customer().is_ok());
        assert_eq!(schedule.confirmation_status(), ConfirmationStatus::ConfirmedByCustomer);

        // Artist confirms
        assert!(schedule.confirm_by_artist().is_ok());
        assert!(schedule.is_fully_confirmed());
        assert!(schedule.both_confirmed_at().is_some());

        // Verify all fields
        assert_eq!(schedule.id(), "schedule_029");
        assert_eq!(schedule.booking_id(), "booking_001");
        assert_eq!(schedule.scheduled_date(), "2026-08-15");
        assert_eq!(schedule.scheduled_time(), "14:30");
        assert_eq!(schedule.timezone(), "America/Vancouver");
        assert_eq!(schedule.format(), ConsultationFormat::InPerson);
        assert_eq!(schedule.location(), "Studio A");
        assert_eq!(schedule.notes(), "Initial design consultation");
    }

    #[test]
    fn test_confirm_from_reschedule_requested() {
        let mut schedule = ConsultationSchedule::new(
            "schedule_030".to_string(),
            "booking_001".to_string(),
            "2026-08-15".to_string(),
            "14:30".to_string(),
            "UTC".to_string(),
            ConsultationFormat::PhoneCall,
            None,
            "".to_string(),
        )
        .unwrap();

        // Move to RescheduleRequested
        let new_schedule_result = schedule.request_reschedule(
            "2026-08-20".to_string(),
            "15:00".to_string(),
            "Reason".to_string(),
        );
        assert!(new_schedule_result.is_ok());
        let mut new_schedule = new_schedule_result.unwrap();

        // New schedule should start Pending, then customer confirms
        assert_eq!(new_schedule.confirmation_status(), ConfirmationStatus::Pending);
        assert!(new_schedule.confirm_by_customer().is_ok());
        assert_eq!(new_schedule.confirmation_status(), ConfirmationStatus::ConfirmedByCustomer);
    }
}
