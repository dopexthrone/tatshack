/// BookingAgreement represents the contract between customer and artist.
///
/// It answers: **Is there a confirmed date with explicit terms?**
///
/// BookingAgreement is immutable once locked. It records:
/// - Customer and artist identification
/// - Confirmed consultation date and format (phone vs. in-person)
/// - Explicit terms (deposit, cancellation policy, refund window)
/// - Locked status (locked = final agreement)
///
/// Once locked, BookingAgreement cannot be changed. This ensures clear,
/// auditable record of the booking contract.
#[derive(Debug, Clone)]
pub struct BookingAgreement {
    /// Unique booking identifier.
    id: String,

    /// Customer making the booking.
    customer_id: String,

    /// Artist providing the tattoo service.
    artist_id: String,

    /// Date and time of the consultation (ISO 8601 timestamp).
    /// Must be a future date at creation time.
    consultation_date: String,

    /// How will the consultation happen?
    consultation_format: ConsultationFormat,

    /// Expected duration of consultation in minutes.
    /// Must be > 0 (e.g., 30, 60, 90).
    consultation_duration_min: u32,

    /// The explicit terms of the booking agreement.
    terms: BookingTerms,

    /// Is this agreement locked and immutable?
    /// Once locked=true, no mutations are allowed.
    locked: bool,

    /// When was this BookingAgreement created? (ISO 8601 timestamp)
    created_at: String,

    /// When was this BookingAgreement locked? (ISO 8601 timestamp, None if not locked)
    locked_at: Option<String>,
}

/// Consultation format: how will artist and customer interact?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsultationFormat {
    /// Phone or video call (artist can't see body in person)
    PhoneCall,

    /// In-person consultation (artist can see placement and skin)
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

/// BookingTerms: explicit agreement on money, cancellation, refunds.
#[derive(Debug, Clone)]
pub struct BookingTerms {
    /// Deposit amount in cents (e.g., 50000 = $500).
    /// Must be > 0.
    pub deposit_amount_cents: u32,

    /// How many days before consultation can customer cancel
    /// without forfeiting deposit? (e.g., 7, 14, 30)
    /// Must be > 0.
    pub cancellation_forfeit_within_days: u32,

    /// If customer cancels, can they get deposit back after this window?
    /// (e.g., true = can get refund after forfeit window expires)
    pub refund_after_days: bool,

    /// What happens if customer doesn't show? (e.g., "Deposit forfeited, no refund offered")
    pub no_show_consequence: String,

    /// Does artist require new deposit if customer reschedules?
    pub rebook_new_deposit_required: bool,
}

/// Error type for BookingAgreement operations.
#[derive(Debug, Clone)]
pub enum BookingAgreementError {
    /// Deposit amount is zero or invalid.
    InvalidDepositAmount(String),

    /// Consultation date is not a valid future date.
    InvalidConsultationDate(String),

    /// Consultation duration is zero or too short.
    InvalidConsultationDuration(String),

    /// Customer ID is empty or invalid.
    InvalidCustomerId(String),

    /// Artist ID is empty or invalid.
    InvalidArtistId(String),

    /// Cancellation window is zero or unreasonable.
    InvalidCancellationWindow(String),

    /// Terms contradict each other (e.g., cancellation window after refund).
    TermsContradiction(String),

    /// Trying to lock an already-locked agreement.
    AlreadyLockedError,
}

impl std::fmt::Display for BookingAgreementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDepositAmount(msg) => write!(f, "Invalid deposit amount: {}", msg),
            Self::InvalidConsultationDate(msg) => write!(f, "Invalid consultation date: {}", msg),
            Self::InvalidConsultationDuration(msg) => write!(f, "Invalid consultation duration: {}", msg),
            Self::InvalidCustomerId(msg) => write!(f, "Invalid customer ID: {}", msg),
            Self::InvalidArtistId(msg) => write!(f, "Invalid artist ID: {}", msg),
            Self::InvalidCancellationWindow(msg) => write!(f, "Invalid cancellation window: {}", msg),
            Self::TermsContradiction(msg) => write!(f, "Terms contradiction: {}", msg),
            Self::AlreadyLockedError => write!(f, "This BookingAgreement is already locked"),
        }
    }
}

