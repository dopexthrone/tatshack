/// SessionExecution: Immutable audit trail of actual tattoo execution.
///
/// It answers: **What did the artist actually do during the session?**
///
/// SessionExecution captures the actual needle work, shading, ink application, and timing
/// during a tattoo session. It is an immutable record that deviates from the ExecutionPlan
/// when unexpected circumstances arise. This entity serves as the definitive record of
/// what work occurred.
///
/// Execution Phases Tracked:
/// - Line work: Initial outline work
/// - Shading: Gray/black gradient work
/// - Color work: Ink color application
///
/// Completeness Rules:
/// - At least one of {line_work, shading, color} must be true (work occurred)
/// - All start/end times must be ISO 8601 and in the past
/// - actual_duration_minutes must match calculated difference
/// - Immutable after creation
use std::fmt;

/// Describes ink saturation level (visual appearance).
/// Can be descriptive or numeric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InkSaturation {
    /// Light saturation, limited ink deposited
    Light,
    /// Medium saturation, typical ink deposit
    Medium,
    /// Heavy saturation, significant ink deposited
    Heavy,
    /// Overworked, excessive ink or repeated passes
    Overworked,
    /// Numeric scale (1-5)
    Numeric(u8),
}

impl fmt::Display for InkSaturation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InkSaturation::Light => write!(f, "light"),
            InkSaturation::Medium => write!(f, "medium"),
            InkSaturation::Heavy => write!(f, "heavy"),
            InkSaturation::Overworked => write!(f, "overworked"),
            InkSaturation::Numeric(n) => write!(f, "{}", n),
        }
    }
}

impl InkSaturation {
    /// Parse saturation from string representation.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "light" => Ok(InkSaturation::Light),
            "medium" => Ok(InkSaturation::Medium),
            "heavy" => Ok(InkSaturation::Heavy),
            "overworked" => Ok(InkSaturation::Overworked),
            n if n.chars().all(|c| c.is_numeric()) => {
                let num: u8 = n.parse().map_err(|_| format!("Invalid numeric saturation: {}", n))?;
                if !(1..=5).contains(&num) {
                    return Err(format!("Numeric saturation must be 1-5, got {}", num));
                }
                Ok(InkSaturation::Numeric(num))
            }
            other => Err(format!("Invalid saturation: {}", other)),
        }
    }
}

/// Describes line quality of the execution.
/// Can be descriptive or numeric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineQuality {
    /// Lines appear shaky or tremulous
    Shaky,
    /// Lines are uneven in thickness or placement
    Uneven,
    /// Lines are clean and consistent
    Clean,
    /// Lines are crisp and well-defined
    Crisp,
    /// Lines are perfect (ideal result)
    Perfect,
    /// Numeric scale (1-5)
    Numeric(u8),
}

impl fmt::Display for LineQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LineQuality::Shaky => write!(f, "shaky"),
            LineQuality::Uneven => write!(f, "uneven"),
            LineQuality::Clean => write!(f, "clean"),
            LineQuality::Crisp => write!(f, "crisp"),
            LineQuality::Perfect => write!(f, "perfect"),
            LineQuality::Numeric(n) => write!(f, "{}", n),
        }
    }
}

impl LineQuality {
    /// Parse quality from string representation.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "shaky" => Ok(LineQuality::Shaky),
            "uneven" => Ok(LineQuality::Uneven),
            "clean" => Ok(LineQuality::Clean),
            "crisp" => Ok(LineQuality::Crisp),
            "perfect" => Ok(LineQuality::Perfect),
            n if n.chars().all(|c| c.is_numeric()) => {
                let num: u8 = n.parse().map_err(|_| format!("Invalid numeric quality: {}", n))?;
                if !(1..=5).contains(&num) {
                    return Err(format!("Numeric quality must be 1-5, got {}", num));
                }
                Ok(LineQuality::Numeric(num))
            }
            other => Err(format!("Invalid quality: {}", other)),
        }
    }
}

/// Describes customer pain tolerance and behavior during session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CustomerTolerance {
    /// Handled pain exceptionally well, minimal reaction
    Excellent,
    /// Handled pain well, minor discomfort
    Good,
    /// Moderate pain response, typical reactions
    Moderate,
    /// Struggled with pain, required breaks
    Struggled,
    /// Intense reactions, significant pain response
    Intense,
}

