/// DepositLifecycle: immutable state machine for deposit lifecycle tracking.
///
/// It answers: **How does a deposit move through its lifecycle from Active to terminal state?**
///
/// DepositLifecycle tracks deposit state transitions with an immutable append-only
/// audit trail. Each transition is recorded with reason and timestamp for auditability.
///
/// States:
/// - Active: Initial state, deposit received
/// - Held: Deposit held pending session/refund decision
/// - Applied: Deposit applied to booking (terminal)
/// - Refunded: Deposit refunded to customer (terminal)
/// - Forfeited: Deposit forfeited (terminal)
/// - RolledOver: Deposit rolled to new session (loops back to Held)
///
/// Terminal states (no transitions from): Applied, Refunded, Forfeited
use std::fmt;

/// Unique deposit identifier.
pub type DepositId = String;

/// Unique booking identifier.
pub type BookingId = String;

/// Deposit state enum (private to enforce state transitions through public methods).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DepositState {
    /// Deposit just received, no action yet.
    Active,
    /// Deposit held pending outcome.
    Held,
    /// Deposit applied to session.
    Applied,
    /// Deposit refunded to customer.
    Refunded,
    /// Deposit forfeited.
    Forfeited,
    /// Deposit rolled over to new session (temporary, returns to Held).
    RolledOver,
}

impl fmt::Display for DepositState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "Active"),
            Self::Held => write!(f, "Held"),
            Self::Applied => write!(f, "Applied"),
            Self::Refunded => write!(f, "Refunded"),
            Self::Forfeited => write!(f, "Forfeited"),
            Self::RolledOver => write!(f, "RolledOver"),
        }
    }
}

/// A single state transition record in the audit trail.
#[derive(Debug, Clone)]
pub struct DepositStateTransition {
    /// State we transitioned from.
    pub from_state: String,
    /// State we transitioned to.
    pub to_state: String,
    /// Why did this transition occur?
    pub reason: String,
    /// When did this transition occur (ISO 8601 timestamp)?
    pub timestamp: String,
    /// Who or what triggered this transition?
    pub triggered_by: String,
}

/// Error type for DepositLifecycle operations.
#[derive(Debug, Clone)]
pub enum DepositLifecycleError {
    /// Deposit ID is empty.
    InvalidDepositId(String),
    /// Booking ID is empty.
    InvalidBookingId(String),
    /// Amount in cents is zero or invalid.
    InvalidAmount(String),
}

impl fmt::Display for DepositLifecycleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDepositId(msg) => write!(f, "Invalid deposit ID: {}", msg),
            Self::InvalidBookingId(msg) => write!(f, "Invalid booking ID: {}", msg),
            Self::InvalidAmount(msg) => write!(f, "Invalid amount: {}", msg),
        }
    }
}

impl std::error::Error for DepositLifecycleError {}

/// Error type for state transitions.
#[derive(Debug, Clone)]
pub enum TransitionError {
    /// Target state is not reachable from current state.
    InvalidTransition(String),
    /// Reason for transition was not provided.
    MissingReason,
    /// This is a terminal state; no transitions allowed.
    AlreadyTerminal(String),
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTransition(msg) => write!(f, "Invalid transition: {}", msg),
            Self::MissingReason => write!(f, "Reason for transition is required"),
            Self::AlreadyTerminal(msg) => write!(f, "Already in terminal state: {}", msg),
        }
    }
}

impl std::error::Error for TransitionError {}

/// DepositLifecycle: immutable state machine for deposit lifecycle.
#[derive(Debug, Clone)]
pub struct DepositLifecycle {
    /// Unique deposit identifier.
    id: DepositId,
    /// Booking this deposit belongs to.
    booking_id: BookingId,
    /// Deposit amount in cents (must be > 0).
    amount_cents: u32,
    /// Current state (private to enforce transitions via public methods).
    state: DepositState,
    /// Immutable append-only audit trail.
    state_history: Vec<DepositStateTransition>,
}

