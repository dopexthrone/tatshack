use crate::design_space::DesignSpace;

/// ApprovedDesign represents the customer's final choice from DesignSpace.
///
/// It answers: **Which design did the customer choose?**
///
/// ApprovedDesign is immutable once locked. It records:
/// - Which design was selected
/// - When the selection happened
/// - Why the customer chose it (optional notes)
/// - Audit trail (locked timestamp and state)
///
/// Once locked, ApprovedDesign cannot be changed. This ensures a clear,
/// auditable record of the customer's choice.
#[derive(Debug, Clone)]
pub struct ApprovedDesign {
    /// Unique identifier for this ApprovedDesign.
    id: String,

    /// Which Design from DesignSpace was selected?
    design_id: String,

    /// Which DesignSpace did this design come from?
    design_space_id: String,

    /// Identifies the customer who made the selection.
    customer_id: String,

    /// When was this design approved? (ISO 8601 timestamp)
    selected_at: String,

    /// Why did the customer choose this design?
    /// Optional: customer can provide rationale or be silent.
    notes: String,

    /// Is this choice locked and immutable?
    /// Once locked=true, no mutations are allowed.
    locked: bool,

    /// When was this ApprovedDesign locked? (ISO 8601 timestamp, None if not locked)
    locked_at: Option<String>,
}

/// Error type for ApprovedDesign operations.
#[derive(Debug, Clone)]
pub enum ApprovedDesignError {
    /// Trying to mutate a locked ApprovedDesign.
    AlreadyLocked(String),

    /// Design ID doesn't exist in the referenced DesignSpace.
    InvalidDesignId(String),

    /// Customer ID is invalid or missing.
    InvalidCustomerId(String),

    /// DesignSpace ID is invalid.
    InvalidDesignSpaceId(String),

    /// Trying to lock an already-locked design.
    AlreadyLockedError,
}

impl std::fmt::Display for ApprovedDesignError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyLocked(msg) => write!(f, "Cannot mutate locked ApprovedDesign: {}", msg),
            Self::InvalidDesignId(id) => write!(f, "Invalid design ID: {}", id),
            Self::InvalidCustomerId(id) => write!(f, "Invalid customer ID: {}", id),
            Self::InvalidDesignSpaceId(id) => write!(f, "Invalid design space ID: {}", id),
            Self::AlreadyLockedError => write!(f, "This ApprovedDesign is already locked"),
        }
    }
}

impl std::error::Error for ApprovedDesignError {}

impl ApprovedDesign {
    /// Create a new ApprovedDesign by selecting a design from DesignSpace.
    ///
    /// This constructor validates that:
    /// - design_id exists in the DesignSpace
    /// - customer_id is not empty
    /// - design_space_id is not empty
    ///
    /// Returns Ok(ApprovedDesign) if valid.
    /// Returns Err if any validation fails.
    ///
    /// The new ApprovedDesign is NOT locked by default. Call lock() to immutabilize it.
    pub fn new(
        approved_design_id: String,
        design_id: String,
        design_space: &DesignSpace,
        customer_id: String,
        notes: String,
    ) -> Result<Self, ApprovedDesignError> {
        // Validate inputs
        if customer_id.trim().is_empty() {
            return Err(ApprovedDesignError::InvalidCustomerId(
                "Customer ID cannot be empty".to_string(),
            ));
        }

        if design_space.id.trim().is_empty() {
            return Err(ApprovedDesignError::InvalidDesignSpaceId(
                "DesignSpace ID cannot be empty".to_string(),
            ));
        }

        // Validate that design_id exists in DesignSpace
        if design_space.get_design(&design_id).is_none() {
            return Err(ApprovedDesignError::InvalidDesignId(format!(
                "Design '{}' not found in DesignSpace",
                design_id
            )));
        }

        // Get current timestamp (ISO 8601)
        let selected_at = current_timestamp();

        Ok(Self {
            id: approved_design_id,
            design_id,
            design_space_id: design_space.id.clone(),
            customer_id,
            selected_at,
            notes,
            locked: false,
            locked_at: None,
        })
    }

    /// Lock this ApprovedDesign, making it immutable.
    ///
    /// Once locked, no mutations are allowed. This is the final step in
    /// the design selection process.
    ///
    /// Returns Ok(()) if lock succeeds.
    /// Returns Err if already locked.
    pub fn lock(&mut self) -> Result<(), ApprovedDesignError> {
        if self.locked {
            return Err(ApprovedDesignError::AlreadyLockedError);
        }

        self.locked = true;
        self.locked_at = Some(current_timestamp());
        Ok(())
    }