impl fmt::Display for CustomerTolerance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CustomerTolerance::Excellent => write!(f, "excellent"),
            CustomerTolerance::Good => write!(f, "good"),
            CustomerTolerance::Moderate => write!(f, "moderate"),
            CustomerTolerance::Struggled => write!(f, "struggled"),
            CustomerTolerance::Intense => write!(f, "intense"),
        }
    }
}

impl CustomerTolerance {
    /// Parse tolerance from string representation.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "excellent" => Ok(CustomerTolerance::Excellent),
            "good" => Ok(CustomerTolerance::Good),
            "moderate" => Ok(CustomerTolerance::Moderate),
            "struggled" => Ok(CustomerTolerance::Struggled),
            "intense" => Ok(CustomerTolerance::Intense),
            other => Err(format!("Invalid tolerance level: {}", other)),
        }
    }
}

/// SessionExecution: Immutable record of actual tattoo execution work.
#[derive(Debug, Clone)]
pub struct SessionExecution {
    /// Unique identifier for this execution record.
    id: String,

    /// Reference to the SessionArrivalLogic that initiated this session.
    session_arrival_logic_id: String,

    /// Reference to the ExecutionPlan this execution follows (or deviates from).
    execution_plan_id: String,

    /// Reference to the booking.
    booking_id: String,

    /// ISO 8601 timestamp when actual work started.
    actual_session_start: String,

    /// ISO 8601 timestamp when actual work finished.
    actual_session_end: String,

    /// Actual duration in minutes.
    actual_duration_minutes: u32,

    /// Was line work completed in this session?
    line_work_completed: bool,

    /// Was shading completed in this session?
    shading_completed: bool,

    /// Was color work completed in this session?
    color_work_completed: bool,

    /// Ink saturation visual descriptor.
    ink_saturation_visual: InkSaturation,

    /// Line quality assessment.
    line_quality: LineQuality,

    /// Does the result match the design?
    design_match: bool,

    /// List of deviations from the execution plan.
    deviations_from_plan: Vec<String>,

    /// Number of needle changes during the session.
    needle_changes: u32,

    /// Voltage adjustments made during session.
    voltage_adjustments: Vec<String>,

    /// How did the customer tolerate pain?
    customer_tolerance: CustomerTolerance,

    /// Artist observations and notes.
    artist_notes: String,

    /// Number of photos taken during execution.
    photos_taken: u32,

    /// Hardcoded creation timestamp (ISO 8601).
    created_at: String,
}

/// Errors that can occur during SessionExecution creation or validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionExecutionError {
    /// Execution record ID is empty or invalid.
    InvalidId(String),
    /// Session arrival logic ID is empty or invalid.
    InvalidSessionArrivalLogicId(String),
    /// Execution plan ID is empty or invalid.
    InvalidExecutionPlanId(String),
    /// Booking ID is empty or invalid.
    InvalidBookingId(String),
    /// Session start time is invalid or in the future.
    InvalidSessionStart(String),
    /// Session end time is invalid or before start time.
    InvalidSessionEnd(String),
    /// Calculated duration does not match provided duration.
    DurationMismatch(String),
    /// No work was completed (all work items false).
    NoWorkCompleted(String),
    /// Ink saturation descriptor is invalid.
    InvalidSaturation(String),
    /// Line quality descriptor is invalid.
    InvalidQuality(String),
    /// Artist notes are empty.
    EmptyArtistNotes(String),
    /// Session crosses a date boundary (start and end dates differ).
    SessionCrossesDateBoundary(String),
}