impl DepositLifecycle {
    /// Create a new DepositLifecycle in Active state.
    ///
    /// Validates:
    /// - deposit_id is not empty
    /// - booking_id is not empty
    /// - amount_cents > 0
    ///
    /// Returns Ok(DepositLifecycle) if valid.
    /// Returns Err if any validation fails.
    ///
    /// The new DepositLifecycle starts in Active state with empty history.
    pub fn new(
        deposit_id: DepositId,
        booking_id: BookingId,
        amount_cents: u32,
    ) -> Result<Self, DepositLifecycleError> {
        // Validate deposit ID
        if deposit_id.trim().is_empty() {
            return Err(DepositLifecycleError::InvalidDepositId(
                "Deposit ID cannot be empty".to_string(),
            ));
        }

        // Validate booking ID
        if booking_id.trim().is_empty() {
            return Err(DepositLifecycleError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate amount
        if amount_cents == 0 {
            return Err(DepositLifecycleError::InvalidAmount(
                "Deposit amount must be > 0 cents".to_string(),
            ));
        }

        Ok(Self {
            id: deposit_id,
            booking_id,
            amount_cents,
            state: DepositState::Active,
            state_history: Vec::new(),
        })
    }

    /// Get the deposit ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the booking ID.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get the deposit amount in cents.
    pub fn amount_cents(&self) -> u32 {
        self.amount_cents
    }

    /// Get the current state as a string representation.
    pub fn current_state(&self) -> String {
        self.state.to_string()
    }

    /// Get the reason for the current state (if any transition has occurred).
    pub fn current_state_reason(&self) -> Option<String> {
        self.state_history.last().map(|t| t.reason.clone())
    }

    /// Get the audit trail (immutable view of all transitions).
    pub fn audit_trail(&self) -> Vec<&DepositStateTransition> {
        self.state_history.iter().collect()
    }

    /// Get list of allowed next states from current state.
    pub fn allowed_transitions(&self) -> Vec<String> {
        match self.state {
            DepositState::Active => vec![
                "Held".to_string(),
                "Refunded".to_string(),
                "Forfeited".to_string(),
            ],
            DepositState::Held => vec![
                "Applied".to_string(),
                "Refunded".to_string(),
                "Forfeited".to_string(),
                "RolledOver".to_string(),
            ],
            DepositState::RolledOver => vec!["Held".to_string()],
            DepositState::Applied | DepositState::Refunded | DepositState::Forfeited => {
                vec![]
            }
        }
    }

    /// Check if transition to target state is allowed.
    pub fn can_transition_to(&self, target: &str) -> bool {
        self.allowed_transitions()
            .iter()
            .any(|s| s == target)
    }

    /// Transition to a new state with reason and trigger information.
    ///
    /// Validates:
    /// - Target state is reachable from current state
    /// - Reason is not empty
    /// - Current state is not terminal
    ///
    /// On success, appends a DepositStateTransition to the audit trail.
    /// On failure, audit trail remains unchanged.
    pub fn transition_to(
        &mut self,
        target_state: &str,
        reason: &str,
        triggered_by: &str,
    ) -> Result<(), TransitionError> {
        // Check if already in terminal state
        if matches!(
            self.state,
            DepositState::Applied | DepositState::Refunded | DepositState::Forfeited
        ) {
            return Err(TransitionError::AlreadyTerminal(self.state.to_string()));
        }

        // Check if reason is provided
        if reason.trim().is_empty() {
            return Err(TransitionError::MissingReason);
        }

        // Check if transition is valid
        if !self.can_transition_to(target_state) {
            return Err(TransitionError::InvalidTransition(format!(
                "Cannot transition from {} to {}",
                self.state, target_state
            )));
        }

        // Parse the target state
        let new_state = match target_state {
            "Active" => DepositState::Active,
            "Held" => DepositState::Held,
            "Applied" => DepositState::Applied,
            "Refunded" => DepositState::Refunded,
            "Forfeited" => DepositState::Forfeited,
            "RolledOver" => DepositState::RolledOver,
            _ => {
                return Err(TransitionError::InvalidTransition(format!(
                    "Unknown state: {}",
                    target_state
                )))
            }
        };

        // Record the transition
        let old_state = self.state.to_string();
        self.state_history.push(DepositStateTransition {
            from_state: old_state,
            to_state: new_state.to_string(),
            reason: reason.to_string(),
            timestamp: current_timestamp(),
            triggered_by: triggered_by.to_string(),
        });

        // Update state
        self.state = new_state;

        Ok(())
    }
}

/// Generate a current ISO 8601 timestamp.
/// In production, this would use actual time; for tests, it's a placeholder.
fn current_timestamp() -> String {
    // Placeholder for testing; in production would use time crate or chrono.
    "2026-07-31T00:00:00Z".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============ Constructor Tests ============

    #[test]
    fn test_new_valid_deposit() {
        let result = DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000);
        assert!(result.is_ok());

        let deposit = result.unwrap();
        assert_eq!(deposit.id(), "dep_123");
        assert_eq!(deposit.booking_id(), "book_456");
        assert_eq!(deposit.amount_cents(), 50000);
        assert_eq!(deposit.current_state(), "Active");
        assert!(deposit.current_state_reason().is_none());
    }

    #[test]
    fn test_new_empty_deposit_id() {
        let result = DepositLifecycle::new("".to_string(), "book_456".to_string(), 50000);
        assert!(result.is_err());
        match result.unwrap_err() {
            DepositLifecycleError::InvalidDepositId(_) => (),
            _ => panic!("Expected InvalidDepositId error"),
        }
    }

    #[test]
    fn test_new_empty_booking_id() {
        let result = DepositLifecycle::new("dep_123".to_string(), "".to_string(), 50000);
        assert!(result.is_err());
        match result.unwrap_err() {
            DepositLifecycleError::InvalidBookingId(_) => (),
            _ => panic!("Expected InvalidBookingId error"),
        }
    }

    #[test]
    fn test_new_zero_amount() {
        let result = DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 0);
        assert!(result.is_err());
        match result.unwrap_err() {
            DepositLifecycleError::InvalidAmount(_) => (),
            _ => panic!("Expected InvalidAmount error"),
        }
    }

