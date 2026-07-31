/// SessionArrivalLogic: Immutable audit trail for customer arrival status and deposit handling.
///
/// It answers: **What happened when the customer arrived for their session?
/// What deposit actions follow?**
///
/// SessionArrivalLogic captures arrival status (on-time, early, late, no-show) and
/// determines deposit handling and session continuation logic. This is an immutable
/// record created once at arrival that never changes.
///
/// Arrival Status Classification:
/// - OnTime: Arrived within 5 minutes of scheduled time
/// - Early: Arrived >5 minutes before scheduled time
/// - Late: Arrived after scheduled time (within 15-minute grace period)
/// - NoShow: Customer did not arrive
///
/// The entity enforces invariants:
/// - scheduled_time must be in the past (ISO 8601)
/// - arrival_status must match actual vs scheduled time
/// - if NoShow, customer_present must be false
/// - if !customer_present, session_proceeding must be false
/// - if !session_proceeding, cancellation_reason must be non-empty
/// - immutable after creation
use std::fmt;

/// Arrival status classification based on actual vs. scheduled time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrivalStatus {
    /// Arrived within 5 minutes of scheduled time.
    OnTime,
    /// Arrived more than 5 minutes before scheduled time.
    Early,
    /// Arrived after scheduled time, within grace period (typically 15 mins).
    Late,
    /// Customer did not arrive.
    NoShow,
}

impl fmt::Display for ArrivalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArrivalStatus::OnTime => write!(f, "OnTime"),
            ArrivalStatus::Early => write!(f, "Early"),
            ArrivalStatus::Late => write!(f, "Late"),
            ArrivalStatus::NoShow => write!(f, "NoShow"),
        }
    }
}

/// Errors that can occur during SessionArrivalLogic creation or validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionArrivalLogicError {
    /// Session arrival record ID is empty or invalid.
    InvalidArrivalLogicId(String),
    /// Schedule ID is empty or invalid.
    InvalidScheduleId(String),
    /// Booking ID is empty or invalid.
    InvalidBookingId(String),
    /// Scheduled time is in the future or has invalid format.
    InvalidScheduledTime(String),
    /// Actual arrival time has invalid format (and is not "no-show").
    InvalidActualArrivalTime(String),
    /// Arrival status does not match the times provided.
    ArrivalStatusMismatch(String),
    /// Late status provided but minutes_late is 0.
    InvalidMinutesLate(String),
    /// NoShow status but customer_present is true.
    NoShowButPresent(String),
}

impl fmt::Display for SessionArrivalLogicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionArrivalLogicError::InvalidArrivalLogicId(msg) => {
                write!(f, "InvalidArrivalLogicId: {}", msg)
            }
            SessionArrivalLogicError::InvalidScheduleId(msg) => {
                write!(f, "InvalidScheduleId: {}", msg)
            }
            SessionArrivalLogicError::InvalidBookingId(msg) => {
                write!(f, "InvalidBookingId: {}", msg)
            }
            SessionArrivalLogicError::InvalidScheduledTime(msg) => {
                write!(f, "InvalidScheduledTime: {}", msg)
            }
            SessionArrivalLogicError::InvalidActualArrivalTime(msg) => {
                write!(f, "InvalidActualArrivalTime: {}", msg)
            }
            SessionArrivalLogicError::ArrivalStatusMismatch(msg) => {
                write!(f, "ArrivalStatusMismatch: {}", msg)
            }
            SessionArrivalLogicError::InvalidMinutesLate(msg) => {
                write!(f, "InvalidMinutesLate: {}", msg)
            }
            SessionArrivalLogicError::NoShowButPresent(msg) => {
                write!(f, "NoShowButPresent: {}", msg)
            }
        }
    }
}

impl std::error::Error for SessionArrivalLogicError {}