    /// Check if this ApprovedDesign is locked.
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Get the design ID (immutable read).
    pub fn design_id(&self) -> &str {
        &self.design_id
    }

    /// Get the DesignSpace ID (immutable read).
    pub fn design_space_id(&self) -> &str {
        &self.design_space_id
    }

    /// Get the customer ID (immutable read).
    pub fn customer_id(&self) -> &str {
        &self.customer_id
    }

    /// Get the selection timestamp (immutable read).
    pub fn selected_at(&self) -> &str {
        &self.selected_at
    }

    /// Get the notes (immutable read).
    pub fn notes(&self) -> &str {
        &self.notes
    }

    /// Get the lock timestamp if locked, None otherwise.
    pub fn locked_at(&self) -> Option<&str> {
        self.locked_at.as_deref()
    }

    /// Get the unique identifier for this ApprovedDesign.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Retrieve the approved Design from a DesignSpace.
    /// This ensures the design exists in the DesignSpace it came from.
    pub fn get_design<'a>(&self, design_space: &'a DesignSpace) -> Option<&'a crate::design_space::Design> {
        // Validate that this ApprovedDesign references the correct DesignSpace
        if design_space.id != self.design_space_id {
            return None;
        }

        // Retrieve the design
        design_space.get_design(&self.design_id)
    }
}

