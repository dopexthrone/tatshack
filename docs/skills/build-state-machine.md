# Skill: Build State Machine

**Purpose:** Implement an entity with explicit, audited state transitions (e.g., DepositLifecycle: Active → Held → Applied).

**When to use:** Building entities where state changes over time and the history matters (DepositLifecycle, HealingProfile progression, SessionArrivalLogic).

---

## Constraints (16 Formalities)

- **Explicitness (#3):** All allowed transitions visible in code
- **Determinism (#6):** Same state + same trigger = same next state
- **Explainability (#7):** Every transition records why and when
- **Cohesion (#5):** State machine is one responsibility
- **Deep Modules (#10):** State enum is private, transitions are public methods
- **Local Reasoning (#14):** Understand all possible states without global context
- **Architectural Stability (#13):** State machine is domain logic, protected from infrastructure
- **Software as Knowledge (#16):** State diagram is encoded in type

---

## Process

### 1. Define the State Enum (What states can this entity be in?)

Map out every valid state:

```
DepositLifecycle states:

Active
  ↓ [Customer pays]
Held
  ↓ [Session proceeds]
Applied
  ↓ [END - money charged]

OR

Active
  ↓ [Session cancelled, refund eligible]
Refunded
  ↓ [END - money returned]

OR

Active
  ↓ [No-show, forfeit per terms]
Forfeited
  ↓ [END - money kept, new deposit required to rebook]
```

**Code representation:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepositState {
    /// Customer created booking, deposit amount is owed.
    Active,

    /// Deposit received, held until session.
    Held,

    /// Session completed, deposit applied to bill.
    Applied,

    /// Customer cancelled within refund window, money returned.
    Refunded,

    /// Customer no-show or cancelled outside refund window, money kept.
    Forfeited,

    /// Multi-session piece, deposit carried to next session.
    RolledOver,
}
```

### 2. Define Valid Transitions (What state changes are allowed?)

Explicitly document which transitions are possible:

```rust
impl DepositState {
    /// All valid transitions from this state.
    pub fn allowed_transitions(&self) -> Vec<DepositState> {
        match self {
            DepositState::Active => vec![
                DepositState::Held,      // Customer paid
                DepositState::Refunded,  // Cancelled early
                DepositState::Forfeited, // No-show or late cancel
            ],
            DepositState::Held => vec![
                DepositState::Applied,   // Session happened
                DepositState::Refunded,  // Customer cancelled
                DepositState::Forfeited, // No-show
                DepositState::RolledOver,// Multi-session, carry to next
            ],
            // No transitions FROM Applied, Refunded, Forfeited (terminal states)
            DepositState::Applied | DepositState::Refunded | DepositState::Forfeited => vec![],
            DepositState::RolledOver => vec![
                DepositState::Held,      // Next session started
                DepositState::Refunded,  // Customer cancelled
            ],
        }
    }

    /// Can transition to target state from current state?
    pub fn can_transition_to(&self, target: &DepositState) -> bool {
        self.allowed_transitions().contains(target)
    }
}
```

### 3. Create StateTransition Type (What changed and why?)

```rust
#[derive(Debug, Clone)]
pub struct DepositStateTransition {
    pub from_state: DepositState,
    pub to_state: DepositState,
    pub reason: String,           // Why this transition happened
    pub timestamp: DateTime,       // When it happened
    pub triggered_by: String,      // Who/what triggered it (e.g., "customer_paid", "no_show")
}
```

### 4. Implement State Machine (Immutable History + Current State)

```rust
#[derive(Debug, Clone)]
pub struct DepositLifecycle {
    pub id: DepositId,
    pub booking_id: BookingId,
    pub amount_cents: u32,

    /// Current state
    pub state: DepositState,

    /// Immutable history of all state changes
    pub state_history: Vec<DepositStateTransition>,
}

impl DepositLifecycle {
    pub fn new(id: DepositId, booking_id: BookingId, amount_cents: u32) -> Self {
        let initial_state = DepositState::Active;
        let initial_transition = DepositStateTransition {
            from_state: DepositState::Active, // This is the start
            to_state: DepositState::Active,
            reason: "Booking created".to_string(),
            timestamp: DateTime::now(),
            triggered_by: "system".to_string(),
        };

        Self {
            id,
            booking_id,
            amount_cents,
            state: initial_state,
            state_history: vec![initial_transition],
        }
    }

    /// Attempt to transition to next state.
    ///
    /// Returns Ok if transition is valid and recorded.
    /// Returns Err if transition is not allowed or reason is missing.
    pub fn transition_to(
        &mut self,
        next_state: DepositState,
        reason: String,
        triggered_by: String,
    ) -> Result<(), TransitionError> {
        // Validate transition is allowed
        if !self.state.can_transition_to(&next_state) {
            return Err(TransitionError::InvalidTransition {
                from: self.state.clone(),
                to: next_state,
                reason: format!("Cannot transition from {:?} to {:?}", self.state, next_state),
            });
        }

        // Validate reason is provided (explainability)
        if reason.trim().is_empty() {
            return Err(TransitionError::MissingReason(
                "Transition reason must not be empty".to_string(),
            ));
        }

        // Record the transition
        let transition = DepositStateTransition {
            from_state: self.state.clone(),
            to_state: next_state.clone(),
            reason,
            timestamp: DateTime::now(),
            triggered_by,
        };

        // Update state (immutable history preserved)
        self.state_history.push(transition);
        self.state = next_state;

        Ok(())
    }

    /// Get the reason for current state.
    pub fn current_state_reason(&self) -> Option<String> {
        self.state_history.last().map(|t| t.reason.clone())
    }

    /// Get full audit trail.
    pub fn audit_trail(&self) -> Vec<&DepositStateTransition> {
        self.state_history.iter().collect()
    }
}
```

### 5. Define Transition Errors

```rust
#[derive(Debug, Clone)]
pub enum TransitionError {
    InvalidTransition {
        from: DepositState,
        to: DepositState,
        reason: String,
    },
    MissingReason(String),
    AlreadyTerminal(DepositState),
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTransition { from, to, reason } => {
                write!(f, "Cannot transition from {:?} to {:?}: {}", from, to, reason)
            }
            Self::MissingReason(msg) => write!(f, "Transition reason required: {}", msg),
            Self::AlreadyTerminal(state) => write!(f, "State {:?} is terminal", state),
        }
    }
}

impl std::error::Error for TransitionError {}
```

### 6. Test All Valid & Invalid Transitions

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_transition_active_to_held() {
        let mut deposit = DepositLifecycle::new(
            DepositId::new("d1"),
            BookingId::new("b1"),
            50000,
        );

        let result = deposit.transition_to(
            DepositState::Held,
            "Customer paid deposit".to_string(),
            "payment_system".to_string(),
        );

        assert!(result.is_ok());
        assert_eq!(deposit.state, DepositState::Held);
        assert_eq!(deposit.state_history.len(), 2); // Initial + transition
    }

    #[test]
    fn test_invalid_transition_applied_to_held() {
        let mut deposit = DepositLifecycle::new(
            DepositId::new("d1"),
            BookingId::new("b1"),
            50000,
        );

        // Force to Applied (for testing)
        deposit.state = DepositState::Applied;

        // Try invalid transition
        let result = deposit.transition_to(
            DepositState::Held,
            "Invalid".to_string(),
            "test".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::InvalidTransition { .. } => (),
            _ => panic!("Expected InvalidTransition"),
        }
    }

    #[test]
    fn test_missing_reason_rejected() {
        let mut deposit = DepositLifecycle::new(
            DepositId::new("d1"),
            BookingId::new("b1"),
            50000,
        );

        let result = deposit.transition_to(
            DepositState::Held,
            "".to_string(), // Empty reason
            "test".to_string(),
        );

        assert!(result.is_err());
        match result.unwrap_err() {
            TransitionError::MissingReason(_) => (),
            _ => panic!("Expected MissingReason"),
        }
    }

    #[test]
    fn test_audit_trail_preserved() {
        let mut deposit = DepositLifecycle::new(
            DepositId::new("d1"),
            BookingId::new("b1"),
            50000,
        );

        deposit.transition_to(
            DepositState::Held,
            "Paid".to_string(),
            "customer".to_string(),
        ).unwrap();

        deposit.transition_to(
            DepositState::Applied,
            "Session completed".to_string(),
            "system".to_string(),
        ).unwrap();

        let trail = deposit.audit_trail();
        assert_eq!(trail.len(), 3); // Initial + 2 transitions
        assert_eq!(trail[0].to_state, DepositState::Active);
        assert_eq!(trail[1].from_state, DepositState::Active);
        assert_eq!(trail[1].to_state, DepositState::Held);
        assert_eq!(trail[2].from_state, DepositState::Held);
        assert_eq!(trail[2].to_state, DepositState::Applied);
    }
}
```

---

## Checklist

Before marking state machine complete:

- [ ] All valid states defined in enum
- [ ] All valid transitions documented (can_transition_to impl)
- [ ] No invalid transitions allowed (Err returned)
- [ ] Every transition records reason + timestamp
- [ ] State history is immutable (append-only)
- [ ] Current state is always derivable from history
- [ ] No state skipping (all paths valid)
- [ ] Terminal states defined (no transitions from them)
- [ ] Tests cover all transitions
- [ ] Tests cover invalid transitions rejected
- [ ] Tests verify audit trail
- [ ] Reason field is required (explainability)
- [ ] Timestamp is automatic (no temporal coupling)

---

## Worked Example: DepositLifecycle Implementation

This is a reference implementation you should study before building your state machine.

**File:** `crates/booking/src/deposit_lifecycle.rs`

**State Diagram:**

```
            ┌─────────────────────────────────┐
            │      DepositState::Active       │
            │  (Customer owes deposit money)  │
            └────────┬────────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
        ↓            ↓            ↓
    [Paid]      [Refund]    [No-show]
        │            │            │
        ↓            ↓            ↓
    ┌─────────────────────────────────┐  ┌─────────────────┐  ┌──────────────────┐
    │  DepositState::Held             │  │ DepositState::  │  │  DepositState::  │
    │  (Money held until session)     │  │ Refunded        │  │ Forfeited        │
    └────────┬────────────────────────┘  │ (Terminal)      │  │ (Terminal)       │
             │                           └─────────────────┘  └──────────────────┘
        ┌────┴────────────────┬─────────────────┐
        │                     │                 │
        ↓                     ↓                 ↓
    [Session]          [Rollover]          [Refund]
        │                     │                 │
        ↓                     ↓                 ↓
    ┌──────────────┐  ┌──────────────────┐  ┌─────────────┐
    │ DepositState │  │ DepositState::   │  │ DepositState│
    │ ::Applied    │  │ RolledOver       │  │::Refunded   │
    │ (Terminal)   │  │ (→Held, loop)    │  │ (Terminal)  │
    └──────────────┘  └──────────────────┘  └─────────────┘
```

**Key Patterns:**

1. **Terminal states** (no outgoing transitions): Applied, Refunded, Forfeited
2. **Loop back** (RolledOver → Held): Enables multi-session pieces
3. **Reason required**: Every transition records why and who triggered it
4. **Audit trail**: Immutable state_history for compliance and debugging

---

## Example: DepositLifecycle State Diagram

```
            ┌─────────────────────────────────┐
            │      DepositState::Active       │
            │  (Customer owes deposit money)  │
            └────────┬────────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
        ↓            ↓            ↓
    [Paid]      [Refund]    [No-show]
        │            │            │
        ↓            ↓            ↓
    ┌─────────────────────────────────┐  ┌─────────────────┐  ┌──────────────────┐
    │  DepositState::Held             │  │ DepositState::  │  │  DepositState::  │
    │  (Money held until session)     │  │ Refunded        │  │ Forfeited        │
    └────────┬────────────────────────┘  └─────────────────┘  └──────────────────┘
             │
        ┌────┴────────────────┬─────────────────┐
        │                     │                 │
        ↓                     ↓                 ↓
    [Session]          [Rollover]          [Refund]
        │                     │                 │
        ↓                     ↓                 ↓
    ┌──────────────┐  ┌──────────────────┐  ┌─────────────┐
    │ DepositState │  │ DepositState::   │  │ DepositState│
    │ ::Applied    │  │ RolledOver       │  │::Refunded   │
    │ (Terminal)   │  │ (Loop to Held)   │  │ (Terminal)  │
    └──────────────┘  └──────────────────┘  └─────────────┘
```

Every arc is a transition with reason + timestamp.
