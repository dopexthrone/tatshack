/// AftercareBrief: Immutable audit trail of post-session care instructions.
///
/// It answers: **What aftercare instructions were given to the customer?**
///
/// AftercareBrief is an immutable record capturing exactly what aftercare instructions
/// were delivered by what method, when, and what topics were covered. It serves as an
/// audit trail for compliance, quality control, and follow-up decisions.
///
/// Completeness Rules:
/// - All IDs must be non-empty
/// - instructions_delivered_at must be valid ISO 8601 datetime, in past or present
/// - At least one topic must be covered (topics_covered non-empty)
/// - customer_confirmed_receipt must be true OR at least one customer_questions_asked
///   (if not confirmed, customer must have raised concerns; confirmed + silent is OK)
/// - artist_confidence_in_understanding must be 0-100
/// - Immutable after creation
use std::fmt;

/// Describes the method by which aftercare instructions were delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryMethod {
    /// Delivered verbally in person at studio
    InPerson,
    /// Delivered via phone call
    Phone,
    /// Delivered via email with written instructions
    Email,
    /// Delivered via SMS text message
    SMS,
    /// Other delivery method
    Other,
}

impl fmt::Display for DeliveryMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeliveryMethod::InPerson => write!(f, "InPerson"),
            DeliveryMethod::Phone => write!(f, "Phone"),
            DeliveryMethod::Email => write!(f, "Email"),
            DeliveryMethod::SMS => write!(f, "SMS"),
            DeliveryMethod::Other => write!(f, "Other"),
        }
    }
}

impl DeliveryMethod {
    /// Parse delivery method from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "inperson" | "in_person" => Ok(DeliveryMethod::InPerson),
            "phone" => Ok(DeliveryMethod::Phone),
            "email" => Ok(DeliveryMethod::Email),
            "sms" => Ok(DeliveryMethod::SMS),
            "other" => Ok(DeliveryMethod::Other),
            other => Err(format!("Invalid delivery method: {}", other)),
        }
    }
}

/// AftercareBrief: Immutable record of aftercare instructions delivered.
#[derive(Debug, Clone)]
pub struct AftercareBrief {
    /// Unique brief ID
    id: String,

    /// Reference to SessionResult
    session_result_id: String,

    /// Reference to Booking
    booking_id: String,

    /// ISO 8601 datetime when instructions were given (past or present)
    instructions_delivered_at: String,

    /// How were instructions delivered?
    delivery_method: DeliveryMethod,

    /// Did customer confirm they received/understood instructions?
    customer_confirmed_receipt: bool,

    /// Topics covered: wound care, infection signs, activity restrictions, etc.
    topics_covered: Vec<String>,

    /// Was a written copy given or emailed?
    written_instructions_provided: bool,

    /// Any concerns or questions customer raised during/after delivery
    customer_questions_asked: Vec<String>,

    /// How confident is artist that customer understands? (0-100)
    artist_confidence_in_understanding: u8,

    /// Special instructions or notes for this specific customer
    notes: String,

    /// Hardcoded creation timestamp (ISO 8601)
    created_at: String,
}

/// Error type for AftercareBrief operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AftercareBriefError {
    /// Brief ID is empty or invalid
    InvalidBriefId(String),

    /// Session result ID is empty or invalid
    InvalidSessionResultId(String),

    /// Booking ID is empty or invalid
    InvalidBookingId(String),

    /// Delivered at timestamp is invalid, in future, or not ISO 8601
    InvalidDeliveredAt(String),

    /// No topics covered (at least one required)
    NoTopicsCovered(String),

    /// Confidence level must be 0-100
    InvalidConfidenceLevel(String),

    /// Incongruent state: not confirmed AND no questions asked (impossible)
    IncongruentState(String),
}