/// Immutable record of customer arrival status and resulting deposit/session actions.
#[derive(Debug, Clone)]
pub struct SessionArrivalLogic {
    id: String,
    consultation_schedule_id: String,
    booking_id: String,
    scheduled_time: String,           // ISO 8601
    actual_arrival_time: String,      // ISO 8601 or "no-show"
    arrival_status: ArrivalStatus,
    minutes_late: u32,
    customer_present: bool,
    deposit_collected: bool,
    deposit_amount_cents: u32,
    session_proceeding: bool,
    cancellation_reason: String,
    notes: String,
    created_at: String, // ISO 8601, set at construction
}

impl SessionArrivalLogic {
    /// Grace period for late arrivals (in minutes). Beyond this, no session.
    const GRACE_PERIOD_MINUTES: u32 = 15;
    /// Early arrival threshold (in minutes).
    const EARLY_THRESHOLD_MINUTES: u32 = 5;
    /// On-time threshold (in minutes).
    const ONTIME_THRESHOLD_MINUTES: u32 = 5;

    /// Creates a new SessionArrivalLogic record with validation.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for this arrival record (provided by caller, deterministic)
    /// * `schedule_id` - Reference to the ConsultationSchedule
    /// * `booking_id` - Reference to the BookingAgreement
    /// * `scheduled_time` - ISO 8601 timestamp when session was supposed to start
    /// * `actual_arrival_time` - ISO 8601 timestamp when customer arrived, or "no-show"
    /// * `deposit_amount_cents` - Deposit collected (or 0 if not collected)
    /// * `session_proceeding` - Is the session happening?
    /// * `cancellation_reason` - Why is session not proceeding (optional, can be empty string)
    /// * `notes` - Artist observations at arrival (optional, can be empty string)
    ///
    /// # Returns
    ///
    /// * `Ok(SessionArrivalLogic)` - Successfully created record
    /// * `Err(SessionArrivalLogicError)` - Validation failed
    ///
    /// # Validation
    ///
    /// - id, schedule_id, and booking_id must be non-empty
    /// - scheduled_time must be valid ISO 8601 and in the past
    /// - actual_arrival_time must be valid ISO 8601 or exactly "no-show"
    /// - arrival_status must match calculated times
    /// - if !customer_present, session_proceeding must be false
    /// - if !session_proceeding, cancellation_reason must be non-empty
    pub fn new(
        id: String,
        schedule_id: String,
        booking_id: String,
        scheduled_time: String,
        actual_arrival_time: String,
        deposit_amount_cents: u32,
        session_proceeding: bool,
        cancellation_reason: Option<String>,
        notes: Option<String>,
    ) -> Result<Self, SessionArrivalLogicError> {
        // Validate id
        if id.trim().is_empty() {
            return Err(SessionArrivalLogicError::InvalidArrivalLogicId(
                "arrival_logic id cannot be empty".to_string(),
            ));
        }

        // Validate IDs
        if schedule_id.trim().is_empty() {
            return Err(SessionArrivalLogicError::InvalidScheduleId(
                "consultation_schedule_id cannot be empty".to_string(),
            ));
        }
        if booking_id.trim().is_empty() {
            return Err(SessionArrivalLogicError::InvalidBookingId(
                "booking_id cannot be empty".to_string(),
            ));
        }

        // Validate scheduled_time (must be in ISO 8601 format and in the past)
        let scheduled_dt = chrono::DateTime::parse_from_rfc3339(&scheduled_time).map_err(|_| {
            SessionArrivalLogicError::InvalidScheduledTime(format!(
                "scheduled_time must be valid ISO 8601, got: {}",
                scheduled_time
            ))
        })?;

        let now = chrono::Utc::now();
        if scheduled_dt.with_timezone(&chrono::Utc) > now {
            return Err(SessionArrivalLogicError::InvalidScheduledTime(format!(
                "scheduled_time must be in the past, got: {}",
                scheduled_time
            )));
        }

        // Determine arrival status and validate actual_arrival_time
        let (arrival_status, customer_present, minutes_late) =
            if actual_arrival_time == "no-show" {
                (ArrivalStatus::NoShow, false, 0)
            } else {
                let actual_dt = chrono::DateTime::parse_from_rfc3339(&actual_arrival_time)
                    .map_err(|_| {
                        SessionArrivalLogicError::InvalidActualArrivalTime(format!(
                            "actual_arrival_time must be valid ISO 8601 or 'no-show', got: {}",
                            actual_arrival_time
                        ))
                    })?;

                let actual_utc = actual_dt.with_timezone(&chrono::Utc);
                let scheduled_utc = scheduled_dt.with_timezone(&chrono::Utc);

                let duration = actual_utc.signed_duration_since(scheduled_utc);
                let minutes = duration.num_minutes() as i32;

                let (status, mins_late) = if minutes < -(Self::EARLY_THRESHOLD_MINUTES as i32) {
                    (ArrivalStatus::Early, 0)
                } else if minutes >= -(Self::ONTIME_THRESHOLD_MINUTES as i32)
                    && minutes <= (Self::ONTIME_THRESHOLD_MINUTES as i32)
                {
                    (ArrivalStatus::OnTime, 0)
                } else if minutes > (Self::ONTIME_THRESHOLD_MINUTES as i32) {
                    (ArrivalStatus::Late, minutes as u32)
                } else {
                    (ArrivalStatus::OnTime, 0)
                };

                (status, true, mins_late)
            };

        // Validate status/time consistency
        if arrival_status == ArrivalStatus::Late && minutes_late == 0 {
            return Err(SessionArrivalLogicError::InvalidMinutesLate(
                "Late status requires minutes_late > 0".to_string(),
            ));
        }

        if arrival_status != ArrivalStatus::Late && minutes_late != 0 {
            return Err(SessionArrivalLogicError::InvalidMinutesLate(format!(
                "minutes_late must be 0 for {} status",
                arrival_status
            )));
        }

        // Validate NoShow constraints
        if arrival_status == ArrivalStatus::NoShow && customer_present {
            return Err(SessionArrivalLogicError::NoShowButPresent(
                "NoShow status but customer_present is true".to_string(),
            ));
        }

        // Validate session proceeding logic
        if !customer_present && session_proceeding {
            return Err(SessionArrivalLogicError::NoShowButPresent(
                "Cannot proceed with session if customer is not present".to_string(),
            ));
        }

        // Validate cancellation reason
        let final_cancellation_reason = cancellation_reason.unwrap_or_default();
        if !session_proceeding && final_cancellation_reason.trim().is_empty() {
            return Err(SessionArrivalLogicError::ArrivalStatusMismatch(
                "cancellation_reason must be provided if session_proceeding is false"
                    .to_string(),
            ));
        }

        let final_notes = notes.unwrap_or_default();

        // Set created_at to now
        let created_at = now.to_rfc3339();

        Ok(SessionArrivalLogic {
            id,
            consultation_schedule_id: schedule_id,
            booking_id,
            scheduled_time,
            actual_arrival_time,
            arrival_status,
            minutes_late,
            customer_present,
            deposit_collected: deposit_amount_cents > 0,
            deposit_amount_cents,
            session_proceeding,
            cancellation_reason: final_cancellation_reason,
            notes: final_notes,
            created_at,
        })
    }