impl std::error::Error for BookingAgreementError {}

impl BookingAgreement {
    /// Create a new BookingAgreement with full validation.
    ///
    /// This constructor validates:
    /// - customer_id and artist_id are not empty
    /// - consultation_date is a valid future date (basic format check)
    /// - consultation_duration_min > 0
    /// - deposit_amount_cents > 0
    /// - cancellation window is reasonable
    /// - terms are non-contradictory
    ///
    /// Returns Ok(BookingAgreement) if valid.
    /// Returns Err if any validation fails.
    ///
    /// The new BookingAgreement is NOT locked by default. Call lock() to immutabilize it.
    pub fn new(
        booking_id: String,
        customer_id: String,
        artist_id: String,
        consultation_date: String,
        consultation_format: ConsultationFormat,
        consultation_duration_min: u32,
        terms: BookingTerms,
    ) -> Result<Self, BookingAgreementError> {
        // Validate IDs
        if customer_id.trim().is_empty() {
            return Err(BookingAgreementError::InvalidCustomerId(
                "Customer ID cannot be empty".to_string(),
            ));
        }

        if artist_id.trim().is_empty() {
            return Err(BookingAgreementError::InvalidArtistId(
                "Artist ID cannot be empty".to_string(),
            ));
        }

        // Validate consultation date (basic ISO 8601 format check)
        validate_consultation_date(&consultation_date)?;

        // Validate consultation duration
        if consultation_duration_min == 0 {
            return Err(BookingAgreementError::InvalidConsultationDuration(
                "Consultation duration must be > 0 minutes".to_string(),
            ));
        }

        if consultation_duration_min > 480 {
            // 8 hours max seems reasonable
            return Err(BookingAgreementError::InvalidConsultationDuration(
                "Consultation duration > 8 hours is unrealistic".to_string(),
            ));
        }

        // Validate terms
        validate_booking_terms(&terms)?;

        // Validate no contradictions between terms
        validate_terms_consistency(&terms)?;

        let created_at = current_timestamp();

        Ok(Self {
            id: booking_id,
            customer_id,
            artist_id,
            consultation_date,
            consultation_format,
            consultation_duration_min,
            terms,
            locked: false,
            created_at,
            locked_at: None,
        })
    }

    /// Lock this BookingAgreement, making it immutable.
    ///
    /// Once locked, no mutations are allowed. This is the final step in
    /// confirming the booking contract.
    ///
    /// Returns Ok(()) if lock succeeds.
    /// Returns Err if already locked.
    pub fn lock(&mut self) -> Result<(), BookingAgreementError> {
        if self.locked {
            return Err(BookingAgreementError::AlreadyLockedError);
        }

        self.locked = true;
        self.locked_at = Some(current_timestamp());
        Ok(())
    }

    /// Check if this BookingAgreement is locked.
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Get the booking ID (immutable read).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the customer ID (immutable read).
    pub fn customer_id(&self) -> &str {
        &self.customer_id
    }

    /// Get the artist ID (immutable read).
    pub fn artist_id(&self) -> &str {
        &self.artist_id
    }

    /// Get the consultation date (immutable read).
    pub fn consultation_date(&self) -> &str {
        &self.consultation_date
    }

    /// Get the consultation format (immutable read).
    pub fn consultation_format(&self) -> ConsultationFormat {
        self.consultation_format
    }

    /// Get the consultation duration in minutes (immutable read).
    pub fn consultation_duration_min(&self) -> u32 {
        self.consultation_duration_min
    }

    /// Get the booking terms (immutable read).
    pub fn terms(&self) -> &BookingTerms {
        &self.terms
    }

    /// Get the creation timestamp (immutable read).
    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    /// Get the lock timestamp if locked, None otherwise.
    pub fn locked_at(&self) -> Option<&str> {
        self.locked_at.as_deref()
    }
}