impl fmt::Display for SessionExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionExecutionError::InvalidId(msg) => write!(f, "InvalidId: {}", msg),
            SessionExecutionError::InvalidSessionArrivalLogicId(msg) => {
                write!(f, "InvalidSessionArrivalLogicId: {}", msg)
            }
            SessionExecutionError::InvalidExecutionPlanId(msg) => {
                write!(f, "InvalidExecutionPlanId: {}", msg)
            }
            SessionExecutionError::InvalidBookingId(msg) => {
                write!(f, "InvalidBookingId: {}", msg)
            }
            SessionExecutionError::InvalidSessionStart(msg) => {
                write!(f, "InvalidSessionStart: {}", msg)
            }
            SessionExecutionError::InvalidSessionEnd(msg) => {
                write!(f, "InvalidSessionEnd: {}", msg)
            }
            SessionExecutionError::DurationMismatch(msg) => {
                write!(f, "DurationMismatch: {}", msg)
            }
            SessionExecutionError::NoWorkCompleted(msg) => {
                write!(f, "NoWorkCompleted: {}", msg)
            }
            SessionExecutionError::InvalidSaturation(msg) => {
                write!(f, "InvalidSaturation: {}", msg)
            }
            SessionExecutionError::InvalidQuality(msg) => {
                write!(f, "InvalidQuality: {}", msg)
            }
            SessionExecutionError::EmptyArtistNotes(msg) => {
                write!(f, "EmptyArtistNotes: {}", msg)
            }
            SessionExecutionError::SessionCrossesDateBoundary(msg) => {
                write!(f, "SessionCrossesDateBoundary: {}", msg)
            }
        }
    }
}

impl std::error::Error for SessionExecutionError {}