    /// Returns whether a deposit should be collected based on arrival status and booking terms.
    ///
    /// Deposit is collected if:
    /// 1. Customer is present
    /// 2. Session is proceeding
    pub fn should_collect_deposit(&self) -> bool {
        self.customer_present && self.session_proceeding
    }

    /// Returns whether the session is actually happening.
    pub fn session_is_happening(&self) -> bool {
        self.customer_present && self.session_proceeding
    }

    /// Returns whether the grace period for late arrivals has been exceeded.
    pub fn grace_period_exceeded(&self) -> bool {
        if self.arrival_status == ArrivalStatus::Late {
            self.minutes_late > Self::GRACE_PERIOD_MINUTES
        } else {
            false
        }
    }

    /// Returns a human-readable summary of the arrival record.
    pub fn get_summary(&self) -> String {
        let arrival_text = if self.customer_present {
            if self.arrival_status == ArrivalStatus::Late {
                format!("Arrived {} minutes late", self.minutes_late)
            } else {
                format!("Arrived {}", self.arrival_status)
            }
        } else {
            "No-show".to_string()
        };

        let session_text = if self.session_proceeding {
            "Session proceeding".to_string()
        } else {
            format!("Session cancelled: {}", self.cancellation_reason)
        };

        let deposit_text = if self.deposit_collected {
            format!("Deposit collected: ${:.2}", self.deposit_amount_cents as f64 / 100.0)
        } else {
            "No deposit collected".to_string()
        };

        format!(
            "{} | {} | {}",
            arrival_text, session_text, deposit_text
        )
    }

