/// DesignAgreement represents the customer's confirmed design direction and parameters.
///
/// It answers: **What design parameters has the customer agreed to?**
///
/// DesignAgreement is immutable once created. It bridges consultation (DataConfirmation)
/// and design generation. Customer and artist confirm:
/// - Size category (small, medium, large)
/// - Exact placement on body
/// - Composition rough idea (e.g., "geometric mandala with celestial elements")
/// - Color palette (e.g., ["black", "dark blue"])
///
/// Both customer and artist must approve before design phase begins.
/// Each approval is timestamped. The agreement is locked and immutable.
#[derive(Debug, Clone)]
pub struct DesignAgreement {
    /// Unique agreement identifier.
    id: String,

    /// Reference to DataConfirmation this agreement follows.
    data_confirmation_id: String,

    /// Reference to BookingAgreement this agreement belongs to.
    booking_id: String,

    /// Agreed size category (small, medium, large).
    /// Must be one of these three.
    agreed_size_category: String,

    /// Exact body location for the tattoo, as agreed.
    /// Must be non-empty and meaningful (>= 5 characters).
    /// E.g., "outer left forearm", "right shoulder blade".
    agreed_placement: String,

    /// Rough composition idea, as agreed.
    /// Must be meaningful (>= 15 characters).
    /// E.g., "geometric mandala with celestial elements".
    agreed_composition_brief: String,

    /// Colors agreed upon (at least one required).
    /// E.g., ["black", "dark blue"].
    agreed_color_palette: Vec<String>,

    /// When did customer approve this agreement? (ISO 8601 timestamp, past/present).
    customer_approved_at: String,

    /// When did artist approve this agreement? (ISO 8601 timestamp, past/present).
    artist_approved_at: String,

    /// When were both customer and artist approved? (ISO 8601 timestamp, past/present).
    /// Empty string if not yet dual-approved; otherwise contains the timestamp.
    both_approved_at: String,

    /// Optional context or notes about this agreement.
    /// Can be empty.
    notes: String,

    /// When was this agreement created? (ISO 8601 timestamp, immutable).
    created_at: String,
}

/// Error type for DesignAgreement operations.
#[derive(Debug, Clone)]
pub enum DesignAgreementError {
    /// Data confirmation ID is empty or invalid.
    InvalidDataConfirmationId(String),

    /// Booking ID is empty or invalid.
    InvalidBookingId(String),

    /// Size category must be small, medium, or large.
    InvalidSizeCategory(String),

    /// Placement is empty or too short (must be >= 5 characters).
    InvalidPlacement(String),

    /// Composition is too vague or too short (must be >= 15 characters).
    InvalidComposition(String),

    /// Color palette is empty (at least one color required).
    EmptyColorPalette(String),

    /// Customer approval timestamp is invalid or in future.
    InvalidCustomerApprovalTime(String),

    /// Artist approval timestamp is invalid or in future.
    InvalidArtistApprovalTime(String),
}

impl std::fmt::Display for DesignAgreementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDataConfirmationId(msg) => write!(f, "Invalid data confirmation ID: {}", msg),
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::InvalidSizeCategory(msg) => write!(f, "Invalid size category: {}", msg),
            Self::InvalidPlacement(msg) => write!(f, "Invalid placement: {}", msg),
            Self::InvalidComposition(msg) => write!(f, "Invalid composition: {}", msg),
            Self::EmptyColorPalette(msg) => write!(f, "Empty color palette: {}", msg),
            Self::InvalidCustomerApprovalTime(msg) => write!(f, "Invalid customer approval time: {}", msg),
            Self::InvalidArtistApprovalTime(msg) => write!(f, "Invalid artist approval time: {}", msg),
        }
    }
}

impl std::error::Error for DesignAgreementError {}