impl SessionExecution {
    /// Create a new SessionExecution with full validation.
    ///
    /// This constructor validates that:
    /// - All IDs are non-empty
    /// - Session times are valid ISO 8601 and in the past
    /// - actual_session_end >= actual_session_start
    /// - actual_duration_minutes matches calculated difference
    /// - At least one work item (line, shading, color) is true
    /// - Saturation and quality descriptors are valid
    /// - Artist notes are non-empty
    ///
    /// Returns Ok(SessionExecution) if valid.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        id: String,
        session_arrival_logic_id: String,
        execution_plan_id: String,
        booking_id: String,
        actual_session_start: String,
        actual_session_end: String,
        actual_duration_minutes: u32,
        line_work_completed: bool,
        shading_completed: bool,
        color_work_completed: bool,
        ink_saturation_visual: InkSaturation,
        line_quality: LineQuality,
        design_match: bool,
        deviations_from_plan: Vec<String>,
        needle_changes: u32,
        voltage_adjustments: Vec<String>,
        customer_tolerance: CustomerTolerance,
        artist_notes: String,
        photos_taken: u32,
    ) -> Result<Self, SessionExecutionError> {
        // Validate IDs
        if id.trim().is_empty() {
            return Err(SessionExecutionError::InvalidId(
                "Execution record ID cannot be empty".to_string(),
            ));
        }

        if session_arrival_logic_id.trim().is_empty() {
            return Err(SessionExecutionError::InvalidSessionArrivalLogicId(
                "Session arrival logic ID cannot be empty".to_string(),
            ));
        }

        if execution_plan_id.trim().is_empty() {
            return Err(SessionExecutionError::InvalidExecutionPlanId(
                "Execution plan ID cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(SessionExecutionError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        // Validate times
        validate_iso8601_time(&actual_session_start, true)
            .map_err(SessionExecutionError::InvalidSessionStart)?;

        validate_iso8601_time(&actual_session_end, true)
            .map_err(SessionExecutionError::InvalidSessionEnd)?;

        // Validate time order
        if actual_session_end < actual_session_start {
            return Err(SessionExecutionError::InvalidSessionEnd(
                "Session end cannot be before session start".to_string(),
            ));
        }

        // Validate duration matches
        let calculated_minutes = calculate_duration_minutes(&actual_session_start, &actual_session_end)
            .map_err(|msg| SessionExecutionError::DurationMismatch(format!("Failed to calculate: {}", msg)))?;

        if calculated_minutes != actual_duration_minutes {
            return Err(SessionExecutionError::DurationMismatch(format!(
                "Provided duration {} minutes does not match calculated {} minutes",
                actual_duration_minutes, calculated_minutes
            )));
        }

        // Validate at least one work item
        if !line_work_completed && !shading_completed && !color_work_completed {
            return Err(SessionExecutionError::NoWorkCompleted(
                "At least one work item (line, shading, or color) must be completed".to_string(),
            ));
        }

        // Validate artist notes
        if artist_notes.trim().is_empty() {
            return Err(SessionExecutionError::EmptyArtistNotes(
                "Artist notes cannot be empty".to_string(),
            ));
        }

        Ok(Self {
            id,
            session_arrival_logic_id,
            execution_plan_id,
            booking_id,
            actual_session_start,
            actual_session_end,
            actual_duration_minutes,
            line_work_completed,
            shading_completed,
            color_work_completed,
            ink_saturation_visual,
            line_quality,
            design_match,
            deviations_from_plan,
            needle_changes,
            voltage_adjustments,
            customer_tolerance,
            artist_notes,
            photos_taken,
            created_at: "2026-07-31T00:00:00Z".to_string(),
        })
    }

    /// Check if this execution was clean (no deviations, high quality).
    /// Clean execution means:
    /// - No deviations from plan
    /// - High line quality (clean, crisp, or perfect)
    /// - Design matches result
    /// - No ink overworking
    pub fn was_execution_clean(&self) -> bool {
        let high_quality = matches!(
            self.line_quality,
            LineQuality::Clean | LineQuality::Crisp | LineQuality::Perfect | LineQuality::Numeric(3) | LineQuality::Numeric(4) | LineQuality::Numeric(5)
        );

        let no_overwork = !matches!(self.ink_saturation_visual, InkSaturation::Overworked);

        self.deviations_from_plan.is_empty() && high_quality && self.design_match && no_overwork
    }

    /// Generate a summary of completed work.
    pub fn work_scope_summary(&self) -> String {
        let mut items = vec![];

        if self.line_work_completed {
            items.push("line work");
        }
        if self.shading_completed {
            items.push("shading");
        }
        if self.color_work_completed {
            items.push("color");
        }

        let work = items.join(", ");
        format!(
            "Completed: {}. Saturation: {}. Quality: {}. Design match: {}.",
            work, self.ink_saturation_visual, self.line_quality, self.design_match
        )
    }

    /// Get a full execution summary.
    pub fn get_summary(&self) -> String {
        let quality_desc = if self.was_execution_clean() {
            "Clean execution"
        } else {
            "Execution with deviations"
        };

        let deviations = if self.deviations_from_plan.is_empty() {
            "No deviations from plan.".to_string()
        } else {
            format!("Deviations: {}.", self.deviations_from_plan.join("; "))
        };

        format!(
            "{} - {} - Duration: {} minutes - Customer tolerance: {} - {} photos - {}",
            quality_desc,
            self.work_scope_summary(),
            self.actual_duration_minutes,
            self.customer_tolerance,
            self.photos_taken,
            deviations
        )
    }

    /// Get the execution record ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the session arrival logic ID.
    pub fn session_arrival_logic_id(&self) -> &str {
        &self.session_arrival_logic_id
    }

    /// Get the execution plan ID.
    pub fn execution_plan_id(&self) -> &str {
        &self.execution_plan_id
    }

    /// Get the booking ID.
    pub fn booking_id(&self) -> &str {
        &self.booking_id
    }

    /// Get the actual session start time.
    pub fn actual_session_start(&self) -> &str {
        &self.actual_session_start
    }

    /// Get the actual session end time.
    pub fn actual_session_end(&self) -> &str {
        &self.actual_session_end
    }

    /// Get the actual duration in minutes.
    pub fn actual_duration_minutes(&self) -> u32 {
        self.actual_duration_minutes
    }

    /// Check if line work was completed.
    pub fn line_work_completed(&self) -> bool {
        self.line_work_completed
    }

    /// Check if shading was completed.
    pub fn shading_completed(&self) -> bool {
        self.shading_completed
    }

    /// Check if color work was completed.
    pub fn color_work_completed(&self) -> bool {
        self.color_work_completed
    }

    /// Get the ink saturation visual descriptor.
    pub fn ink_saturation_visual(&self) -> &InkSaturation {
        &self.ink_saturation_visual
    }

    /// Get the line quality assessment.
    pub fn line_quality(&self) -> &LineQuality {
        &self.line_quality
    }

    /// Check if the design matched the result.
    pub fn design_match(&self) -> bool {
        self.design_match
    }

    /// Get the deviations from plan.
    pub fn deviations_from_plan(&self) -> &[String] {
        &self.deviations_from_plan
    }

    /// Get the number of needle changes.
    pub fn needle_changes(&self) -> u32 {
        self.needle_changes
    }

    /// Get the voltage adjustments.
    pub fn voltage_adjustments(&self) -> &[String] {
        &self.voltage_adjustments
    }

    /// Get the customer tolerance level.
    pub fn customer_tolerance(&self) -> &CustomerTolerance {
        &self.customer_tolerance
    }

    /// Get the artist notes.
    pub fn artist_notes(&self) -> &str {
        &self.artist_notes
    }

    /// Get the number of photos taken.
    pub fn photos_taken(&self) -> u32 {
        self.photos_taken
    }

    /// Get the creation timestamp.
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}

/// Validate ISO 8601 timestamp format and optionally that it's in the past.
/// Hardcoded current time: 2026-07-31T00:00:00Z
fn validate_iso8601_time(timestamp: &str, must_be_past: bool) -> Result<(), String> {
    // Basic ISO 8601 format check: YYYY-MM-DDTHH:MM:SSZ or similar
    if timestamp.len() < 19 {
        return Err(format!("Timestamp too short: {}", timestamp));
    }

    // Simple check: should have T separating date and time
    if !timestamp.contains('T') {
        return Err(format!("Invalid ISO 8601 format: {}", timestamp));
    }

    // Check for required colons in time portion
    let colon_count = timestamp.matches(':').count();
    if colon_count < 2 {
        return Err(format!("Invalid ISO 8601 format: {}", timestamp));
    }

    // Extract parts and do basic validation
    let parts: Vec<&str> = timestamp.split('T').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid ISO 8601 format: {}", timestamp));
    }

    // Validate date part (YYYY-MM-DD)
    let date_parts: Vec<&str> = parts[0].split('-').collect();
    if date_parts.len() != 3 {
        return Err(format!("Invalid date format: {}", parts[0]));
    }

    for (i, part) in date_parts.iter().enumerate() {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("Invalid date component: {}", part));
        }
        let val: u32 = part.parse().map_err(|_| "Invalid numeric date component")?;
        match i {
            0 => {
                if !(1900..=2100).contains(&val) {
                    return Err(format!("Year out of reasonable range: {}", val));
                }
            }
            1 => {
                if !(1..=12).contains(&val) {
                    return Err(format!("Month out of range: {}", val));
                }
            }
            2 => {
                if !(1..=31).contains(&val) {
                    return Err(format!("Day out of range: {}", val));
                }
            }
            _ => {}
        }
    }

    // Check if timestamp is in the past (if required)
    if must_be_past {
        // Hardcoded current time: 2026-07-31T00:00:00Z
        let current_time = "2026-07-31T00:00:00Z";
        if timestamp >= current_time {
            return Err(format!("Timestamp must be in the past: {}", timestamp));
        }
    }

    Ok(())
}