    // Getters

    /// Get the unique arrival record ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the consultation schedule ID reference.
    pub fn consultation_schedule_id(&self) -> &str {
        &self.consultation_schedule_id
    }

    /// Get the booking ID reference.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get the scheduled session start time (ISO 8601).
    pub fn scheduled_time(&self) -> &str {
        &self.scheduled_time
    }

    /// Get the actual arrival time (ISO 8601) or "no-show".
    pub fn actual_arrival_time(&self) -> &str {
        &self.actual_arrival_time
    }

    /// Get the arrival status.
    pub fn arrival_status(&self) -> ArrivalStatus {
        self.arrival_status
    }

    /// Get the number of minutes late (0 if not late).
    pub fn minutes_late(&self) -> u32 {
        self.minutes_late
    }

    /// Get whether the customer was present.
    pub fn customer_present(&self) -> bool {
        self.customer_present
    }

    /// Get whether a deposit was collected.
    pub fn deposit_collected(&self) -> bool {
        self.deposit_collected
    }

    /// Get the deposit amount in cents.
    pub fn deposit_amount_cents(&self) -> u32 {
        self.deposit_amount_cents
    }

    /// Get whether the session is proceeding.
    pub fn session_proceeding(&self) -> bool {
        self.session_proceeding
    }

    /// Get the cancellation reason (if session not proceeding).
    pub fn cancellation_reason(&self) -> &str {
        &self.cancellation_reason
    }

    /// Get the artist notes at arrival.
    pub fn notes(&self) -> &str {
        &self.notes
    }

    /// Get the timestamp when this record was created (ISO 8601).
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    // Helper: Create a scheduled time 1 hour ago
    fn scheduled_time_one_hour_ago() -> String {
        let time = Utc::now() - chrono::Duration::hours(1);
        time.to_rfc3339()
    }

    // Helper: Create an actual arrival time N minutes after scheduled
    fn arrival_time_offset_minutes(scheduled: &str, offset_minutes: i64) -> String {
        let scheduled_dt = chrono::DateTime::parse_from_rfc3339(scheduled)
            .unwrap()
            .with_timezone(&Utc);
        let actual_dt = scheduled_dt + chrono::Duration::minutes(offset_minutes);
        actual_dt.to_rfc3339()
    }