/// Helper: Get current timestamp in ISO 8601 format.
/// For testing purposes, this returns a fixed format. In production,
/// this would call a real clock.
fn current_timestamp() -> String {
    // In a real application, this would use chrono or similar.
    // For now, return a simple timestamp format.
    // Production should use: chrono::Utc::now().to_rfc3339()
    format!("2026-07-30T{}Z", "12:00:00") // Placeholder
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProblemSpace, ConstraintGraph, DesignSpace};

    // Helper to create DesignSpace for testing
    fn create_test_design_space() -> DesignSpace {
        let ps = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "forearm".to_string(),
            "fair skin".to_string(),
            50000, // $500
            12,    // 12 weeks
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();
        DesignSpace::generate(&cg, "space_test".to_string()).unwrap()
    }

    #[test]
    fn test_create_approved_design() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let result = ApprovedDesign::new(
            "approved_001".to_string(),
            first_design_id,
            &ds,
            "customer_001".to_string(),
            "I love the geometric style and the size fits my forearm perfectly.".to_string(),
        );

        assert!(result.is_ok());
        let ad = result.unwrap();

        assert_eq!(ad.design_id(), ds.designs[0].id);
        assert_eq!(ad.design_space_id(), &ds.id);
        assert_eq!(ad.customer_id(), "customer_001");
        assert!(!ad.is_locked());
        assert!(ad.selected_at().len() > 0);
        assert_eq!(
            ad.notes(),
            "I love the geometric style and the size fits my forearm perfectly."
        );
    }

    #[test]
    fn test_invalid_design_id() {
        let ds = create_test_design_space();

        let result = ApprovedDesign::new(
            "approved_002".to_string(),
            "nonexistent_design".to_string(),
            &ds,
            "customer_001".to_string(),
            "Notes".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ApprovedDesignError::InvalidDesignId(_) => (),
            e => panic!("Expected InvalidDesignId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_customer_id() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let result = ApprovedDesign::new(
            "approved_003".to_string(),
            first_design_id,
            &ds,
            "".to_string(), // Invalid: empty
            "Notes".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            ApprovedDesignError::InvalidCustomerId(_) => (),
            e => panic!("Expected InvalidCustomerId, got {:?}", e),
        }
    }

    #[test]
    fn test_lock_approved_design() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let mut ad = ApprovedDesign::new(
            "approved_004".to_string(),
            first_design_id,
            &ds,
            "customer_001".to_string(),
            "Notes".to_string(),
        )
        .unwrap();

        assert!(!ad.is_locked());

        // Lock it
        let lock_result = ad.lock();
        assert!(lock_result.is_ok());
        assert!(ad.is_locked());
        assert!(ad.locked_at().is_some());
    }

    #[test]
    fn test_cannot_lock_twice() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let mut ad = ApprovedDesign::new(
            "approved_005".to_string(),
            first_design_id,
            &ds,
            "customer_001".to_string(),
            "Notes".to_string(),
        )
        .unwrap();

        // First lock succeeds
        assert!(ad.lock().is_ok());

        // Second lock fails
        let lock_again = ad.lock();
        assert!(lock_again.is_err());
        match lock_again.unwrap_err() {
            ApprovedDesignError::AlreadyLockedError => (),
            e => panic!("Expected AlreadyLockedError, got {:?}", e),
        }
    }

    #[test]
    fn test_get_design_from_design_space() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let ad = ApprovedDesign::new(
            "approved_006".to_string(),
            first_design_id.clone(),
            &ds,
            "customer_001".to_string(),
            "Notes".to_string(),
        )
        .unwrap();

        // Should retrieve the design
        let design = ad.get_design(&ds);
        assert!(design.is_some());

        let design = design.unwrap();
        assert_eq!(design.id, first_design_id);
        assert_eq!(design.hard_constraints_satisfied, true);
    }

    #[test]
    fn test_get_design_wrong_design_space() {
        let ps1 = ProblemSpace::new(
            "customer_001".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "forearm".to_string(),
            "fair skin".to_string(),
            50000,
            12,
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let ps2 = ProblemSpace::new(
            "customer_002".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "forearm".to_string(),
            "fair skin".to_string(),
            50000,
            12,
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let cg1 = ConstraintGraph::derive(&ps1).unwrap();
        let cg2 = ConstraintGraph::derive(&ps2).unwrap();

        let ds1 = DesignSpace::generate(&cg1, "space_001".to_string()).unwrap();
        let ds2 = DesignSpace::generate(&cg2, "space_002".to_string()).unwrap();

        let first_design_id = ds1.designs[0].id.clone();

        let ad = ApprovedDesign::new(
            "approved_007".to_string(),
            first_design_id,
            &ds1,
            "customer_001".to_string(),
            "Notes".to_string(),
        )
        .unwrap();

        // Try to get design from different DesignSpace (should fail)
        let design = ad.get_design(&ds2);
        assert!(design.is_none());
    }

    #[test]
    fn test_optional_notes() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        // Create with empty notes
        let ad = ApprovedDesign::new(
            "approved_008".to_string(),
            first_design_id,
            &ds,
            "customer_001".to_string(),
            "".to_string(), // Empty notes
        )
        .unwrap();

        assert_eq!(ad.notes(), "");
    }

    #[test]
    fn test_approved_design_immutable_fields() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        let ad = ApprovedDesign::new(
            "approved_009".to_string(),
            first_design_id.clone(),
            &ds,
            "customer_001".to_string(),
            "My notes".to_string(),
        )
        .unwrap();

        // All getter methods should return consistent values
        assert_eq!(ad.design_id(), &first_design_id);
        assert_eq!(ad.design_space_id(), &ds.id);
        assert_eq!(ad.customer_id(), "customer_001");
        assert_eq!(ad.notes(), "My notes");

        // selected_at should be set
        let timestamp = ad.selected_at();
        assert!(!timestamp.is_empty());

        // locked_at should be None before locking
        assert!(ad.locked_at().is_none());
    }

    #[test]
    fn test_full_workflow() {
        let ds = create_test_design_space();
        let first_design_id = ds.designs[0].id.clone();

        // Step 1: Create ApprovedDesign (customer makes choice)
        let mut ad = ApprovedDesign::new(
            "approved_010".to_string(),
            first_design_id.clone(),
            &ds,
            "customer_001".to_string(),
            "This design speaks to me. I love the geometric complexity.".to_string(),
        )
        .unwrap();

        assert!(!ad.is_locked());

        // Step 2: Retrieve and verify the design
        let design = ad.get_design(&ds).unwrap();
        assert_eq!(design.id, first_design_id);
        assert!(design.hard_constraints_satisfied);
        assert!(design.feasibility_score > 0.0);

        // Step 3: Lock the choice
        assert!(ad.lock().is_ok());
        assert!(ad.is_locked());
        assert!(ad.locked_at().is_some());

        // Step 4: Verify it's still retrievable after locking
        let design_after_lock = ad.get_design(&ds).unwrap();
        assert_eq!(design_after_lock.id, first_design_id);
    }

    #[test]
    fn test_multiple_approved_designs_from_same_space() {
        let ds = create_test_design_space();

        // Customer could theoretically create multiple ApprovedDesigns
        // (though in practice they'd only select one)
        let mut ad1 = ApprovedDesign::new(
            "approved_011".to_string(),
            ds.designs[0].id.clone(),
            &ds,
            "customer_001".to_string(),
            "Choice 1".to_string(),
        )
        .unwrap();

        let ad2 = ApprovedDesign::new(
            "approved_012".to_string(),
            ds.designs[1].id.clone(),
            &ds,
            "customer_001".to_string(),
            "Choice 2".to_string(),
        )
        .unwrap();

        // Lock first choice
        assert!(ad1.lock().is_ok());

        // Both should work independently
        assert!(ad1.is_locked());
        assert!(!ad2.is_locked());

        assert_eq!(ad1.design_id(), &ds.designs[0].id);
        assert_eq!(ad2.design_id(), &ds.designs[1].id);
    }
}