/// Calculate duration in minutes between two ISO 8601 timestamps.
/// SessionExecution must complete within the same day (YYYY-MM-DD).
fn calculate_duration_minutes(start: &str, end: &str) -> Result<u32, String> {
    // Split by T to separate date and time
    let start_parts: Vec<&str> = start.split('T').collect();
    let end_parts: Vec<&str> = end.split('T').collect();

    if start_parts.len() < 2 || end_parts.len() < 2 {
        return Err("Invalid timestamp format".to_string());
    }

    // Extract and compare dates (YYYY-MM-DD)
    let start_date = start_parts[0];
    let end_date = end_parts[0];

    if start_date != end_date {
        return Err("SessionExecution must complete within same day".to_string());
    }

    // Parse start time (HH:MM:SS or HH:MM:SSZ)
    let start_time = start_parts[1].trim_end_matches('Z');
    let start_time_parts: Vec<&str> = start_time.split(':').collect();
    if start_time_parts.len() < 2 {
        return Err("Invalid start time format".to_string());
    }
    let start_hour: u32 = start_time_parts[0].parse().map_err(|_| "Invalid start hour")?;
    let start_minute: u32 = start_time_parts[1].parse().map_err(|_| "Invalid start minute")?;

    // Parse end time
    let end_time = end_parts[1].trim_end_matches('Z');
    let end_time_parts: Vec<&str> = end_time.split(':').collect();
    if end_time_parts.len() < 2 {
        return Err("Invalid end time format".to_string());
    }
    let end_hour: u32 = end_time_parts[0].parse().map_err(|_| "Invalid end hour")?;
    let end_minute: u32 = end_time_parts[1].parse().map_err(|_| "Invalid end minute")?;

    // Calculate duration within the same day
    let start_total_minutes = start_hour * 60 + start_minute;
    let end_total_minutes = end_hour * 60 + end_minute;

    if end_total_minutes < start_total_minutes {
        return Err("End time is before start time".to_string());
    }

    Ok(end_total_minutes - start_total_minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_valid_execution() -> Result<SessionExecution, SessionExecutionError> {
        SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            2,
            vec![],
            CustomerTolerance::Good,
            "Smooth session, customer handled well.".to_string(),
            8,
        )
    }

    #[test]
    fn test_valid_execution() {
        let result = create_valid_execution();
        assert!(result.is_ok());
        let exec = result.unwrap();
        assert_eq!(exec.id(), "exec_001");
        assert_eq!(exec.actual_duration_minutes(), 90);
        assert!(exec.line_work_completed());
        assert!(exec.shading_completed());
        assert!(!exec.color_work_completed());
        assert!(exec.design_match());
    }

    #[test]
    fn test_partial_execution_line_only() {
        let result = SessionExecution::new(
            "exec_002".to_string(),
            "arrival_002".to_string(),
            "plan_002".to_string(),
            "booking_002".to_string(),
            "2026-07-30T10:00:00Z".to_string(),
            "2026-07-30T11:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Light,
            LineQuality::Uneven,
            false,
            vec!["Customer requested early stop".to_string()],
            1,
            vec![],
            CustomerTolerance::Struggled,
            "Customer had low pain tolerance. Halted after linework.".to_string(),
            3,
        );
        assert!(result.is_ok());
        let exec = result.unwrap();
        assert!(exec.line_work_completed());
        assert!(!exec.shading_completed());
    }

    #[test]
    fn test_partial_execution_color_only() {
        let result = SessionExecution::new(
            "exec_003".to_string(),
            "arrival_003".to_string(),
            "plan_003".to_string(),
            "booking_003".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T16:00:00Z".to_string(),
            120,
            false,
            false,
            true,
            InkSaturation::Heavy,
            LineQuality::Perfect,
            true,
            vec![],
            3,
            vec!["Increased voltage for better saturation".to_string()],
            CustomerTolerance::Excellent,
            "Touch-up session focusing on color depth.".to_string(),
            10,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap().line_work_completed());
    }

    #[test]
    fn test_no_work_completed() {
        let result = SessionExecution::new(
            "exec_004".to_string(),
            "arrival_004".to_string(),
            "plan_004".to_string(),
            "booking_004".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            false,
            false,
            false,
            InkSaturation::Light,
            LineQuality::Shaky,
            false,
            vec!["Customer no-showed".to_string()],
            0,
            vec![],
            CustomerTolerance::Moderate,
            "Session cancelled due to customer no-show.".to_string(),
            0,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::NoWorkCompleted(_) => (),
            e => panic!("Expected NoWorkCompleted, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_id() {
        let result = SessionExecution::new(
            "".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidId(_) => (),
            e => panic!("Expected InvalidId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_arrival_logic_id() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidSessionArrivalLogicId(_) => (),
            e => panic!("Expected InvalidSessionArrivalLogicId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_execution_plan_id() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidExecutionPlanId(_) => (),
            e => panic!("Expected InvalidExecutionPlanId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_session_end_before_start() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidSessionEnd(_) => (),
            e => panic!("Expected InvalidSessionEnd, got {:?}", e),
        }
    }

    #[test]
    fn test_duration_mismatch() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            45, // Should be 60 minutes
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::DurationMismatch(_) => (),
            e => panic!("Expected DurationMismatch, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_artist_notes() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:00:00Z".to_string(),
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::EmptyArtistNotes(_) => (),
            e => panic!("Expected EmptyArtistNotes, got {:?}", e),
        }
    }

    #[test]
    fn test_single_minute_session() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T14:01:00Z".to_string(),
            1,
            true,
            false,
            false,
            InkSaturation::Light,
            LineQuality::Crisp,
            true,
            vec![],
            0,
            vec![],
            CustomerTolerance::Excellent,
            "Quick touch-up.".to_string(),
            1,
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().actual_duration_minutes(), 1);
    }

    #[test]
    fn test_many_photos() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T16:00:00Z".to_string(),
            120,
            true,
            true,
            true,
            InkSaturation::Heavy,
            LineQuality::Perfect,
            true,
            vec![],
            5,
            vec![],
            CustomerTolerance::Excellent,
            "Detailed session with comprehensive documentation.".to_string(),
            42,
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().photos_taken(), 42);
    }

    #[test]
    fn test_multiple_deviations() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T16:00:00Z".to_string(),
            120,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Uneven,
            false,
            vec![
                "Customer moved unexpectedly".to_string(),
                "Had to adjust placement".to_string(),
                "Skin reaction required break".to_string(),
            ],
            3,
            vec!["Reduced voltage due to sensitivity".to_string()],
            CustomerTolerance::Moderate,
            "Session had complications requiring adjustments.".to_string(),
            12,
        );
        assert!(result.is_ok());
        let exec = result.unwrap();
        assert_eq!(exec.deviations_from_plan().len(), 3);
    }

    #[test]
    fn test_was_execution_clean_true() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Crisp,
            true,
            vec![],
            2,
            vec![],
            CustomerTolerance::Good,
            "Smooth execution as planned.".to_string(),
            8,
        );
        assert!(result.is_ok());
        assert!(result.unwrap().was_execution_clean());
    }

    #[test]
    fn test_was_execution_clean_false_with_deviations() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Crisp,
            true,
            vec!["Customer requested change".to_string()],
            2,
            vec![],
            CustomerTolerance::Good,
            "Had to adjust design midway.".to_string(),
            8,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap().was_execution_clean());
    }

    #[test]
    fn test_was_execution_clean_false_poor_quality() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Shaky,
            true,
            vec![],
            2,
            vec![],
            CustomerTolerance::Good,
            "Lines came out shaky due to equipment issue.".to_string(),
            8,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap().was_execution_clean());
    }

    #[test]
    fn test_was_execution_clean_false_overworked() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Overworked,
            LineQuality::Crisp,
            true,
            vec![],
            2,
            vec![],
            CustomerTolerance::Good,
            "Applied too much ink; may need touch-up.".to_string(),
            8,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap().was_execution_clean());
    }

    #[test]
    fn test_was_execution_clean_false_no_design_match() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            false,
            InkSaturation::Medium,
            LineQuality::Crisp,
            false, // No design match
            vec![],
            2,
            vec![],
            CustomerTolerance::Good,
            "Result doesn't match original design.".to_string(),
            8,
        );
        assert!(result.is_ok());
        assert!(!result.unwrap().was_execution_clean());
    }

    #[test]
    fn test_work_scope_summary() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T15:30:00Z".to_string(),
            90,
            true,
            true,
            true,
            InkSaturation::Heavy,
            LineQuality::Perfect,
            true,
            vec![],
            2,
            vec![],
            CustomerTolerance::Excellent,
            "Complete session.".to_string(),
            15,
        );
        assert!(result.is_ok());
        let exec = result.unwrap();
        let summary = exec.work_scope_summary();
        assert!(summary.contains("line work"));
        assert!(summary.contains("shading"));
        assert!(summary.contains("color"));
    }

    #[test]
    fn test_get_summary() {
        let result = create_valid_execution();
        assert!(result.is_ok());
        let exec = result.unwrap();
        let summary = exec.get_summary();
        assert!(summary.contains("Clean execution"));
        assert!(summary.contains("90 minutes"));
        assert!(summary.contains("good"));
    }

    #[test]
    fn test_immutability() {
        let exec = create_valid_execution().unwrap();
        let id1 = exec.id().to_string();
        let id2 = exec.id().to_string();
        assert_eq!(id1, id2);
        assert_eq!(exec.actual_duration_minutes(), 90);
    }

    #[test]
    fn test_determinism() {
        let exec1 = create_valid_execution().unwrap();
        let exec2 = create_valid_execution().unwrap();
        assert_eq!(exec1.id(), exec2.id());
        assert_eq!(exec1.created_at(), exec2.created_at());
    }

    #[test]
    fn test_ink_saturation_parse() {
        assert!(InkSaturation::parse("light").is_ok());
        assert!(InkSaturation::parse("medium").is_ok());
        assert!(InkSaturation::parse("heavy").is_ok());
        assert!(InkSaturation::parse("overworked").is_ok());
        assert!(InkSaturation::parse("3").is_ok());
        assert!(InkSaturation::parse("invalid").is_err());
        assert!(InkSaturation::parse("6").is_err()); // Out of range
    }

    #[test]
    fn test_line_quality_parse() {
        assert!(LineQuality::parse("shaky").is_ok());
        assert!(LineQuality::parse("uneven").is_ok());
        assert!(LineQuality::parse("clean").is_ok());
        assert!(LineQuality::parse("crisp").is_ok());
        assert!(LineQuality::parse("perfect").is_ok());
        assert!(LineQuality::parse("2").is_ok());
        assert!(LineQuality::parse("invalid").is_err());
    }

    #[test]
    fn test_customer_tolerance_parse() {
        assert!(CustomerTolerance::parse("excellent").is_ok());
        assert!(CustomerTolerance::parse("good").is_ok());
        assert!(CustomerTolerance::parse("moderate").is_ok());
        assert!(CustomerTolerance::parse("struggled").is_ok());
        assert!(CustomerTolerance::parse("intense").is_ok());
        assert!(CustomerTolerance::parse("invalid").is_err());
    }

    #[test]
    fn test_all_quality_levels() {
        for level in &[
            LineQuality::Shaky,
            LineQuality::Uneven,
            LineQuality::Clean,
            LineQuality::Crisp,
            LineQuality::Perfect,
            LineQuality::Numeric(1),
            LineQuality::Numeric(3),
            LineQuality::Numeric(5),
        ] {
            let result = SessionExecution::new(
                "exec_001".to_string(),
                "arrival_001".to_string(),
                "plan_001".to_string(),
                "booking_001".to_string(),
                "2026-07-30T14:00:00Z".to_string(),
                "2026-07-30T15:00:00Z".to_string(),
                60,
                true,
                false,
                false,
                InkSaturation::Medium,
                level.clone(),
                true,
                vec![],
                1,
                vec![],
                CustomerTolerance::Good,
                "Test notes.".to_string(),
                5,
            );
            assert!(result.is_ok(), "Failed for quality level {:?}", level);
        }
    }

    #[test]
    fn test_all_saturation_levels() {
        for level in &[
            InkSaturation::Light,
            InkSaturation::Medium,
            InkSaturation::Heavy,
            InkSaturation::Overworked,
            InkSaturation::Numeric(1),
            InkSaturation::Numeric(3),
            InkSaturation::Numeric(5),
        ] {
            let result = SessionExecution::new(
                "exec_001".to_string(),
                "arrival_001".to_string(),
                "plan_001".to_string(),
                "booking_001".to_string(),
                "2026-07-30T14:00:00Z".to_string(),
                "2026-07-30T15:00:00Z".to_string(),
                60,
                true,
                false,
                false,
                level.clone(),
                LineQuality::Clean,
                true,
                vec![],
                1,
                vec![],
                CustomerTolerance::Good,
                "Test notes.".to_string(),
                5,
            );
            assert!(result.is_ok(), "Failed for saturation level {:?}", level);
        }
    }

    #[test]
    fn test_edge_case_many_needle_changes() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-30T14:00:00Z".to_string(),
            "2026-07-30T18:00:00Z".to_string(),
            240,
            true,
            true,
            true,
            InkSaturation::Heavy,
            LineQuality::Perfect,
            true,
            vec![],
            25,
            vec!["Changed needles frequently for detail work".to_string()],
            CustomerTolerance::Excellent,
            "Long session with extensive needle changes for fine detail.".to_string(),
            85,
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().needle_changes(), 25);
    }

    #[test]
    fn test_future_timestamp_rejected() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-31T12:00:00Z".to_string(), // Future timestamp (current time is 2026-07-31T00:00:00Z)
            "2026-07-31T13:00:00Z".to_string(), // Also in future
            60,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::InvalidSessionStart(msg) => {
                assert!(msg.contains("must be in the past"));
            }
            e => panic!("Expected InvalidSessionStart with past-ness check, got {:?}", e),
        }
    }

    #[test]
    fn test_cross_day_session_rejected() {
        let result = SessionExecution::new(
            "exec_001".to_string(),
            "arrival_001".to_string(),
            "plan_001".to_string(),
            "booking_001".to_string(),
            "2026-07-29T23:00:00Z".to_string(), // Jul 29 (past)
            "2026-07-30T00:30:00Z".to_string(), // Jul 30 (past, but different day) - crosses boundary
            90,
            true,
            false,
            false,
            InkSaturation::Medium,
            LineQuality::Clean,
            true,
            vec![],
            1,
            vec![],
            CustomerTolerance::Good,
            "Valid notes.".to_string(),
            5,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            SessionExecutionError::DurationMismatch(msg) => {
                assert!(msg.contains("must complete within same day"));
            }
            e => panic!("Expected DurationMismatch for cross-day, got {:?}", e),
        }
    }
}