    #[test]
    fn test_valid_on_time_arrival_with_deposit() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 2); // 2 minutes late is on-time

        let result = SessionArrivalLogic::new(
            "sal_test_001".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            10000, // $100 deposit
            true,
            None,
            Some("Customer ready to go".to_string()),
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
        assert!(sal.customer_present());
        assert!(sal.session_is_happening());
        assert!(sal.should_collect_deposit());
        assert_eq!(sal.deposit_amount_cents(), 10000);
    }

    #[test]
    fn test_valid_early_arrival() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, -10); // 10 minutes early

        let result = SessionArrivalLogic::new(
            "sal_test_002".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Early);
        assert!(sal.customer_present());
        assert_eq!(sal.minutes_late(), 0);
    }

    #[test]
    fn test_valid_late_arrival_within_grace() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 10); // 10 minutes late

        let result = SessionArrivalLogic::new(
            "sal_test_003".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert_eq!(sal.minutes_late(), 10);
        assert!(!sal.grace_period_exceeded());
    }

    #[test]
    fn test_valid_late_arrival_exceeds_grace() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 20); // 20 minutes late

        let result = SessionArrivalLogic::new(
            "sal_test_004".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Excessive lateness".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert!(sal.grace_period_exceeded());
        assert!(!sal.session_proceeding());
    }

    #[test]
    fn test_valid_no_show() {
        let scheduled = scheduled_time_one_hour_ago();

        let result = SessionArrivalLogic::new(
            "sal_test_005".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            "no-show".to_string(),
            0,
            false,
            Some("Customer did not arrive".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::NoShow);
        assert!(!sal.customer_present());
        assert!(!sal.session_is_happening());
    }

    #[test]
    fn test_invalid_empty_schedule_id() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_006".to_string(),
            "".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidScheduleId(_)
        ));
    }

    #[test]
    fn test_invalid_empty_booking_id() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_007".to_string(),
            "schedule_123".to_string(),
            "".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidBookingId(_)
        ));
    }

    #[test]
    fn test_invalid_scheduled_time_future() {
        let future = (Utc::now() + chrono::Duration::hours(1)).to_rfc3339();
        let actual = arrival_time_offset_minutes(&future, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_008".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            future,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidScheduledTime(_)
        ));
    }

    #[test]
    fn test_invalid_scheduled_time_format() {
        let result = SessionArrivalLogic::new(
            "sal_test_009".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            "not-a-valid-time".to_string(),
            "no-show".to_string(),
            0,
            false,
            Some("reason".to_string()),
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidScheduledTime(_)
        ));
    }

    #[test]
    fn test_invalid_actual_arrival_time_format() {
        let scheduled = scheduled_time_one_hour_ago();

        let result = SessionArrivalLogic::new(
            "sal_test_010".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            "invalid-time-format".to_string(),
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidActualArrivalTime(_)
        ));
    }

    #[test]
    fn test_no_show_but_session_proceeding_error() {
        let scheduled = scheduled_time_one_hour_ago();

        let result = SessionArrivalLogic::new(
            "sal_test_011".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            "no-show".to_string(),
            0,
            true, // This should error
            None,
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_session_cancelled_requires_reason() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_012".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false, // Session not proceeding
            None,  // No reason provided
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_session_cancelled_with_reason() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_013".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Artist called in sick".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert!(!sal.session_proceeding());
        assert_eq!(sal.cancellation_reason(), "Artist called in sick");
    }

    #[test]
    fn test_deposit_collection_logic() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_014".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            15000, // $150 deposit
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert!(sal.should_collect_deposit());
        assert!(sal.deposit_collected());
        assert_eq!(sal.deposit_amount_cents(), 15000);
    }

    #[test]
    fn test_no_deposit_collection_when_no_show() {
        let scheduled = scheduled_time_one_hour_ago();

        let result = SessionArrivalLogic::new(
            "sal_test_015".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            "no-show".to_string(),
            0,
            false,
            Some("No-show".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert!(!sal.should_collect_deposit());
        assert!(!sal.deposit_collected());
    }

    #[test]
    fn test_no_deposit_when_session_cancelled() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 20);

        let result = SessionArrivalLogic::new(
            "sal_test_016".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Too late".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert!(!sal.should_collect_deposit());
    }

    #[test]
    fn test_immutability_verified() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let sal = SessionArrivalLogic::new(
            "sal_test_017".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled.clone(),
            actual.clone(),
            5000,
            true,
            None,
            Some("notes".to_string()),
        )
        .unwrap();

        // Verify all getters return the expected values
        assert_eq!(sal.consultation_schedule_id(), "schedule_123");
        assert_eq!(sal.booking_id(), "booking_456");
        assert_eq!(sal.scheduled_time(), scheduled);
        assert_eq!(sal.actual_arrival_time(), actual);
        assert_eq!(sal.notes(), "notes");
        assert!(sal.customer_present());
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
    }

    #[test]
    fn test_get_summary_on_time_with_deposit() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let sal = SessionArrivalLogic::new(
            "sal_test_018".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            10000,
            true,
            None,
            None,
        )
        .unwrap();

        let summary = sal.get_summary();
        assert!(summary.contains("Arrived OnTime"));
        assert!(summary.contains("Session proceeding"));
        assert!(summary.contains("$100.00"));
    }

    #[test]
    fn test_get_summary_late_no_deposit() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 20);

        let sal = SessionArrivalLogic::new(
            "sal_test_019".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Grace period exceeded".to_string()),
            None,
        )
        .unwrap();

        let summary = sal.get_summary();
        assert!(summary.contains("Arrived 20 minutes late"));
        assert!(summary.contains("Session cancelled"));
        assert!(summary.contains("No deposit"));
    }

    #[test]
    fn test_get_summary_no_show() {
        let scheduled = scheduled_time_one_hour_ago();

        let sal = SessionArrivalLogic::new(
            "sal_test_020".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            "no-show".to_string(),
            0,
            false,
            Some("Customer did not show up".to_string()),
            None,
        )
        .unwrap();

        let summary = sal.get_summary();
        assert!(summary.contains("No-show"));
    }

    #[test]
    fn test_boundary_on_time_at_threshold() {
        let scheduled = scheduled_time_one_hour_ago();
        // Exactly 5 minutes late should still be OnTime
        let actual = arrival_time_offset_minutes(&scheduled, 5);

        let result = SessionArrivalLogic::new(
            "sal_test_021".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
        assert_eq!(sal.minutes_late(), 0);
    }

    #[test]
    fn test_boundary_early_at_threshold() {
        let scheduled = scheduled_time_one_hour_ago();
        // Exactly 5 minutes early is at the threshold, should be OnTime
        let actual = arrival_time_offset_minutes(&scheduled, -5);

        let result = SessionArrivalLogic::new(
            "sal_test_022".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
    }

    #[test]
    fn test_boundary_grace_period_at_limit() {
        let scheduled = scheduled_time_one_hour_ago();
        // Exactly 15 minutes late (at grace period boundary)
        let actual = arrival_time_offset_minutes(&scheduled, 15);

        let result = SessionArrivalLogic::new(
            "sal_test_023".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert!(!sal.grace_period_exceeded()); // exactly at limit, not exceeded
    }

    #[test]
    fn test_boundary_grace_period_exceeded() {
        let scheduled = scheduled_time_one_hour_ago();
        // 16 minutes late (exceeds grace period)
        let actual = arrival_time_offset_minutes(&scheduled, 16);

        let result = SessionArrivalLogic::new(
            "sal_test_024".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Exceeded grace period".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert!(sal.grace_period_exceeded());
    }

    #[test]
    fn test_early_arrival_summary() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, -10);

        let sal = SessionArrivalLogic::new(
            "sal_test_025".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            Some("Customer eager to start".to_string()),
        )
        .unwrap();

        let summary = sal.get_summary();
        assert!(summary.contains("Arrived Early"));
    }

    #[test]
    fn test_id_must_not_be_empty() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "".to_string(), // Empty ID should fail
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            SessionArrivalLogicError::InvalidArrivalLogicId(_)
        ));
    }

    #[test]
    fn test_created_at_is_set() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let sal = SessionArrivalLogic::new(
            "sal_test_026".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        )
        .unwrap();

        assert!(!sal.created_at().is_empty());
        // Verify it's a valid ISO 8601 timestamp
        assert!(chrono::DateTime::parse_from_rfc3339(sal.created_at()).is_ok());
    }

    #[test]
    fn test_whitespace_in_ids_rejected() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let result = SessionArrivalLogic::new(
            "sal_test_027".to_string(),
            "   ".to_string(), // Just whitespace in schedule_id
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_all_fields_accessible_via_getters() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 7);

        let sal = SessionArrivalLogic::new(
            "sal_test_028".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled.clone(),
            actual.clone(),
            12500,
            true,
            None,
            Some("All good!".to_string()),
        )
        .unwrap();

        // Verify every field is accessible
        assert!(!sal.id().is_empty());
        assert_eq!(sal.consultation_schedule_id(), "schedule_123");
        assert_eq!(sal.booking_id(), "booking_456");
        assert_eq!(sal.scheduled_time(), scheduled);
        assert_eq!(sal.actual_arrival_time(), actual);
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert_eq!(sal.minutes_late(), 7);
        assert!(sal.customer_present());
        assert!(sal.deposit_collected());
        assert_eq!(sal.deposit_amount_cents(), 12500);
        assert!(sal.session_proceeding());
        assert!(sal.cancellation_reason().is_empty());
        assert_eq!(sal.notes(), "All good!");
        assert!(!sal.created_at().is_empty());
    }

    #[test]
    fn test_late_just_above_threshold() {
        let scheduled = scheduled_time_one_hour_ago();
        // 6 minutes late should be Late
        let actual = arrival_time_offset_minutes(&scheduled, 6);

        let result = SessionArrivalLogic::new(
            "sal_test_029".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert_eq!(sal.minutes_late(), 6);
    }

    #[test]
    fn test_early_just_above_threshold() {
        let scheduled = scheduled_time_one_hour_ago();
        // 6 minutes early should be Early
        let actual = arrival_time_offset_minutes(&scheduled, -6);

        let result = SessionArrivalLogic::new(
            "sal_test_030".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Early);
    }

    #[test]
    fn test_deposit_zero_cents_not_collected() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let sal = SessionArrivalLogic::new(
            "sal_test_031".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0, // No deposit
            true,
            None,
            None,
        )
        .unwrap();

        assert!(!sal.deposit_collected());
        assert_eq!(sal.deposit_amount_cents(), 0);
    }

    #[test]
    fn test_format_summary_with_large_deposit() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0);

        let sal = SessionArrivalLogic::new(
            "sal_test_032".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            50000, // $500 deposit
            true,
            None,
            None,
        )
        .unwrap();

        let summary = sal.get_summary();
        assert!(summary.contains("$500.00"));
    }

    #[test]
    fn test_zero_minutes_offset_is_on_time() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 0); // Exactly on time

        let result = SessionArrivalLogic::new(
            "sal_test_033".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
        assert_eq!(sal.minutes_late(), 0);
    }

    #[test]
    fn test_negative_one_minute_is_on_time() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, -1); // 1 minute early

        let result = SessionArrivalLogic::new(
            "sal_test_034".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            5000,
            true,
            None,
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::OnTime);
    }

    #[test]
    fn test_large_late_amount() {
        let scheduled = scheduled_time_one_hour_ago();
        let actual = arrival_time_offset_minutes(&scheduled, 120); // 2 hours late

        let result = SessionArrivalLogic::new(
            "sal_test_035".to_string(),
            "schedule_123".to_string(),
            "booking_456".to_string(),
            scheduled,
            actual,
            0,
            false,
            Some("Customer very late".to_string()),
            None,
        );

        assert!(result.is_ok());
        let sal = result.unwrap();
        assert_eq!(sal.arrival_status(), ArrivalStatus::Late);
        assert_eq!(sal.minutes_late(), 120);
        assert!(sal.grace_period_exceeded());
    }
}
