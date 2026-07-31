/// PreConsultationData represents artist preparation for an upcoming consultation.
///
/// It answers: **What has the artist prepared for consultation?**
///
/// PreConsultationData is one-way: artist can append prep_notes and data,
/// but cannot remove or modify past entries. This creates an immutable audit
/// trail of artist preparation.
///
/// The artist can mark ready_for_consultation=true only after:
/// - Customer has provided references
/// - Artist has reviewed them and added prep_notes
/// - All prep work is documented
#[derive(Debug, Clone)]
pub struct PreConsultationData {
    /// References the BookingAgreement this prep belongs to.
    booking_id: String,

    /// Images provided by customer (artist references, inspiration, placement ideas).
    /// Must have at least one reference to mark ready_for_consultation=true.
    /// Stored as image URLs or file paths.
    customer_references: Vec<String>,

    /// Health profile from customer (allergies, keloid tendency, sensitivities).
    /// Optional if customer has no known health issues.
    customer_health_history: Option<String>,

    /// Measurements or placement notes from customer
    /// (e.g., "3x4 inches", "inner bicep", "fits between shoulder and collarbone").
    /// Optional if not yet provided.
    customer_measurements: Option<String>,

    /// Artist's initial impressions after reviewing customer data.
    /// Optional if artist hasn't added thoughts yet.
    artist_baseline_thoughts: Option<String>,

    /// Artist's preparation notes (thoughts, sketches planned, technique notes).
    /// Append-only: can add new notes but never remove past ones.
    /// Each entry should be timestamped or ordered for audit trail.
    artist_prep_notes: Vec<String>,

    /// Has the artist reviewed all customer data and added prep work?
    /// Can only be true if:
    /// - customer_references is not empty
    /// - artist_prep_notes is not empty
    ready_for_consultation: bool,

    /// When was this PreConsultationData created? (ISO 8601 timestamp)
    created_at: String,

    /// When was ready_for_consultation set to true? (ISO 8601 timestamp, None if not ready)
    ready_at: Option<String>,
}

/// Error type for PreConsultationData operations.
#[derive(Debug, Clone)]
pub enum PreConsultationDataError {
    /// Booking ID is empty or invalid.
    InvalidBookingId(String),

    /// Trying to mark ready without customer references.
    NoCustomerReferences(String),

    /// Trying to mark ready without artist prep notes.
    NoArtistPrepNotes(String),

    /// Trying to mark ready when already marked ready.
    AlreadyReady(String),

    /// Cannot provide invalid data.
    InvalidData(String),
}

impl std::fmt::Display for PreConsultationDataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::NoCustomerReferences(msg) => write!(f, "No customer references: {}", msg),
            Self::NoArtistPrepNotes(msg) => write!(f, "No artist prep notes: {}", msg),
            Self::AlreadyReady(msg) => write!(f, "Already ready for consultation: {}", msg),
            Self::InvalidData(msg) => write!(f, "Invalid data: {}", msg),
        }
    }
}

impl std::error::Error for PreConsultationDataError {}

impl PreConsultationData {
    /// Create new PreConsultationData for a booking.
    ///
    /// Customer references are optional at creation, but required to mark ready.
    ///
    /// Returns Ok(PreConsultationData) if valid.
    /// Returns Err if booking_id is invalid.
    pub fn new(
        booking_id: String,
        customer_references: Vec<String>,
    ) -> Result<Self, PreConsultationDataError> {
        // Validate booking ID
        if booking_id.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        let created_at = current_timestamp();

        Ok(Self {
            booking_id,
            customer_references,
            customer_health_history: None,
            customer_measurements: None,
            artist_baseline_thoughts: None,
            artist_prep_notes: Vec::new(),
            ready_for_consultation: false,
            created_at,
            ready_at: None,
        })
    }