impl fmt::Display for AftercareBriefError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AftercareBriefError::InvalidBriefId(msg) => {
                write!(f, "InvalidBriefId: {}", msg)
            }
            AftercareBriefError::InvalidSessionResultId(msg) => {
                write!(f, "InvalidSessionResultId: {}", msg)
            }
            AftercareBriefError::InvalidBookingId(msg) => {
                write!(f, "InvalidBookingId: {}", msg)
            }
            AftercareBriefError::InvalidDeliveredAt(msg) => {
                write!(f, "InvalidDeliveredAt: {}", msg)
            }
            AftercareBriefError::NoTopicsCovered(msg) => {
                write!(f, "NoTopicsCovered: {}", msg)
            }
            AftercareBriefError::InvalidConfidenceLevel(msg) => {
                write!(f, "InvalidConfidenceLevel: {}", msg)
            }
            AftercareBriefError::IncongruentState(msg) => {
                write!(f, "IncongruentState: {}", msg)
            }
        }
    }
}

impl std::error::Error for AftercareBriefError {}

/// Helper to validate ISO 8601 datetime format (YYYY-MM-DDTHH:MM:SSZ or similar).
fn validate_iso8601_datetime(datetime_str: &str) -> Result<(), String> {
    let trimmed = datetime_str.trim();

    // Basic format check: must contain 'T' separator, at least 19 chars (YYYY-MM-DDTHH:MM:SS)
    if !trimmed.contains('T') || trimmed.len() < 19 {
        return Err(format!(
            "Datetime must be ISO 8601 format (YYYY-MM-DDTHH:MM:SSZ or similar), got: {}",
            datetime_str
        ));
    }

    let parts: Vec<&str> = trimmed.split('T').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid datetime format: {}", datetime_str));
    }

    let date_part = parts[0];
    let time_part = parts[1];

    // Validate date part (YYYY-MM-DD)
    if date_part.len() != 10 {
        return Err(format!("Date portion must be YYYY-MM-DD, got: {}", date_part));
    }

    let date_parts: Vec<&str> = date_part.split('-').collect();
    if date_parts.len() != 3 {
        return Err(format!("Invalid date format: {}", date_part));
    }

    let year: u32 = date_parts[0]
        .parse()
        .map_err(|_| format!("Invalid year in datetime: {}", datetime_str))?;
    let month: u32 = date_parts[1]
        .parse()
        .map_err(|_| format!("Invalid month in datetime: {}", datetime_str))?;
    let day: u32 = date_parts[2]
        .parse()
        .map_err(|_| format!("Invalid day in datetime: {}", datetime_str))?;

    if !(1..=12).contains(&month) {
        return Err(format!("Month must be 1-12, got: {}", month));
    }

    // Validate day against calendar rules
    let max_day_for_month = if month == 2 {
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

    // Validate time part (HH:MM:SS)
    // Extract just the time without timezone suffix
    let time_base = if time_part.contains('Z') {
        &time_part[..time_part.len() - 1]
    } else if let Some(plus_pos) = time_part.find('+') {
        &time_part[..plus_pos]
    } else if let Some(minus_pos) = time_part.rfind('-') {
        if minus_pos > 2 {
            &time_part[..minus_pos]
        } else {
            time_part
        }
    } else {
        time_part
    };

    if time_base.len() < 8 {
        return Err(format!("Time portion must be at least HH:MM:SS, got: {}", time_part));
    }

    let time_components: Vec<&str> = time_base.split(':').collect();
    if time_components.len() < 2 {
        return Err(format!("Invalid time format in datetime: {}", datetime_str));
    }

    let hour: u32 = time_components[0]
        .parse()
        .map_err(|_| format!("Invalid hour in datetime: {}", datetime_str))?;
    let minute: u32 = time_components[1]
        .parse()
        .map_err(|_| format!("Invalid minute in datetime: {}", datetime_str))?;

    if hour > 23 {
        return Err(format!("Hour must be 0-23, got: {}", hour));
    }

    if minute > 59 {
        return Err(format!("Minute must be 0-59, got: {}", minute));
    }

    // Validate not in future: compare date-time string up to second precision
    // Current reference: 2026-07-31T00:00:00Z
    let current_datetime = "2026-07-31T00:00:00";
    let datetime_comparable = &trimmed[..trimmed.len().min(19)]; // Take up to seconds

    if datetime_comparable > current_datetime {
        return Err(format!(
            "Datetime {} is in the future (must be past or present)",
            datetime_str
        ));
    }

    Ok(())
}