/// Validate consultation date is a valid ISO 8601 timestamp.
/// This is a basic check; production should use chrono.
fn validate_consultation_date(date_str: &str) -> Result<(), BookingAgreementError> {
    let date_str = date_str.trim();

    if date_str.is_empty() {
        return Err(BookingAgreementError::InvalidConsultationDate(
            "Consultation date cannot be empty".to_string(),
        ));
    }

    // Basic ISO 8601 format check (YYYY-MM-DDTHH:MM:SSZ)
    if !date_str.contains("T") || (!date_str.contains("Z") && !date_str.contains("+")) {
        return Err(BookingAgreementError::InvalidConsultationDate(
            "Consultation date must be ISO 8601 format (e.g., 2026-08-15T14:30:00Z)".to_string(),
        ));
    }

    // Verify the date is strictly in the future
    validate_future_date(date_str)?;

    Ok(())
}

/// Validate that a consultation date is strictly in the future.
/// Extracts the datetime portion (before timezone) and compares lexicographically.
fn validate_future_date(consultation_date: &str) -> Result<(), BookingAgreementError> {
    let current = current_timestamp();

    // Extract datetime part (everything before 'Z', '+', or '-')
    // ISO 8601: "2026-08-15T14:30:00Z" or "2026-08-15T14:30:00+05:00"
    let consultation_datetime = extract_datetime_part(consultation_date);
    let current_datetime = extract_datetime_part(&current);

    // ISO 8601 format (YYYY-MM-DDTHH:MM:SS) is lexicographically sortable
    // The consultation date must be strictly greater than the current time
    if consultation_datetime <= current_datetime {
        return Err(BookingAgreementError::InvalidConsultationDate(
            format!("Consultation date must be strictly in the future (current: {})", current),
        ));
    }

    Ok(())
}

/// Extract the datetime portion from an ISO 8601 timestamp (removes timezone).
/// ISO 8601 format: YYYY-MM-DDTHH:MM:SS[timezone]
/// The timezone comes after the seconds and starts with Z, +, or - (after the T).
fn extract_datetime_part(timestamp: &str) -> String {
    // Find 'T' to locate the time portion
    if let Some(t_pos) = timestamp.find('T') {
        // Search for timezone indicators (Z, +, -) starting after the 'T'
        let after_t = &timestamp[t_pos..];
        if let Some(tz_pos) = after_t.find(|c| c == 'Z' || c == '+' || c == '-') {
            // Return everything up to the timezone indicator
            return timestamp[..t_pos + tz_pos].to_string();
        }
    }
    // If no timezone found, return the whole string
    timestamp.to_string()
}

/// Validate booking terms have valid individual values.
fn validate_booking_terms(terms: &BookingTerms) -> Result<(), BookingAgreementError> {
    // Deposit must be > 0
    if terms.deposit_amount_cents == 0 {
        return Err(BookingAgreementError::InvalidDepositAmount(
            "Deposit amount must be > 0 cents".to_string(),
        ));
    }

    // Sanity check: deposit under $0.01 or over $100k seems wrong
    if terms.deposit_amount_cents < 1 {
        return Err(BookingAgreementError::InvalidDepositAmount(
            "Deposit amount too small".to_string(),
        ));
    }

    if terms.deposit_amount_cents > 10_000_000 {
        return Err(BookingAgreementError::InvalidDepositAmount(
            "Deposit amount over $100k seems unrealistic. Verify the amount.".to_string(),
        ));
    }

    // Cancellation window must be > 0
    if terms.cancellation_forfeit_within_days == 0 {
        return Err(BookingAgreementError::InvalidCancellationWindow(
            "Cancellation forfeit window must be > 0 days".to_string(),
        ));
    }

    // Sanity check: cancellation window under 365 days
    if terms.cancellation_forfeit_within_days > 365 {
        return Err(BookingAgreementError::InvalidCancellationWindow(
            "Cancellation forfeit window > 1 year seems unrealistic".to_string(),
        ));
    }

    // No-show consequence must be documented
    if terms.no_show_consequence.trim().is_empty() {
        return Err(BookingAgreementError::TermsContradiction(
            "No-show consequence must be explicitly stated".to_string(),
        ));
    }

    Ok(())
}