    /// Add customer references (images, inspiration).
    /// References are appended (never removed or modified).
    pub fn add_customer_reference(&mut self, reference: String) -> Result<(), PreConsultationDataError> {
        if reference.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidData(
                "Reference cannot be empty".to_string(),
            ));
        }

        self.customer_references.push(reference);
        Ok(())
    }

    /// Set customer health history (allergies, keloid tendency, etc.).
    /// Can only be set once (replaces if already set).
    pub fn set_customer_health_history(
        &mut self,
        health_history: String,
    ) -> Result<(), PreConsultationDataError> {
        if health_history.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidData(
                "Health history cannot be empty".to_string(),
            ));
        }

        self.customer_health_history = Some(health_history);
        Ok(())
    }

    /// Set customer measurements (size, placement details).
    /// Can only be set once (replaces if already set).
    pub fn set_customer_measurements(
        &mut self,
        measurements: String,
    ) -> Result<(), PreConsultationDataError> {
        if measurements.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidData(
                "Measurements cannot be empty".to_string(),
            ));
        }

        self.customer_measurements = Some(measurements);
        Ok(())
    }

    /// Set artist's baseline thoughts after reviewing customer data.
    /// Can only be set once (replaces if already set).
    pub fn set_artist_baseline_thoughts(
        &mut self,
        thoughts: String,
    ) -> Result<(), PreConsultationDataError> {
        if thoughts.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidData(
                "Baseline thoughts cannot be empty".to_string(),
            ));
        }

        self.artist_baseline_thoughts = Some(thoughts);
        Ok(())
    }

    /// Add artist prep notes (thoughts, sketches, technique notes).
    /// Prep notes are append-only (never removed, order preserved).
    /// This is the key evidence of artist preparation.
    pub fn add_artist_prep_note(&mut self, note: String) -> Result<(), PreConsultationDataError> {
        if note.trim().is_empty() {
            return Err(PreConsultationDataError::InvalidData(
                "Prep note cannot be empty".to_string(),
            ));
        }

        self.artist_prep_notes.push(note);
        Ok(())
    }

    /// Mark this PreConsultationData as ready for consultation.
    ///
    /// Artist must have:
    /// - Reviewed customer references (at least one provided)
    /// - Added prep notes (evidence of work)
    ///
    /// Cannot be called twice. Once ready, stays ready.
    pub fn mark_ready_for_consultation(&mut self) -> Result<(), PreConsultationDataError> {
        // Check: already ready?
        if self.ready_for_consultation {
            return Err(PreConsultationDataError::AlreadyReady(
                "Already marked ready for consultation".to_string(),
            ));
        }

        // Check: customer provided references?
        if self.customer_references.is_empty() {
            return Err(PreConsultationDataError::NoCustomerReferences(
                "Customer must provide at least one reference before marking ready".to_string(),
            ));
        }

        // Check: artist added prep notes?
        if self.artist_prep_notes.is_empty() {
            return Err(PreConsultationDataError::NoArtistPrepNotes(
                "Artist must add prep notes before marking ready".to_string(),
            ));
        }

        self.ready_for_consultation = true;
        self.ready_at = Some(current_timestamp());
        Ok(())
    }

    /// Get the booking ID (immutable read).
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get customer references (immutable read).
    pub fn customer_references(&self) -> &[String] {
        &self.customer_references
    }

    /// Get customer health history (immutable read).
    pub fn customer_health_history(&self) -> Option<&str> {
        self.customer_health_history.as_deref()
    }

    /// Get customer measurements (immutable read).
    pub fn customer_measurements(&self) -> Option<&str> {
        self.customer_measurements.as_deref()
    }

    /// Get artist baseline thoughts (immutable read).
    pub fn artist_baseline_thoughts(&self) -> Option<&str> {
        self.artist_baseline_thoughts.as_deref()
    }

    /// Get artist prep notes (immutable read).
    /// These are append-only; history is preserved.
    pub fn artist_prep_notes(&self) -> &[String] {
        &self.artist_prep_notes
    }

    /// Is this ready for consultation?
    pub fn is_ready_for_consultation(&self) -> bool {
        self.ready_for_consultation
    }

    /// When was ready_for_consultation set? None if not ready.
    pub fn ready_at(&self) -> Option<&str> {
        self.ready_at.as_deref()
    }

    /// Get creation timestamp (immutable read).
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