    // ============ Valid Transition Tests ============

    #[test]
    fn test_transition_active_to_held() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Held", "Customer confirmed", "system");
        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Held");
        assert_eq!(deposit.current_state_reason(), Some("Customer confirmed".to_string()));
    }

    #[test]
    fn test_transition_active_to_refunded() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Refunded", "Customer requested refund", "customer");
        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Refunded");
    }

    #[test]
    fn test_transition_active_to_forfeited() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Forfeited", "No-show", "system");
        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Forfeited");
    }

    #[test]
    fn test_transition_held_to_applied() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Session confirmed", "system").unwrap();
        let result = deposit.transition_to("Applied", "Session completed", "system");

        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Applied");
    }

    #[test]
    fn test_transition_held_to_refunded() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        let result = deposit.transition_to("Refunded", "Cancellation refund", "system");

        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Refunded");
    }

    #[test]
    fn test_transition_held_to_forfeited() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        let result = deposit.transition_to("Forfeited", "No-show forfeit", "system");

        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Forfeited");
    }

    #[test]
    fn test_transition_held_to_rolled_over() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        let result = deposit.transition_to("RolledOver", "Rescheduled session", "system");

        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "RolledOver");
    }

    #[test]
    fn test_transition_rolled_over_to_held() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        deposit.transition_to("RolledOver", "Rescheduled", "system").unwrap();
        let result = deposit.transition_to("Held", "New session created", "system");

        assert!(result.is_ok());
        assert_eq!(deposit.current_state(), "Held");
    }

    // ============ Invalid Transition Tests (Terminal States) ============

    #[test]
    fn test_transition_applied_terminal() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        deposit.transition_to("Applied", "Session completed", "system").unwrap();

        let result = deposit.transition_to("Refunded", "Invalid", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::AlreadyTerminal(_) => (),
            _ => panic!("Expected AlreadyTerminal error"),
        }
    }

    #[test]
    fn test_transition_refunded_terminal() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Refunded", "Customer refund", "system").unwrap();

        let result = deposit.transition_to("Held", "Invalid", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::AlreadyTerminal(_) => (),
            _ => panic!("Expected AlreadyTerminal error"),
        }
    }

    #[test]
    fn test_transition_forfeited_terminal() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Forfeited", "No-show", "system").unwrap();

        let result = deposit.transition_to("Applied", "Invalid", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::AlreadyTerminal(_) => (),
            _ => panic!("Expected AlreadyTerminal error"),
        }
    }

    // ============ Invalid Transition Tests (Wrong Path) ============

    #[test]
    fn test_transition_active_to_applied_invalid() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Applied", "Invalid", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::InvalidTransition(_) => (),
            _ => panic!("Expected InvalidTransition error"),
        }
    }

    #[test]
    fn test_transition_active_to_rolled_over_invalid() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("RolledOver", "Invalid", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::InvalidTransition(_) => (),
            _ => panic!("Expected InvalidTransition error"),
        }
    }

    // ============ Missing Reason Tests ============

    #[test]
    fn test_transition_missing_reason() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Held", "", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::MissingReason => (),
            _ => panic!("Expected MissingReason error"),
        }
    }

    #[test]
    fn test_transition_whitespace_reason() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let result = deposit.transition_to("Held", "   ", "system");
        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::MissingReason => (),
            _ => panic!("Expected MissingReason error"),
        }
    }

    // ============ Audit Trail Tests ============

    #[test]
    fn test_audit_trail_preserved() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "First transition", "system").unwrap();
        deposit.transition_to("Applied", "Second transition", "system").unwrap();

        let trail = deposit.audit_trail();
        assert_eq!(trail.len(), 2);
        assert_eq!(trail[0].from_state, "Active");
        assert_eq!(trail[0].to_state, "Held");
        assert_eq!(trail[0].reason, "First transition");
        assert_eq!(trail[1].from_state, "Held");
        assert_eq!(trail[1].to_state, "Applied");
        assert_eq!(trail[1].reason, "Second transition");
    }

    #[test]
    fn test_audit_trail_unchanged_on_error() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Valid transition", "system").unwrap();
        let trail_len = deposit.audit_trail().len();

        // Try invalid transition
        let _result = deposit.transition_to("Held", "Invalid", "system");

        // Audit trail should be unchanged
        assert_eq!(deposit.audit_trail().len(), trail_len);
    }

    #[test]
    fn test_audit_trail_full_lifecycle() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Customer confirmed", "system").unwrap();
        deposit.transition_to("RolledOver", "Rescheduled", "system").unwrap();
        deposit.transition_to("Held", "New session", "system").unwrap();
        deposit.transition_to("Applied", "Session completed", "system").unwrap();

        let trail = deposit.audit_trail();
        assert_eq!(trail.len(), 4);
        assert_eq!(trail[0].from_state, "Active");
        assert_eq!(trail[3].to_state, "Applied");
    }

    // ============ Allowed Transitions Tests ============

    #[test]
    fn test_allowed_transitions_active() {
        let deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        let allowed = deposit.allowed_transitions();
        assert_eq!(allowed.len(), 3);
        assert!(allowed.contains(&"Held".to_string()));
        assert!(allowed.contains(&"Refunded".to_string()));
        assert!(allowed.contains(&"Forfeited".to_string()));
    }

    #[test]
    fn test_allowed_transitions_held() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();

        let allowed = deposit.allowed_transitions();
        assert_eq!(allowed.len(), 4);
        assert!(allowed.contains(&"Applied".to_string()));
        assert!(allowed.contains(&"Refunded".to_string()));
        assert!(allowed.contains(&"Forfeited".to_string()));
        assert!(allowed.contains(&"RolledOver".to_string()));
    }

    #[test]
    fn test_allowed_transitions_rolled_over() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        deposit.transition_to("RolledOver", "Rescheduled", "system").unwrap();

        let allowed = deposit.allowed_transitions();
        assert_eq!(allowed.len(), 1);
        assert!(allowed.contains(&"Held".to_string()));
    }

    #[test]
    fn test_allowed_transitions_applied() {
        let mut deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        deposit.transition_to("Held", "Deposit held", "system").unwrap();
        deposit.transition_to("Applied", "Session completed", "system").unwrap();

        let allowed = deposit.allowed_transitions();
        assert_eq!(allowed.len(), 0);
    }

    #[test]
    fn test_can_transition_to_valid() {
        let deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        assert!(deposit.can_transition_to("Held"));
        assert!(deposit.can_transition_to("Refunded"));
        assert!(deposit.can_transition_to("Forfeited"));
    }

    #[test]
    fn test_can_transition_to_invalid() {
        let deposit =
            DepositLifecycle::new("dep_123".to_string(), "book_456".to_string(), 50000).unwrap();

        assert!(!deposit.can_transition_to("Applied"));
        assert!(!deposit.can_transition_to("RolledOver"));
    }
}