/// Validate terms are consistent with each other.
fn validate_terms_consistency(terms: &BookingTerms) -> Result<(), BookingAgreementError> {
    // If refund_after_days is true, cancellation window should be less than some refund window.
    // (This is domain-specific logic, adjust as needed)

    // Basic consistency: terms should make business sense
    if terms.no_show_consequence.to_lowercase().contains("refund")
        && terms.cancellation_forfeit_within_days > 60
    {
        // Example: if no-show gets refunded, cancellation window shouldn't be too long
        return Err(BookingAgreementError::TermsContradiction(
            "Inconsistent terms: long cancellation window but refund on no-show".to_string(),
        ));
    }

    Ok(())
}

/// Helper: Get current timestamp in ISO 8601 format.
fn current_timestamp() -> String {
    // Placeholder; production should use chrono::Utc::now().to_rfc3339()
    "2026-07-31T12:00:00Z".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_booking_agreement() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000, // $500
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited, no refund offered".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_001".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_ok());
        let ba = result.unwrap();

        assert_eq!(ba.customer_id(), "customer_001");
        assert_eq!(ba.artist_id(), "artist_001");
        assert!(!ba.is_locked());
        assert_eq!(ba.consultation_duration_min(), 60);
        assert_eq!(ba.consultation_format(), ConsultationFormat::InPerson);
    }

    #[test]
    fn test_phone_call_format() {
        let terms = BookingTerms {
            deposit_amount_cents: 30000,
            cancellation_forfeit_within_days: 7,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_002".to_string(),
            "customer_002".to_string(),
            "artist_002".to_string(),
            "2026-08-20T10:00:00Z".to_string(),
            ConsultationFormat::PhoneCall,
            30,
            terms,
        );

        assert!(result.is_ok());
        let ba = result.unwrap();
        assert_eq!(ba.consultation_format(), ConsultationFormat::PhoneCall);
    }

    #[test]
    fn test_invalid_customer_id() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_003".to_string(),
            "".to_string(), // Invalid: empty
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidCustomerId(_) => (),
            e => panic!("Expected InvalidCustomerId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_artist_id() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_004".to_string(),
            "customer_001".to_string(),
            "".to_string(), // Invalid: empty
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidArtistId(_) => (),
            e => panic!("Expected InvalidArtistId, got {:?}", e),
        }
    }

    #[test]
    fn test_zero_deposit() {
        let terms = BookingTerms {
            deposit_amount_cents: 0, // Invalid
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_005".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidDepositAmount(_) => (),
            e => panic!("Expected InvalidDepositAmount, got {:?}", e),
        }
    }

    #[test]
    fn test_zero_consultation_duration() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_006".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            0, // Invalid: zero
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidConsultationDuration(_) => (),
            e => panic!("Expected InvalidConsultationDuration, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_consultation_date() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_007".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "".to_string(), // Invalid: empty
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidConsultationDate(_) => (),
            e => panic!("Expected InvalidConsultationDate, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_date_format() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_008".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "August 15, 2026".to_string(), // Invalid format
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidConsultationDate(_) => (),
            e => panic!("Expected InvalidConsultationDate, got {:?}", e),
        }
    }

    #[test]
    fn test_zero_cancellation_window() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 0, // Invalid
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_009".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidCancellationWindow(_) => (),
            e => panic!("Expected InvalidCancellationWindow, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_no_show_consequence() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "".to_string(), // Invalid: empty
            rebook_new_deposit_required: false,
        };

        let result = BookingAgreement::new(
            "booking_010".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::TermsContradiction(_) => (),
            e => panic!("Expected TermsContradiction, got {:?}", e),
        }
    }

    #[test]
    fn test_lock_booking_agreement() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let mut ba = BookingAgreement::new(
            "booking_011".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        )
        .unwrap();

        assert!(!ba.is_locked());

        // Lock it
        let lock_result = ba.lock();
        assert!(lock_result.is_ok());
        assert!(ba.is_locked());
        assert!(ba.locked_at().is_some());
    }

    #[test]
    fn test_cannot_lock_twice() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let mut ba = BookingAgreement::new(
            "booking_012".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        )
        .unwrap();

        // First lock succeeds
        assert!(ba.lock().is_ok());

        // Second lock fails
        let lock_again = ba.lock();
        assert!(lock_again.is_err());
        match lock_again.unwrap_err() {
            BookingAgreementError::AlreadyLockedError => (),
            e => panic!("Expected AlreadyLockedError, got {:?}", e),
        }
    }

    #[test]
    fn test_immutable_fields_after_creation() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        let ba = BookingAgreement::new(
            "booking_013".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms.clone(),
        )
        .unwrap();

        // All getter methods should return consistent values
        assert_eq!(ba.customer_id(), "customer_001");
        assert_eq!(ba.artist_id(), "artist_001");
        assert_eq!(ba.consultation_date(), "2026-08-15T14:30:00Z");
        assert_eq!(ba.consultation_format(), ConsultationFormat::InPerson);
        assert_eq!(ba.consultation_duration_min(), 60);
        assert_eq!(ba.terms().deposit_amount_cents, 50000);
        assert_eq!(ba.terms().cancellation_forfeit_within_days, 14);

        // created_at should be set
        assert!(!ba.created_at().is_empty());

        // locked_at should be None before locking
        assert!(ba.locked_at().is_none());
    }

    #[test]
    fn test_rebook_deposit_required_flag() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: true, // Artist requires new deposit on rebook
        };

        let ba = BookingAgreement::new(
            "booking_014".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-15T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            60,
            terms,
        )
        .unwrap();

        assert!(ba.terms().rebook_new_deposit_required);
    }

    #[test]
    fn test_past_consultation_date_rejected() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        // Current timestamp is 2026-07-31T12:00:00Z, so this date is in the past
        let result = BookingAgreement::new(
            "booking_past".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-07-31T11:00:00Z".to_string(), // Before current time
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidConsultationDate(msg) => {
                assert!(msg.contains("strictly in the future"));
            }
            e => panic!("Expected InvalidConsultationDate, got {:?}", e),
        }
    }

    #[test]
    fn test_present_consultation_date_rejected() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        // Exactly at current time should be rejected
        let result = BookingAgreement::new(
            "booking_present".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-07-31T12:00:00Z".to_string(), // Current timestamp
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            BookingAgreementError::InvalidConsultationDate(msg) => {
                assert!(msg.contains("strictly in the future"));
            }
            e => panic!("Expected InvalidConsultationDate, got {:?}", e),
        }
    }

    #[test]
    fn test_future_consultation_date_accepted() {
        let terms = BookingTerms {
            deposit_amount_cents: 50000,
            cancellation_forfeit_within_days: 14,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited".to_string(),
            rebook_new_deposit_required: false,
        };

        // This is after current time (2026-07-31T12:00:00Z)
        let result = BookingAgreement::new(
            "booking_future".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-07-31T13:00:00Z".to_string(), // After current time
            ConsultationFormat::InPerson,
            60,
            terms,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_full_workflow() {
        let terms = BookingTerms {
            deposit_amount_cents: 75000, // $750
            cancellation_forfeit_within_days: 21,
            refund_after_days: true,
            no_show_consequence: "Deposit forfeited, can rebook after 30 days".to_string(),
            rebook_new_deposit_required: false,
        };

        // Step 1: Create BookingAgreement
        let mut ba = BookingAgreement::new(
            "booking_015".to_string(),
            "customer_001".to_string(),
            "artist_001".to_string(),
            "2026-08-25T14:30:00Z".to_string(),
            ConsultationFormat::InPerson,
            90,
            terms,
        )
        .unwrap();

        assert!(!ba.is_locked());

        // Step 2: Verify all fields
        assert_eq!(ba.customer_id(), "customer_001");
        assert_eq!(ba.artist_id(), "artist_001");
        assert_eq!(ba.consultation_format(), ConsultationFormat::InPerson);
        assert_eq!(ba.consultation_duration_min(), 90);
        assert_eq!(ba.terms().deposit_amount_cents, 75000);

        // Step 3: Lock the agreement
        assert!(ba.lock().is_ok());
        assert!(ba.is_locked());
        assert!(ba.locked_at().is_some());

        // Step 4: Verify fields remain accessible after lock
        assert_eq!(ba.customer_id(), "customer_001");
        assert_eq!(ba.artist_id(), "artist_001");
    }
}