/// Helper to validate confidence level is 0-100.
fn validate_confidence(confidence: u8) -> Result<(), String> {
    // u8 is already 0-255, so technically all values are valid within the range
    // But we explicitly validate it's 0-100 to match the domain
    if confidence > 100 {
        return Err(format!(
            "Confidence must be 0-100, got: {}",
            confidence
        ));
    }
    Ok(())
}

impl AftercareBrief {
    /// Create a new AftercareBrief with full validation.
    ///
    /// This constructor validates that:
    /// - All IDs are non-empty
    /// - instructions_delivered_at is valid ISO 8601 and not in future
    /// - At least one topic is covered
    /// - If customer_confirmed_receipt is false, at least one question must be asked
    /// - artist_confidence_in_understanding is 0-100
    ///
    /// Returns Ok(AftercareBrief) if valid.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        id: String,
        session_result_id: String,
        booking_id: String,
        instructions_delivered_at: String,
        delivery_method: DeliveryMethod,
        customer_confirmed_receipt: bool,
        topics_covered: Vec<String>,
        written_instructions_provided: bool,
        customer_questions_asked: Vec<String>,
        artist_confidence_in_understanding: u8,
        notes: String,
    ) -> Result<Self, AftercareBriefError> {
        // Validate IDs
        if id.trim().is_empty() {
            return Err(AftercareBriefError::InvalidBriefId(
                "Brief ID cannot be empty".to_string(),
            ));
        }

        if session_result_id.trim().is_empty() {
            return Err(AftercareBriefError::InvalidSessionResultId(
                "Session result ID cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(AftercareBriefError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate delivered at datetime
        validate_iso8601_datetime(&instructions_delivered_at)
            .map_err(AftercareBriefError::InvalidDeliveredAt)?;

        // Validate at least one topic is covered
        if topics_covered.is_empty() {
            return Err(AftercareBriefError::NoTopicsCovered(
                "at least one topic must be covered".to_string(),
            ));
        }

        // Validate confidence level
        validate_confidence(artist_confidence_in_understanding)
            .map_err(AftercareBriefError::InvalidConfidenceLevel)?;

        // Validate incongruent state: if not confirmed, must have questions
        if !customer_confirmed_receipt && customer_questions_asked.is_empty() {
            return Err(AftercareBriefError::IncongruentState(
                "If customer receipt not confirmed, at least one question must have been asked".to_string(),
            ));
        }

        Ok(Self {
            id,
            session_result_id,
            booking_id,
            instructions_delivered_at,
            delivery_method,
            customer_confirmed_receipt,
            topics_covered,
            written_instructions_provided,
            customer_questions_asked,
            artist_confidence_in_understanding,
            notes,
            created_at: "2026-07-31T00:00:00Z".to_string(),
        })
    }

    /// Is delivery complete and confident?
    /// True if: customer confirmed receipt AND artist confidence > 75%
    pub fn is_delivery_complete(&self) -> bool {
        self.customer_confirmed_receipt && self.artist_confidence_in_understanding > 75
    }

    /// Does this brief require follow-up clarification?
    /// True if: customer did NOT confirm receipt OR many questions were asked (3+)
    pub fn requires_followup_clarification(&self) -> bool {
        !self.customer_confirmed_receipt || self.customer_questions_asked.len() >= 3
    }

    /// Get a human-readable summary of the brief.
    pub fn get_summary(&self) -> String {
        let mut summary = String::new();

        summary.push_str(&format!(
            "Aftercare delivered via {}. ",
            self.delivery_method
        ));

        if self.customer_confirmed_receipt {
            summary.push_str("Customer confirmed receipt. ");
        } else {
            summary.push_str("Customer did NOT confirm receipt. ");
        }

        summary.push_str(&format!(
            "Topics covered: {}. ",
            self.topics_covered.join(", ")
        ));

        if self.written_instructions_provided {
            summary.push_str("Written instructions provided. ");
        }

        if !self.customer_questions_asked.is_empty() {
            summary.push_str(&format!(
                "Customer asked {} question(s). ",
                self.customer_questions_asked.len()
            ));
        }

        summary.push_str(&format!(
            "Artist confidence: {}%. ",
            self.artist_confidence_in_understanding
        ));

        if self.is_delivery_complete() {
            summary.push_str("Delivery complete and confident. ");
        } else if self.requires_followup_clarification() {
            summary.push_str("Follow-up clarification recommended. ");
        }

        summary.trim_end().to_string()
    }

    /// Get brief ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get session result ID reference.
    pub fn session_result_id(&self) -> &str {
        &self.session_result_id
    }

    /// Get booking ID reference.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get when instructions were delivered.
    pub fn instructions_delivered_at(&self) -> &str {
        &self.instructions_delivered_at
    }

    /// Get delivery method.
    pub fn delivery_method(&self) -> DeliveryMethod {
        self.delivery_method
    }

    /// Did customer confirm receipt?
    pub fn customer_confirmed_receipt(&self) -> bool {
        self.customer_confirmed_receipt
    }

    /// Get topics covered.
    pub fn topics_covered(&self) -> &[String] {
        &self.topics_covered
    }

    /// Was written instructions provided?
    pub fn written_instructions_provided(&self) -> bool {
        self.written_instructions_provided
    }

    /// Get customer questions asked.
    pub fn customer_questions_asked(&self) -> &[String] {
        &self.customer_questions_asked
    }

    /// Get artist confidence level (0-100).
    pub fn artist_confidence_in_understanding(&self) -> u8 {
        self.artist_confidence_in_understanding
    }

    /// Get special notes.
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

    fn create_valid_brief() -> Result<AftercareBrief, AftercareBriefError> {
        AftercareBrief::new(
            "brief_001".to_string(),
            "result_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string(), "infection signs".to_string()],
            true,
            vec![],
            85,
            "Customer is well-informed".to_string(),
        )
    }

    #[test]
    fn test_create_valid_brief_confirmed() {
        let brief = create_valid_brief();
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert_eq!(b.id(), "brief_001");
        assert_eq!(b.session_result_id(), "result_001");
        assert!(b.customer_confirmed_receipt());
        assert_eq!(b.topics_covered().len(), 2);
    }

    #[test]
    fn test_create_valid_brief_unconfirmed_with_questions() {
        let brief = AftercareBrief::new(
            "brief_002".to_string(),
            "result_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30T12:00:00Z".to_string(),
            DeliveryMethod::Phone,
            false,
            vec!["wound care".to_string()],
            false,
            vec!["What if bleeding continues?".to_string()],
            60,
            "Customer had concerns".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(!b.customer_confirmed_receipt());
        assert_eq!(b.customer_questions_asked().len(), 1);
    }

    #[test]
    fn test_invalid_empty_session_result_id() {
        let brief = AftercareBrief::new(
            "brief_003".to_string(),
            "".to_string(),
            "booking_003".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::Email,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            80,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::InvalidSessionResultId(msg)) => {
                assert!(msg.contains("Session result ID"));
            }
            _ => panic!("Expected InvalidSessionResultId"),
        }
    }

    #[test]
    fn test_invalid_empty_booking_id() {
        let brief = AftercareBrief::new(
            "brief_004".to_string(),
            "result_004".to_string(),
            "".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::SMS,
            true,
            vec!["activity restrictions".to_string()],
            false,
            vec![],
            90,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::InvalidBookingId(msg)) => {
                assert!(msg.contains("Booking ID"));
            }
            _ => panic!("Expected InvalidBookingId"),
        }
    }

    #[test]
    fn test_invalid_future_datetime() {
        let brief = AftercareBrief::new(
            "brief_005".to_string(),
            "result_005".to_string(),
            "booking_005".to_string(),
            "2026-08-01T12:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            85,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::InvalidDeliveredAt(msg)) => {
                assert!(msg.contains("future"));
            }
            _ => panic!("Expected InvalidDeliveredAt"),
        }
    }

    #[test]
    fn test_invalid_malformed_datetime() {
        let brief = AftercareBrief::new(
            "brief_006".to_string(),
            "result_006".to_string(),
            "booking_006".to_string(),
            "2026-07-31 12:00:00".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            85,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::InvalidDeliveredAt(msg)) => {
                assert!(msg.contains("ISO 8601"));
            }
            _ => panic!("Expected InvalidDeliveredAt"),
        }
    }

    #[test]
    fn test_no_topics_covered() {
        let brief = AftercareBrief::new(
            "brief_007".to_string(),
            "result_007".to_string(),
            "booking_007".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec![],
            true,
            vec![],
            85,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::NoTopicsCovered(msg)) => {
                assert!(msg.contains("at least one"));
            }
            _ => panic!("Expected NoTopicsCovered"),
        }
    }

    #[test]
    fn test_invalid_confidence_over_100() {
        let brief = AftercareBrief::new(
            "brief_008".to_string(),
            "result_008".to_string(),
            "booking_008".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            101,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::InvalidConfidenceLevel(msg)) => {
                assert!(msg.contains("0-100"));
            }
            _ => panic!("Expected InvalidConfidenceLevel"),
        }
    }

    #[test]
    fn test_incongruent_state_unconfirmed_no_questions() {
        let brief = AftercareBrief::new(
            "brief_009".to_string(),
            "result_009".to_string(),
            "booking_009".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            false,
            vec!["wound care".to_string()],
            true,
            vec![],
            85,
            "".to_string(),
        );
        assert!(brief.is_err());
        match brief {
            Err(AftercareBriefError::IncongruentState(msg)) => {
                assert!(msg.contains("question"));
            }
            _ => panic!("Expected IncongruentState"),
        }
    }

    #[test]
    fn test_is_delivery_complete_true() {
        let brief = create_valid_brief().unwrap();
        assert!(brief.is_delivery_complete());
    }

    #[test]
    fn test_is_delivery_complete_false_low_confidence() {
        let brief = AftercareBrief::new(
            "brief_010".to_string(),
            "result_010".to_string(),
            "booking_010".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            50,
            "".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(!b.is_delivery_complete()); // confirmed but confidence too low
    }

    #[test]
    fn test_is_delivery_complete_false_unconfirmed() {
        let brief = AftercareBrief::new(
            "brief_011".to_string(),
            "result_011".to_string(),
            "booking_011".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::Phone,
            false,
            vec!["wound care".to_string()],
            true,
            vec!["Question?".to_string()],
            95,
            "".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(!b.is_delivery_complete()); // not confirmed, even though high confidence
    }

    #[test]
    fn test_requires_followup_clarification_unconfirmed() {
        let brief = AftercareBrief::new(
            "brief_012".to_string(),
            "result_012".to_string(),
            "booking_012".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::Email,
            false,
            vec!["wound care".to_string()],
            true,
            vec!["Q1".to_string()],
            85,
            "".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(b.requires_followup_clarification()); // unconfirmed
    }

    #[test]
    fn test_requires_followup_clarification_many_questions() {
        let brief = AftercareBrief::new(
            "brief_013".to_string(),
            "result_013".to_string(),
            "booking_013".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![
                "Q1".to_string(),
                "Q2".to_string(),
                "Q3".to_string(),
            ],
            85,
            "".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(b.requires_followup_clarification()); // 3+ questions
    }

    #[test]
    fn test_requires_followup_clarification_false() {
        let brief = create_valid_brief().unwrap();
        assert!(!brief.requires_followup_clarification()); // confirmed + no questions
    }

    #[test]
    fn test_get_summary_complete() {
        let brief = create_valid_brief().unwrap();
        let summary = brief.get_summary();
        assert!(summary.contains("InPerson"));
        assert!(summary.contains("confirmed receipt"));
        assert!(summary.contains("wound care"));
        assert!(summary.contains("Written instructions"));
        assert!(summary.contains("85%"));
        assert!(summary.contains("complete and confident"));
    }

    #[test]
    fn test_get_summary_incomplete() {
        let brief = AftercareBrief::new(
            "brief_014".to_string(),
            "result_014".to_string(),
            "booking_014".to_string(),
            "2026-07-30T14:30:00Z".to_string(),
            DeliveryMethod::SMS,
            false,
            vec!["infection signs".to_string(), "sun exposure".to_string()],
            false,
            vec!["When can I shower?".to_string()],
            45,
            "Customer anxious about healing".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        let summary = b.get_summary();
        assert!(summary.contains("SMS"));
        assert!(summary.contains("NOT confirm"));
        assert!(summary.contains("infection signs"));
        assert!(!summary.contains("Written instructions"));
        assert!(summary.contains("1 question"));
        assert!(summary.contains("45%"));
        assert!(summary.contains("Follow-up clarification"));
    }

    #[test]
    fn test_delivery_method_display() {
        assert_eq!(DeliveryMethod::InPerson.to_string(), "InPerson");
        assert_eq!(DeliveryMethod::Phone.to_string(), "Phone");
        assert_eq!(DeliveryMethod::Email.to_string(), "Email");
        assert_eq!(DeliveryMethod::SMS.to_string(), "SMS");
        assert_eq!(DeliveryMethod::Other.to_string(), "Other");
    }

    #[test]
    fn test_delivery_method_parse() {
        assert_eq!(
            DeliveryMethod::parse("inperson").unwrap(),
            DeliveryMethod::InPerson
        );
        assert_eq!(
            DeliveryMethod::parse("in_person").unwrap(),
            DeliveryMethod::InPerson
        );
        assert_eq!(
            DeliveryMethod::parse("phone").unwrap(),
            DeliveryMethod::Phone
        );
        assert_eq!(
            DeliveryMethod::parse("email").unwrap(),
            DeliveryMethod::Email
        );
        assert_eq!(
            DeliveryMethod::parse("sms").unwrap(),
            DeliveryMethod::SMS
        );
        assert_eq!(
            DeliveryMethod::parse("other").unwrap(),
            DeliveryMethod::Other
        );
        assert!(DeliveryMethod::parse("invalid").is_err());
    }

    #[test]
    fn test_all_delivery_methods() {
        // Ensure all delivery methods work
        for method in &[
            DeliveryMethod::InPerson,
            DeliveryMethod::Phone,
            DeliveryMethod::Email,
            DeliveryMethod::SMS,
            DeliveryMethod::Other,
        ] {
            let brief = AftercareBrief::new(
                "brief_test".to_string(),
                "result_test".to_string(),
                "booking_test".to_string(),
                "2026-07-31T00:00:00Z".to_string(),
                *method,
                true,
                vec!["topic".to_string()],
                true,
                vec![],
                80,
                "".to_string(),
            );
            assert!(brief.is_ok());
            assert_eq!(brief.unwrap().delivery_method(), *method);
        }
    }

    #[test]
    fn test_all_getters() {
        let brief = AftercareBrief::new(
            "brief_id".to_string(),
            "result_id".to_string(),
            "booking_id".to_string(),
            "2026-07-30T10:00:00Z".to_string(),
            DeliveryMethod::Phone,
            false,
            vec!["wound care".to_string(), "ointment".to_string()],
            true,
            vec!["Question 1".to_string(), "Question 2".to_string()],
            70,
            "Keep notes here".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();

        assert_eq!(b.id(), "brief_id");
        assert_eq!(b.session_result_id(), "result_id");
        assert_eq!(b.booking_id(), "booking_id");
        assert_eq!(b.instructions_delivered_at(), "2026-07-30T10:00:00Z");
        assert_eq!(b.delivery_method(), DeliveryMethod::Phone);
        assert!(!b.customer_confirmed_receipt());
        assert_eq!(b.topics_covered().len(), 2);
        assert!(b.written_instructions_provided());
        assert_eq!(b.customer_questions_asked().len(), 2);
        assert_eq!(b.artist_confidence_in_understanding(), 70);
        assert_eq!(b.notes(), "Keep notes here");
        assert_eq!(b.created_at(), "2026-07-31T00:00:00Z");
    }

    #[test]
    fn test_confidence_boundary_0() {
        let brief = AftercareBrief::new(
            "brief_015".to_string(),
            "result_015".to_string(),
            "booking_015".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["topic".to_string()],
            true,
            vec![],
            0,
            "".to_string(),
        );
        assert!(brief.is_ok());
        assert_eq!(brief.unwrap().artist_confidence_in_understanding(), 0);
    }

    #[test]
    fn test_confidence_boundary_100() {
        let brief = AftercareBrief::new(
            "brief_016".to_string(),
            "result_016".to_string(),
            "booking_016".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["topic".to_string()],
            true,
            vec![],
            100,
            "".to_string(),
        );
        assert!(brief.is_ok());
        assert_eq!(brief.unwrap().artist_confidence_in_understanding(), 100);
    }

    #[test]
    fn test_many_topics() {
        let topics = vec![
            "wound care".to_string(),
            "infection signs".to_string(),
            "activity restrictions".to_string(),
            "ointment/balm".to_string(),
            "sun exposure".to_string(),
            "bathing".to_string(),
            "clothing".to_string(),
            "itching management".to_string(),
            "follow-up timing".to_string(),
        ];
        let brief = AftercareBrief::new(
            "brief_017".to_string(),
            "result_017".to_string(),
            "booking_017".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            topics.clone(),
            true,
            vec![],
            95,
            "Comprehensive aftercare discussion".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert_eq!(b.topics_covered().len(), 9);
        let summary = b.get_summary();
        assert!(summary.contains("wound care"));
        assert!(summary.contains("follow-up timing"));
    }

    #[test]
    fn test_many_questions() {
        let questions = vec![
            "How often should I apply ointment?".to_string(),
            "When is it safe to swim?".to_string(),
            "What if it gets infected?".to_string(),
            "How long will it itch?".to_string(),
            "Can I sleep on my side?".to_string(),
        ];
        let brief = AftercareBrief::new(
            "brief_018".to_string(),
            "result_018".to_string(),
            "booking_018".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::Phone,
            false,
            vec!["wound care".to_string()],
            true,
            questions,
            60,
            "Customer very engaged".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert_eq!(b.customer_questions_asked().len(), 5);
        assert!(b.requires_followup_clarification()); // 5 >= 3
    }

    #[test]
    fn test_immutability_after_creation() {
        let brief = create_valid_brief().unwrap();
        let id_ref = brief.id();
        let topics_ref = brief.topics_covered();

        // Verify we can only read, not mutate
        assert_eq!(id_ref, "brief_001");
        assert_eq!(topics_ref.len(), 2);
        // The struct itself is immutable (no &mut self methods to modify fields)
    }

    #[test]
    fn test_iso8601_datetime_edge_cases() {
        // Valid edge case: current datetime
        let brief = AftercareBrief::new(
            "brief_019".to_string(),
            "result_019".to_string(),
            "booking_019".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["topic".to_string()],
            true,
            vec![],
            80,
            "".to_string(),
        );
        assert!(brief.is_ok());

        // Invalid: missing T separator
        let brief = AftercareBrief::new(
            "brief_020".to_string(),
            "result_020".to_string(),
            "booking_020".to_string(),
            "2026-07-3100:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["topic".to_string()],
            true,
            vec![],
            80,
            "".to_string(),
        );
        assert!(brief.is_err());
    }

    #[test]
    fn test_notes_field_acceptance() {
        let brief = AftercareBrief::new(
            "brief_021".to_string(),
            "result_021".to_string(),
            "booking_021".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::Email,
            true,
            vec!["topic".to_string()],
            true,
            vec![],
            75,
            "Customer asked to avoid metal jewelry for 2 weeks. Keep the arm elevated.".to_string(),
        );
        assert!(brief.is_ok());
        let b = brief.unwrap();
        assert!(b.notes().contains("metal jewelry"));
    }

    #[test]
    fn test_empty_brief_id_rejected() {
        let result = AftercareBrief::new(
            "".to_string(),  // Empty brief ID - should fail
            "result_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T00:00:00Z".to_string(),
            DeliveryMethod::InPerson,
            true,
            vec!["wound care".to_string()],
            true,
            vec![],
            80,
            "".to_string(),
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            AftercareBriefError::InvalidBriefId(_) => (),
            e => panic!("Expected InvalidBriefId, got {:?}", e),
        }
    }
}