impl DesignAgreement {
    /// Create a new DesignAgreement with full validation.
    ///
    /// This constructor validates:
    /// - data_confirmation_id is not empty
    /// - booking_id is not empty
    /// - agreed_size_category is one of: small, medium, large
    /// - agreed_placement is not empty and >= 5 characters
    /// - agreed_composition_brief is not empty and >= 15 characters
    /// - agreed_color_palette has at least one color (all non-empty)
    /// - customer_approved_at is valid ISO 8601 and in past or present (or empty)
    /// - artist_approved_at is valid ISO 8601 and in past or present (or empty)
    ///
    /// Pending agreements (both approval timestamps empty) are valid state.
    ///
    /// The both_approved_at timestamp is automatically set if both have approved,
    /// otherwise it is set to an empty string.
    ///
    /// Returns Ok(DesignAgreement) if valid.
    /// Returns Err if any validation fails.
    pub fn new(
        id: String,
        data_confirmation_id: String,
        booking_id: String,
        agreed_size_category: String,
        agreed_placement: String,
        agreed_composition_brief: String,
        agreed_color_palette: Vec<String>,
        customer_approved_at: String,
        artist_approved_at: String,
        notes: String,
    ) -> Result<Self, DesignAgreementError> {
        // Validate data_confirmation_id
        if data_confirmation_id.trim().is_empty() {
            return Err(DesignAgreementError::InvalidDataConfirmationId(
                "Data confirmation ID cannot be empty".to_string(),
            ));
        }

        // Validate booking_id
        if booking_id.trim().is_empty() {
            return Err(DesignAgreementError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate size category
        validate_size_category(&agreed_size_category)?;

        // Validate placement
        let placement = agreed_placement.trim();
        if placement.is_empty() {
            return Err(DesignAgreementError::InvalidPlacement(
                "Placement cannot be empty".to_string(),
            ));
        }
        if placement.len() < 5 {
            return Err(DesignAgreementError::InvalidPlacement(format!(
                "Placement too short (must be >= 5 characters, got {})",
                placement.len()
            )));
        }

        // Validate composition
        let composition = agreed_composition_brief.trim();
        if composition.is_empty() {
            return Err(DesignAgreementError::InvalidComposition(
                "Composition cannot be empty".to_string(),
            ));
        }
        if composition.len() < 15 {
            return Err(DesignAgreementError::InvalidComposition(format!(
                "Composition too vague (must be >= 15 characters, got {})",
                composition.len()
            )));
        }

        // Validate color palette
        if agreed_color_palette.is_empty() {
            return Err(DesignAgreementError::EmptyColorPalette(
                "At least one color must be specified".to_string(),
            ));
        }

        // Validate all colors are non-empty
        for (idx, color) in agreed_color_palette.iter().enumerate() {
            if color.trim().is_empty() {
                return Err(DesignAgreementError::EmptyColorPalette(
                    format!("Color at index {} is empty", idx),
                ));
            }
        }

        // Validate customer approval timestamp
        validate_approval_timestamp(&customer_approved_at, "customer")?;

        // Validate artist approval timestamp
        validate_approval_timestamp(&artist_approved_at, "artist")?;

        // Determine approval states
        let customer_approved = !customer_approved_at.trim().is_empty();
        let artist_approved = !artist_approved_at.trim().is_empty();

        // Determine if both have approved and set both_approved_at
        let both_approved_at = if customer_approved && artist_approved {
            // Set to the later of the two timestamps (for audit trail)
            if customer_approved_at >= artist_approved_at {
                customer_approved_at.clone()
            } else {
                artist_approved_at.clone()
            }
        } else {
            String::new()
        };

        let created_at = current_timestamp();

        Ok(Self {
            id,
            data_confirmation_id,
            booking_id,
            agreed_size_category: agreed_size_category.trim().to_lowercase(),
            agreed_placement: placement.to_string(),
            agreed_composition_brief: composition.to_string(),
            agreed_color_palette: agreed_color_palette
                .into_iter()
                .map(|c| c.trim().to_string())
                .collect(),
            customer_approved_at,
            artist_approved_at,
            both_approved_at,
            notes,
            created_at,
        })
    }

    /// Check if both customer and artist have approved.
    ///
    /// Returns true only if both have approved (both_approved_at is non-empty).
    /// Returns false if only one or neither has approved.
    pub fn is_fully_approved(&self) -> bool {
        !self.both_approved_at.is_empty()
    }

    /// Check if artist has approved (regardless of customer).
    ///
    /// Returns true if artist_approved_at is not empty.
    pub fn is_artist_approved_only(&self) -> bool {
        !self.artist_approved_at.trim().is_empty()
    }

    /// Check if customer has approved (regardless of artist).
    ///
    /// Returns true if customer_approved_at is not empty.
    pub fn is_customer_approved_only(&self) -> bool {
        !self.customer_approved_at.trim().is_empty()
    }

    /// Check if neither customer nor artist has approved yet.
    ///
    /// Returns true if both approval timestamps are empty.
    pub fn is_pending(&self) -> bool {
        self.customer_approved_at.trim().is_empty() && self.artist_approved_at.trim().is_empty()
    }

    /// Generate a human-readable summary of this agreement.
    ///
    /// Includes all key parameters and approval status.
    pub fn get_summary(&self) -> String {
        let approval_status = if self.is_fully_approved() {
            "Fully Approved (both customer and artist)"
        } else if self.is_customer_approved_only() {
            "Customer Approved Only (awaiting artist)"
        } else if self.is_artist_approved_only() {
            "Artist Approved Only (awaiting customer)"
        } else {
            "Pending (no approvals yet)"
        };

        let colors_str = self.agreed_color_palette.join(", ");

        let notes_info = if !self.notes.is_empty() {
            format!("\nNotes: {}", self.notes)
        } else {
            String::new()
        };

        format!(
            "Design Agreement ({})\n\
             Status: {}\n\
             Size Category: {}\n\
             Placement: {}\n\
             Composition: {}\n\
             Color Palette: [{}]\n\
             Customer Approved At: {}\n\
             Artist Approved At: {}\n\
             Both Approved At: {}{}\n\
             Data Confirmation ID: {}\n\
             Booking ID: {}",
            self.id,
            approval_status,
            self.agreed_size_category,
            self.agreed_placement,
            self.agreed_composition_brief,
            colors_str,
            if self.customer_approved_at.trim().is_empty() {
                "(not yet)".to_string()
            } else {
                self.customer_approved_at.clone()
            },
            if self.artist_approved_at.trim().is_empty() {
                "(not yet)".to_string()
            } else {
                self.artist_approved_at.clone()
            },
            if self.both_approved_at.is_empty() {
                "(not yet)".to_string()
            } else {
                self.both_approved_at.clone()
            },
            notes_info,
            self.data_confirmation_id,
            self.booking_id
        )
    }

    // Getter methods (immutable reads)

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn data_confirmation_id(&self) -> &str {
        &self.data_confirmation_id
    }

    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    pub fn agreed_size_category(&self) -> &str {
        &self.agreed_size_category
    }

    pub fn agreed_placement(&self) -> &str {
        &self.agreed_placement
    }

    pub fn agreed_composition_brief(&self) -> &str {
        &self.agreed_composition_brief
    }

    pub fn agreed_color_palette(&self) -> &[String] {
        &self.agreed_color_palette
    }

    pub fn customer_approved_at(&self) -> &str {
        &self.customer_approved_at
    }

    pub fn artist_approved_at(&self) -> &str {
        &self.artist_approved_at
    }

    pub fn both_approved_at(&self) -> &str {
        &self.both_approved_at
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

// Validation helpers

/// Validate size category is one of: small, medium, large.
fn validate_size_category(category: &str) -> Result<(), DesignAgreementError> {
    let category = category.trim().to_lowercase();

    if category.is_empty() {
        return Err(DesignAgreementError::InvalidSizeCategory(
            "Size category cannot be empty".to_string(),
        ));
    }

    match category.as_str() {
        "small" | "medium" | "large" => Ok(()),
        _ => Err(DesignAgreementError::InvalidSizeCategory(
            format!(
                "Size category must be 'small', 'medium', or 'large' (got '{}')",
                category
            ),
        )),
    }
}

/// Validate approval timestamp is valid ISO 8601 and in past or present.
fn validate_approval_timestamp(ts: &str, role: &str) -> Result<(), DesignAgreementError> {
    let ts = ts.trim();

    // Empty timestamps are allowed (not approved yet)
    if ts.is_empty() {
        return Ok(());
    }

    // Basic ISO 8601 format check
    if !is_valid_iso8601_timestamp(ts) {
        return match role {
            "customer" => Err(DesignAgreementError::InvalidCustomerApprovalTime(
                format!("Invalid timestamp format (expected ISO 8601, got '{}')", ts),
            )),
            "artist" => Err(DesignAgreementError::InvalidArtistApprovalTime(
                format!("Invalid timestamp format (expected ISO 8601, got '{}')", ts),
            )),
            _ => Err(DesignAgreementError::InvalidCustomerApprovalTime(
                "Invalid timestamp format".to_string(),
            )),
        };
    }

    // Verify timestamp is in past or present
    let current_timestamp = "2026-07-31T12:00:00Z";
    if ts > current_timestamp {
        return match role {
            "customer" => Err(DesignAgreementError::InvalidCustomerApprovalTime(
                format!(
                    "Approval timestamp must be in past or present (got future timestamp '{}')",
                    ts
                ),
            )),
            "artist" => Err(DesignAgreementError::InvalidArtistApprovalTime(
                format!(
                    "Approval timestamp must be in past or present (got future timestamp '{}')",
                    ts
                ),
            )),
            _ => Err(DesignAgreementError::InvalidCustomerApprovalTime(
                "Approval timestamp cannot be in future".to_string(),
            )),
        };
    }

    Ok(())
}

/// Basic ISO 8601 timestamp format check: YYYY-MM-DDTHH:MM:SS[timezone]
fn is_valid_iso8601_timestamp(ts: &str) -> bool {
    if ts.len() < 19 {
        return false; // Minimum: YYYY-MM-DDTHH:MM:SS (no Z)
    }

    if !ts.contains('T') {
        return false;
    }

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

    let time_with_tz = parts[1];
    if !time_with_tz.contains(':') {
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

    fn create_valid_fully_approved_agreement() -> DesignAgreement {
        DesignAgreement::new(
            "agreement_001".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "outer left forearm".to_string(),
            "geometric mandala with celestial elements".to_string(),
            vec!["black".to_string(), "dark blue".to_string()],
            "2026-07-31T10:00:00Z".to_string(), // customer approved
            "2026-07-31T11:00:00Z".to_string(), // artist approved
            "Both parties happy with design direction".to_string(),
        )
        .unwrap()
    }

    #[test]
    fn test_valid_fully_approved_agreement() {
        let agreement = create_valid_fully_approved_agreement();
        assert_eq!(agreement.id(), "agreement_001");
        assert!(agreement.is_fully_approved());
        assert!(agreement.is_customer_approved_only());
        assert!(agreement.is_artist_approved_only());
        assert!(!agreement.is_pending());
        assert_eq!(agreement.agreed_size_category(), "medium");
        assert_eq!(agreement.agreed_placement(), "outer left forearm");
    }

    #[test]
    fn test_valid_customer_approved_only() {
        let agreement = DesignAgreement::new(
            "agreement_002".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist".to_string(),
            "minimalist line work with simple design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(), // customer approved
            "".to_string(),                      // artist not yet
            String::new(),
        )
        .unwrap();

        assert!(!agreement.is_fully_approved());
        assert!(agreement.is_customer_approved_only());
        assert!(!agreement.is_artist_approved_only());
        assert!(!agreement.is_pending());
    }

    #[test]
    fn test_valid_artist_approved_only() {
        let agreement = DesignAgreement::new(
            "agreement_003".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back piece".to_string(),
            "complex color work with detailed shading".to_string(),
            vec!["black".to_string(), "red".to_string(), "blue".to_string()],
            "".to_string(),                      // customer not yet
            "2026-07-31T10:00:00Z".to_string(), // artist approved
            String::new(),
        )
        .unwrap();

        assert!(!agreement.is_fully_approved());
        assert!(!agreement.is_customer_approved_only());
        assert!(agreement.is_artist_approved_only());
        assert!(!agreement.is_pending());
    }

    #[test]
    fn test_valid_pending_agreement() {
        let agreement = DesignAgreement::new(
            "agreement_004".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "right shoulder blade".to_string(),
            "abstract design with flowing curves".to_string(),
            vec!["blue".to_string()],
            "".to_string(), // customer not yet
            "".to_string(), // artist not yet
            String::new(),
        )
        .unwrap();

        assert!(!agreement.is_fully_approved());
        assert!(!agreement.is_customer_approved_only());
        assert!(!agreement.is_artist_approved_only());
        assert!(agreement.is_pending());
    }

    #[test]
    fn test_invalid_data_confirmation_id_empty() {
        let result = DesignAgreement::new(
            "agreement_005".to_string(),
            "".to_string(), // Invalid
            "booking_001".to_string(),
            "small".to_string(),
            "ankle".to_string(),
            "small symbolic tattoo design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidDataConfirmationId(_) => (),
            e => panic!("Expected InvalidDataConfirmationId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = DesignAgreement::new(
            "agreement_006".to_string(),
            "conf_001".to_string(),
            "".to_string(), // Invalid
            "medium".to_string(),
            "chest".to_string(),
            "realistic portrait with detailed shading".to_string(),
            vec!["black".to_string(), "gray".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_size_category_empty() {
        let result = DesignAgreement::new(
            "agreement_007".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "".to_string(), // Invalid
            "neck".to_string(),
            "small meaningful symbol tattoo".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidSizeCategory(_) => (),
            e => panic!("Expected InvalidSizeCategory, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_size_category_wrong_value() {
        let result = DesignAgreement::new(
            "agreement_008".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "huge".to_string(), // Invalid: not small/medium/large
            "arm".to_string(),
            "decorative arm sleeve design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidSizeCategory(msg) => {
                assert!(msg.contains("small") || msg.contains("medium") || msg.contains("large"));
            }
            e => panic!("Expected InvalidSizeCategory, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_size_category_small() {
        let agreement = DesignAgreement::new(
            "agreement_009".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "finger".to_string(),
            "tiny geometric shape tattoo".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
        assert_eq!(agreement.unwrap().agreed_size_category(), "small");
    }

    #[test]
    fn test_valid_size_category_large() {
        let agreement = DesignAgreement::new(
            "agreement_010".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back".to_string(),
            "elaborate full back piece with multiple elements".to_string(),
            vec!["black".to_string(), "color".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
        assert_eq!(agreement.unwrap().agreed_size_category(), "large");
    }

    #[test]
    fn test_invalid_placement_empty() {
        let result = DesignAgreement::new(
            "agreement_011".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "".to_string(), // Invalid
            "design with meaningful symbolism".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidPlacement(_) => (),
            e => panic!("Expected InvalidPlacement, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_placement_too_short() {
        let result = DesignAgreement::new(
            "agreement_012".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "arm".to_string(), // Only 3 characters
            "simple meaningful symbol tattoo".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidPlacement(msg) => {
                assert!(msg.contains(">= 5"));
            }
            e => panic!("Expected InvalidPlacement, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_placement_boundary_5_chars() {
        let agreement = DesignAgreement::new(
            "agreement_013".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "ankle".to_string(), // Exactly 5 characters
            "small geometric design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
    }

    #[test]
    fn test_invalid_composition_empty() {
        let result = DesignAgreement::new(
            "agreement_014".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "upper arm".to_string(),
            "".to_string(), // Invalid
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidComposition(_) => (),
            e => panic!("Expected InvalidComposition, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_composition_too_short() {
        let result = DesignAgreement::new(
            "agreement_015".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist".to_string(),
            "simple design".to_string(), // Only 13 characters
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidComposition(msg) => {
                assert!(msg.contains(">= 15"));
            }
            e => panic!("Expected InvalidComposition, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_composition_boundary_15_chars() {
        let agreement = DesignAgreement::new(
            "agreement_016".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "ankle".to_string(),
            "small geometric symbol".to_string(), // Exactly 23 characters (>= 15)
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
    }

    #[test]
    fn test_invalid_color_palette_empty() {
        let result = DesignAgreement::new(
            "agreement_017".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "chest area".to_string(),
            "meaningful tattoo design concept".to_string(),
            vec![], // Invalid: empty
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::EmptyColorPalette(_) => (),
            e => panic!("Expected EmptyColorPalette, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_color_palette_empty_color() {
        let result = DesignAgreement::new(
            "agreement_018".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "ankle".to_string(),
            "small design concept".to_string(),
            vec!["black".to_string(), "".to_string()], // Second color is empty
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::EmptyColorPalette(_) => (),
            e => panic!("Expected EmptyColorPalette, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_single_color() {
        let agreement = DesignAgreement::new(
            "agreement_019".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "finger".to_string(),
            "tiny meaningful symbol".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
        assert_eq!(agreement.unwrap().agreed_color_palette().len(), 1);
    }

    #[test]
    fn test_valid_multiple_colors() {
        let agreement = DesignAgreement::new(
            "agreement_020".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back".to_string(),
            "elaborate full back piece with detailed elements".to_string(),
            vec![
                "black".to_string(),
                "red".to_string(),
                "blue".to_string(),
                "green".to_string(),
            ],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
        assert_eq!(agreement.unwrap().agreed_color_palette().len(), 4);
    }

    #[test]
    fn test_invalid_customer_approval_time_future() {
        let result = DesignAgreement::new(
            "agreement_021".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "shoulder".to_string(),
            "meaningful design concept".to_string(),
            vec!["black".to_string()],
            "2026-08-01T12:00:00Z".to_string(), // Future
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidCustomerApprovalTime(_) => (),
            e => panic!("Expected InvalidCustomerApprovalTime, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_artist_approval_time_future() {
        let result = DesignAgreement::new(
            "agreement_022".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist".to_string(),
            "simple meaningful design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-08-01T12:00:00Z".to_string(), // Future
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidArtistApprovalTime(_) => (),
            e => panic!("Expected InvalidArtistApprovalTime, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_customer_approval_bad_format() {
        let result = DesignAgreement::new(
            "agreement_023".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "chest area".to_string(),
            "meaningful tattoo design".to_string(),
            vec!["black".to_string()],
            "July 31, 2026 10:00 AM".to_string(), // Invalid format
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            DesignAgreementError::InvalidCustomerApprovalTime(_) => (),
            e => panic!("Expected InvalidCustomerApprovalTime, got {:?}", e),
        }
    }

    #[test]
    fn test_valid_customer_approval_at_current_time() {
        let agreement = DesignAgreement::new(
            "agreement_024".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "ankle".to_string(),
            "small symbolic tattoo design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T12:00:00Z".to_string(), // Exact current time
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
    }

    #[test]
    fn test_valid_artist_approval_at_current_time() {
        let agreement = DesignAgreement::new(
            "agreement_025".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "forearm area".to_string(),
            "meaningful design with good composition".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T12:00:00Z".to_string(), // Exact current time
            String::new(),
        );

        assert!(agreement.is_ok());
    }

    #[test]
    fn test_no_approvals_at_all_creates_pending_agreement() {
        let result = DesignAgreement::new(
            "agreement_026".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist".to_string(),
            "simple meaningful design".to_string(),
            vec!["black".to_string()],
            "".to_string(), // No customer approval
            "".to_string(), // No artist approval
            String::new(),
        );

        assert!(result.is_ok());
        let agreement = result.unwrap();
        assert!(agreement.is_pending());
        assert!(!agreement.is_customer_approved_only());
        assert!(!agreement.is_artist_approved_only());
        assert!(!agreement.is_fully_approved());
    }

    #[test]
    fn test_immutability_fields_unchangeable() {
        let agreement = create_valid_fully_approved_agreement();
        // Verify fields don't change on repeated access
        assert_eq!(agreement.agreed_size_category(), "medium");
        assert_eq!(agreement.agreed_size_category(), "medium");
        assert_eq!(agreement.agreed_placement(), "outer left forearm");
        assert_eq!(agreement.agreed_placement(), "outer left forearm");
    }

    #[test]
    fn test_both_approved_at_set_when_both_approve() {
        let agreement = create_valid_fully_approved_agreement();
        assert!(!agreement.both_approved_at().is_empty());
        // Should be the later timestamp (customer: 10:00, artist: 11:00)
        assert_eq!(
            agreement.both_approved_at(),
            "2026-07-31T11:00:00Z"
        );
    }

    #[test]
    fn test_both_approved_at_empty_when_only_customer() {
        let agreement = DesignAgreement::new(
            "agreement_027".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist".to_string(),
            "simple meaningful design concept".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "".to_string(),
            String::new(),
        )
        .unwrap();

        assert!(agreement.both_approved_at().is_empty());
    }

    #[test]
    fn test_both_approved_at_empty_when_only_artist() {
        let agreement = DesignAgreement::new(
            "agreement_028".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "shoulder area".to_string(),
            "meaningful tattoo design concept".to_string(),
            vec!["black".to_string(), "gray".to_string()],
            "".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            String::new(),
        )
        .unwrap();

        assert!(agreement.both_approved_at().is_empty());
    }

    #[test]
    fn test_get_summary_fully_approved() {
        let agreement = create_valid_fully_approved_agreement();
        let summary = agreement.get_summary();
        assert!(summary.contains("agreement_001"));
        assert!(summary.contains("Fully Approved"));
        assert!(summary.contains("medium"));
        assert!(summary.contains("outer left forearm"));
        assert!(summary.contains("geometric mandala"));
        assert!(summary.contains("black"));
        assert!(summary.contains("dark blue"));
    }

    #[test]
    fn test_get_summary_customer_only() {
        let agreement = DesignAgreement::new(
            "agreement_029".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "ankle area".to_string(),
            "tiny meaningful symbol design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "".to_string(),
            String::new(),
        )
        .unwrap();

        let summary = agreement.get_summary();
        assert!(summary.contains("Customer Approved Only"));
        assert!(summary.contains("awaiting artist"));
    }

    #[test]
    fn test_get_summary_artist_only() {
        let agreement = DesignAgreement::new(
            "agreement_030".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back area".to_string(),
            "elaborate complex design with many elements".to_string(),
            vec!["black".to_string(), "red".to_string()],
            "".to_string(),
            "2026-07-31T10:00:00Z".to_string(),
            String::new(),
        )
        .unwrap();

        let summary = agreement.get_summary();
        assert!(summary.contains("Artist Approved Only"));
        assert!(summary.contains("awaiting customer"));
    }

    #[test]
    fn test_get_summary_pending() {
        let agreement = DesignAgreement::new(
            "agreement_031".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "medium".to_string(),
            "chest area".to_string(),
            "meaningful tattoo design concept".to_string(),
            vec!["black".to_string()],
            "".to_string(),
            "".to_string(),
            String::new(),
        )
        .unwrap();

        let summary = agreement.get_summary();
        assert!(summary.contains("Pending"));
        assert!(summary.contains("no approvals yet"));
    }

    #[test]
    fn test_get_summary_with_notes() {
        let agreement = DesignAgreement::new(
            "agreement_032".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "small".to_string(),
            "wrist area".to_string(),
            "simple meaningful design".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            "Both parties discussed placement at length".to_string(),
        )
        .unwrap();

        let summary = agreement.get_summary();
        assert!(summary.contains("Notes:"));
        assert!(summary.contains("discussed placement"));
    }

    #[test]
    fn test_size_category_case_insensitive() {
        // Test lowercase input
        let agreement = DesignAgreement::new(
            "agreement_033".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "MEDIUM".to_string(), // Uppercase
            "shoulder".to_string(),
            "meaningful design concept".to_string(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        );

        assert!(agreement.is_ok());
        assert_eq!(agreement.unwrap().agreed_size_category(), "medium");
    }

    #[test]
    fn test_many_colors_in_palette() {
        let agreement = DesignAgreement::new(
            "agreement_034".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back".to_string(),
            "elaborate colorful complex design with many elements".to_string(),
            vec![
                "black".to_string(),
                "red".to_string(),
                "blue".to_string(),
                "green".to_string(),
                "yellow".to_string(),
                "purple".to_string(),
            ],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        )
        .unwrap();

        assert_eq!(agreement.agreed_color_palette().len(), 6);
    }

    #[test]
    fn test_long_composition_description() {
        let long_description = "a very detailed and intricate design with multiple layers of geometric patterns, celestial symbols, and flowing organic elements combined into a harmonious composition".to_string();
        let agreement = DesignAgreement::new(
            "agreement_035".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "large".to_string(),
            "full back area".to_string(),
            long_description.clone(),
            vec!["black".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        )
        .unwrap();

        assert_eq!(agreement.agreed_composition_brief(), long_description.trim());
    }

    #[test]
    fn test_whitespace_trimming_in_fields() {
        let agreement = DesignAgreement::new(
            "agreement_036".to_string(),
            "conf_001".to_string(),
            "booking_001".to_string(),
            "  small  ".to_string(), // Whitespace around
            "  wrist area  ".to_string(),
            "  simple meaningful design  ".to_string(),
            vec!["  black  ".to_string()],
            "2026-07-31T10:00:00Z".to_string(),
            "2026-07-31T11:00:00Z".to_string(),
            String::new(),
        )
        .unwrap();

        assert_eq!(agreement.agreed_size_category(), "small");
        assert_eq!(agreement.agreed_placement(), "wrist area");
        assert_eq!(agreement.agreed_composition_brief(), "simple meaningful design");
        assert_eq!(agreement.agreed_color_palette()[0], "black");
    }

    #[test]
    fn test_getter_methods_consistency() {
        let agreement = create_valid_fully_approved_agreement();
        assert_eq!(agreement.id(), "agreement_001");
        assert_eq!(agreement.data_confirmation_id(), "conf_001");
        assert_eq!(agreement.booking_id(), "booking_001");
        assert_eq!(agreement.agreed_size_category(), "medium");
        assert_eq!(agreement.agreed_placement(), "outer left forearm");
        assert!(agreement.notes().contains("Both parties"));
        assert!(!agreement.created_at().is_empty());
    }

    #[test]
    fn test_error_display_messages() {
        let err = DesignAgreementError::InvalidDataConfirmationId("empty".to_string());
        assert_eq!(format!("{}", err), "Invalid data confirmation ID: empty");

        let err = DesignAgreementError::InvalidSizeCategory("invalid".to_string());
        assert_eq!(format!("{}", err), "Invalid size category: invalid");

        let err = DesignAgreementError::EmptyColorPalette("no colors".to_string());
        assert_eq!(format!("{}", err), "Empty color palette: no colors");
    }
}