/// Helper: Get current timestamp in ISO 8601 format.
fn current_timestamp() -> String {
    // Placeholder; production should use chrono::Utc::now().to_rfc3339()
    format!("2026-07-30T{}Z", "12:00:00")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_pre_consultation_data() {
        let result = PreConsultationData::new(
            "booking_001".to_string(),
            vec!["https://example.com/ref1.jpg".to_string()],
        );

        assert!(result.is_ok());
        let pcd = result.unwrap();

        assert_eq!(pcd.booking_id(), "booking_001");
        assert_eq!(pcd.customer_references().len(), 1);
        assert!(!pcd.is_ready_for_consultation());
    }

    #[test]
    fn test_invalid_booking_id() {
        let result = PreConsultationData::new(
            "".to_string(), // Invalid: empty
            vec!["https://example.com/ref1.jpg".to_string()],
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_add_customer_reference() {
        let mut pcd = PreConsultationData::new(
            "booking_001".to_string(),
            vec!["https://example.com/ref1.jpg".to_string()],
        )
        .unwrap();

        assert_eq!(pcd.customer_references().len(), 1);

        // Add another reference
        let result = pcd.add_customer_reference("https://example.com/ref2.jpg".to_string());
        assert!(result.is_ok());
        assert_eq!(pcd.customer_references().len(), 2);
    }

    #[test]
    fn test_cannot_add_empty_reference() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        let result = pcd.add_customer_reference("".to_string());
        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::InvalidData(_) => (),
            e => panic!("Expected InvalidData, got {:?}", e),
        }
    }

    #[test]
    fn test_set_customer_health_history() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        assert!(pcd.customer_health_history().is_none());

        let result = pcd.set_customer_health_history("Allergic to nickel, prone to keloids".to_string());
        assert!(result.is_ok());
        assert_eq!(
            pcd.customer_health_history(),
            Some("Allergic to nickel, prone to keloids")
        );
    }

    #[test]
    fn test_set_customer_measurements() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        assert!(pcd.customer_measurements().is_none());

        let result = pcd.set_customer_measurements("3x4 inches, inner forearm, horizontal".to_string());
        assert!(result.is_ok());
        assert_eq!(
            pcd.customer_measurements(),
            Some("3x4 inches, inner forearm, horizontal")
        );
    }

    #[test]
    fn test_set_artist_baseline_thoughts() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        assert!(pcd.artist_baseline_thoughts().is_none());

        let result = pcd.set_artist_baseline_thoughts(
            "Customer has good placement for detail work. Skin looks healthy from photo.".to_string(),
        );
        assert!(result.is_ok());
        assert_eq!(
            pcd.artist_baseline_thoughts(),
            Some("Customer has good placement for detail work. Skin looks healthy from photo.")
        );
    }

    #[test]
    fn test_add_artist_prep_note() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        assert_eq!(pcd.artist_prep_notes().len(), 0);

        let result = pcd.add_artist_prep_note("Sketch concept 1: geometric mandala".to_string());
        assert!(result.is_ok());
        assert_eq!(pcd.artist_prep_notes().len(), 1);
        assert_eq!(pcd.artist_prep_notes()[0], "Sketch concept 1: geometric mandala");
    }

    #[test]
    fn test_multiple_prep_notes() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        pcd.add_artist_prep_note("Sketch 1: geometric".to_string()).ok();
        pcd.add_artist_prep_note("Sketch 2: flowing lines".to_string()).ok();
        pcd.add_artist_prep_note("Decision: going with flowing lines, looks best on forearm".to_string())
            .ok();

        assert_eq!(pcd.artist_prep_notes().len(), 3);
        assert_eq!(pcd.artist_prep_notes()[0], "Sketch 1: geometric");
        assert_eq!(pcd.artist_prep_notes()[1], "Sketch 2: flowing lines");
        assert_eq!(pcd.artist_prep_notes()[2], "Decision: going with flowing lines, looks best on forearm");
    }

    #[test]
    fn test_cannot_add_empty_prep_note() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        let result = pcd.add_artist_prep_note("".to_string());
        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::InvalidData(_) => (),
            e => panic!("Expected InvalidData, got {:?}", e),
        }
    }

    #[test]
    fn test_mark_ready_with_references_and_notes() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        pcd.add_artist_prep_note("Reviewed references, plan is solid".to_string()).ok();

        assert!(!pcd.is_ready_for_consultation());

        let result = pcd.mark_ready_for_consultation();
        assert!(result.is_ok());
        assert!(pcd.is_ready_for_consultation());
        assert!(pcd.ready_at().is_some());
    }

    #[test]
    fn test_cannot_mark_ready_without_references() {
        let mut pcd = PreConsultationData::new("booking_001".to_string(), vec![]).unwrap(); // No references

        pcd.add_artist_prep_note("Waiting for references".to_string()).ok();

        let result = pcd.mark_ready_for_consultation();
        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::NoCustomerReferences(_) => (),
            e => panic!("Expected NoCustomerReferences, got {:?}", e),
        }
    }

    #[test]
    fn test_cannot_mark_ready_without_prep_notes() {
        let pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        let mut pcd = pcd;
        // Don't add any prep notes

        let result = pcd.mark_ready_for_consultation();
        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::NoArtistPrepNotes(_) => (),
            e => panic!("Expected NoArtistPrepNotes, got {:?}", e),
        }
    }

    #[test]
    fn test_cannot_mark_ready_twice() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        pcd.add_artist_prep_note("Ready to go".to_string()).ok();

        // First mark_ready succeeds
        assert!(pcd.mark_ready_for_consultation().is_ok());

        // Second mark_ready fails
        let result = pcd.mark_ready_for_consultation();
        assert!(result.is_err());
        match result.unwrap_err() {
            PreConsultationDataError::AlreadyReady(_) => (),
            e => panic!("Expected AlreadyReady, got {:?}", e),
        }
    }

    #[test]
    fn test_prep_notes_are_append_only() {
        let mut pcd =
            PreConsultationData::new("booking_001".to_string(), vec!["ref1.jpg".to_string()]).unwrap();

        pcd.add_artist_prep_note("Sketch 1".to_string()).ok();
        pcd.add_artist_prep_note("Sketch 2".to_string()).ok();

        let notes_before = pcd.artist_prep_notes().to_vec();

        pcd.add_artist_prep_note("Sketch 3".to_string()).ok();

        let notes_after = pcd.artist_prep_notes();

        // Original notes still there (immutable)
        assert_eq!(notes_after[0], notes_before[0]);
        assert_eq!(notes_after[1], notes_before[1]);

        // New note appended
        assert_eq!(notes_after[2], "Sketch 3");
        assert_eq!(notes_after.len(), 3);
    }

    #[test]
    fn test_full_workflow() {
        // Step 1: Create PreConsultationData with initial reference
        let mut pcd = PreConsultationData::new(
            "booking_001".to_string(),
            vec!["https://example.com/inspiration.jpg".to_string()],
        )
        .unwrap();

        assert_eq!(pcd.customer_references().len(), 1);
        assert!(!pcd.is_ready_for_consultation());

        // Step 2: Customer adds more data
        pcd.add_customer_reference("https://example.com/placement_ref.jpg".to_string()).ok();
        pcd.set_customer_health_history("No known allergies".to_string()).ok();
        pcd.set_customer_measurements("2x3 inches, inner bicep".to_string()).ok();

        // Step 3: Artist reviews and adds thoughts
        pcd.set_artist_baseline_thoughts("Good placement, will work well with skin tone".to_string()).ok();

        // Step 4: Artist does prep work (append-only)
        pcd.add_artist_prep_note("Created initial sketch".to_string()).ok();
        pcd.add_artist_prep_note("Adjusted for anatomical considerations".to_string()).ok();
        pcd.add_artist_prep_note("Ready to present at consultation".to_string()).ok();

        // Step 5: Verify data before marking ready
        assert_eq!(pcd.customer_references().len(), 2);
        assert_eq!(pcd.artist_prep_notes().len(), 3);
        assert!(pcd.customer_health_history().is_some());
        assert!(pcd.customer_measurements().is_some());

        // Step 6: Mark ready for consultation
        assert!(pcd.mark_ready_for_consultation().is_ok());
        assert!(pcd.is_ready_for_consultation());
        assert!(pcd.ready_at().is_some());
    }

    #[test]
    fn test_immutable_reads() {
        let mut pcd = PreConsultationData::new(
            "booking_001".to_string(),
            vec!["ref1.jpg".to_string(), "ref2.jpg".to_string()],
        )
        .unwrap();

        pcd.set_customer_health_history("Allergies documented".to_string()).ok();
        pcd.add_artist_prep_note("Note 1".to_string()).ok();
        pcd.add_artist_prep_note("Note 2".to_string()).ok();

        // All reads should be consistent
        let refs1 = pcd.customer_references();
        let refs2 = pcd.customer_references();
        assert_eq!(refs1.len(), refs2.len());

        let notes1 = pcd.artist_prep_notes();
        let notes2 = pcd.artist_prep_notes();
        assert_eq!(notes1.len(), notes2.len());

        assert_eq!(pcd.customer_health_history(), Some("Allergies documented"));
        assert_eq!(pcd.booking_id(), "booking_001");
    }
}
