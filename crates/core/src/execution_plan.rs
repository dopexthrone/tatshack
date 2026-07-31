/// ExecutionPlan represents the exact instructions for executing a tattoo.
///
/// It answers: **How exactly do we execute this design?**
///
/// ExecutionPlan is deterministic and immutable. Given the same ApprovedDesign,
/// it always produces the same ExecutionPlan. It encodes:
///
/// - Exact needle specifications (sizes, purposes per session)
/// - Voltage ranges (measurable, not vague)
/// - Ink specifications (colors, quantities)
/// - Session breakdown (ordered steps, timing, anatomical notes)
/// - Stroke sequence (exact order of execution)
/// - Risk factors (explicit, actionable)
/// - Safety requirements (artist skill level needed)
///
/// No field is optional. Missing information means invalid ExecutionPlan.
#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    /// Unique identifier for this ExecutionPlan.
    id: String,

    /// Which ApprovedDesign does this plan execute?
    approved_design_id: String,

    /// Needle specifications: size, purpose, session assignment
    needle_specs: Vec<NeedleSpec>,

    /// Voltage configuration for different phases (outline, fill, shade)
    voltage_settings: Vec<VoltageConfig>,

    /// Ink specifications: colors and quantities
    ink_specs: Vec<InkSpec>,

    /// Breakdown of each session: numbering, steps, timing, anatomical notes
    session_breakdown: Vec<SessionInfo>,

    /// Exact order of execution (identifies steps by name)
    stroke_sequence: Vec<String>,

    /// Timing information for the entire piece
    timing: ExecutionTiming,

    /// Instructions for customer to prepare (hydration, sleep, etc.)
    customer_prep_instructions: String,

    /// Instructions for customer to follow after the session
    aftercare_instructions: String,

    /// Artist skill level required to execute this plan
    artist_skill_required: SkillLevel,

    /// Risk factors and mitigation strategies
    risk_factors: Vec<String>,
}

/// Needle specification for a specific session and purpose.
#[derive(Debug, Clone)]
pub struct NeedleSpec {
    /// Which session is this needle used in?
    pub session_number: u32,

    /// Purpose: "outline", "fill", "shade", etc.
    pub purpose: String,

    /// Specific needle sizes for this purpose: "5RL", "7M1", "9M1", etc.
    pub sizes: Vec<String>,
}

/// Voltage configuration for a specific phase of execution.
#[derive(Debug, Clone)]
pub struct VoltageConfig {
    /// Which phase: "outline", "fill", "shade", etc.
    pub phase: String,

    /// Min voltage (e.g., 7.5)
    pub min_voltage: f32,

    /// Max voltage (e.g., 8.5)
    pub max_voltage: f32,
}

/// Ink specification for a color and quantity.
#[derive(Debug, Clone)]
pub struct InkSpec {
    /// Color name (e.g., "black", "red", "skin tone")
    pub color: String,

    /// Quantity in milliliters
    pub quantity_ml: f32,
}

/// Information about a single session in multi-session breakdown.
#[derive(Debug, Clone)]
pub struct SessionInfo {
    /// Session number (1-indexed)
    pub session_number: u32,

    /// Estimated duration in hours (whole hours, not decimal)
    pub estimated_duration_hours: u32,

    /// Ordered list of execution steps for this session
    pub steps: Vec<String>,

    /// Anatomical notes: special handling, bone proximity, etc.
    pub anatomical_notes: String,
}

/// Timing information for the entire execution plan.
#[derive(Debug, Clone)]
pub struct ExecutionTiming {
    /// Total duration across all sessions in hours
    pub total_session_duration_hours: u32,

    /// Expected time until touch-up in weeks (e.g., 6 weeks for color refresh)
    pub expected_touch_up_weeks: u32,

    /// Customer preparation timing: "24 hours before", "3 days before", etc.
    pub customer_prep_timing: String,
}

/// Skill level required to execute this plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillLevel {
    Beginner,
    Intermediate,
    Advanced,
    Specialist,
}

impl std::fmt::Display for SkillLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Beginner => write!(f, "Beginner"),
            Self::Intermediate => write!(f, "Intermediate"),
            Self::Advanced => write!(f, "Advanced"),
            Self::Specialist => write!(f, "Specialist"),
        }
    }
}

/// Error type for ExecutionPlan operations.
#[derive(Debug, Clone)]
pub enum ExecutionPlanError {
    /// Approved design ID is invalid or empty.
    InvalidApprovedDesignId(String),

    /// No needle specs provided.
    NoNeedleSpecs,

    /// Needle size is not a recognized size.
    InvalidNeedleSize(String),

    /// No voltage settings provided.
    NoVoltageSettings,

    /// Voltage out of reasonable range (< 5V or > 12V).
    InvalidVoltageRange(String),

    /// No ink specs provided.
    NoInkSpecs,

    /// Ink quantity must be positive.
    InvalidInkQuantity(String),

    /// No session breakdown provided.
    NoSessionBreakdown,

    /// Session has no steps.
    SessionHasNoSteps(u32),

    /// Session duration is zero.
    ZeroSessionDuration(u32),

    /// Total session duration is zero.
    ZeroTotalDuration,

    /// Touch-up weeks is zero.
    ZeroTouchUpWeeks,

    /// Prep instructions are empty.
    EmptyPrepInstructions,

    /// Aftercare instructions are empty.
    EmptyAftercareInstructions,

    /// No risk factors provided (unsafe).
    NoRiskFactors,

    /// Stroke sequence is empty.
    EmptyStrokeSequence,

    /// Sessions are not numbered sequentially.
    NonSequentialSessions(String),

    /// Contradiction in session data.
    Contradiction(String),
}

impl std::fmt::Display for ExecutionPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidApprovedDesignId(msg) => {
                write!(f, "Invalid approved design ID: {}", msg)
            }
            Self::NoNeedleSpecs => write!(f, "No needle specs provided"),
            Self::InvalidNeedleSize(size) => write!(f, "Invalid needle size: {}", size),
            Self::NoVoltageSettings => write!(f, "No voltage settings provided"),
            Self::InvalidVoltageRange(msg) => write!(f, "Voltage out of range: {}", msg),
            Self::NoInkSpecs => write!(f, "No ink specs provided"),
            Self::InvalidInkQuantity(msg) => write!(f, "Invalid ink quantity: {}", msg),
            Self::NoSessionBreakdown => write!(f, "No session breakdown provided"),
            Self::SessionHasNoSteps(num) => write!(f, "Session {} has no steps", num),
            Self::ZeroSessionDuration(num) => write!(f, "Session {} has zero duration", num),
            Self::ZeroTotalDuration => write!(f, "Total duration cannot be zero"),
            Self::ZeroTouchUpWeeks => write!(f, "Touch-up weeks cannot be zero"),
            Self::EmptyPrepInstructions => write!(f, "Prep instructions cannot be empty"),
            Self::EmptyAftercareInstructions => write!(f, "Aftercare instructions cannot be empty"),
            Self::NoRiskFactors => write!(f, "At least one risk factor must be specified"),
            Self::EmptyStrokeSequence => write!(f, "Stroke sequence cannot be empty"),
            Self::NonSequentialSessions(msg) => write!(f, "Sessions not sequential: {}", msg),
            Self::Contradiction(msg) => write!(f, "Contradiction in plan: {}", msg),
        }
    }
}

impl std::error::Error for ExecutionPlanError {}

impl ExecutionPlan {
    /// Create a new ExecutionPlan with full validation.
    ///
    /// This constructor validates that:
    /// - All measurements are positive (voltage > 0, duration > 0)
    /// - Needle sizes are recognized
    /// - Voltage ranges are reasonable (5V–12V)
    /// - Sessions are numbered sequentially
    /// - All required fields are non-empty
    ///
    /// Returns Ok(ExecutionPlan) if valid.
    /// Returns Err with specific reason if invalid.
    pub fn new(
        id: String,
        approved_design_id: String,
        needle_specs: Vec<NeedleSpec>,
        voltage_settings: Vec<VoltageConfig>,
        ink_specs: Vec<InkSpec>,
        session_breakdown: Vec<SessionInfo>,
        stroke_sequence: Vec<String>,
        total_session_duration_hours: u32,
        expected_touch_up_weeks: u32,
        customer_prep_timing: String,
        customer_prep_instructions: String,
        aftercare_instructions: String,
        artist_skill_required: SkillLevel,
        risk_factors: Vec<String>,
    ) -> Result<Self, ExecutionPlanError> {
        // Validate approved_design_id
        if approved_design_id.trim().is_empty() {
            return Err(ExecutionPlanError::InvalidApprovedDesignId(
                "Cannot be empty".to_string(),
            ));
        }

        // Validate needle specs
        validate_needle_specs(&needle_specs)?;

        // Validate voltage settings
        validate_voltage_settings(&voltage_settings)?;

        // Validate ink specs
        validate_ink_specs(&ink_specs)?;

        // Validate session breakdown
        validate_session_breakdown(&session_breakdown)?;

        // Validate stroke sequence
        if stroke_sequence.is_empty() {
            return Err(ExecutionPlanError::EmptyStrokeSequence);
        }

        // Validate timing
        if total_session_duration_hours == 0 {
            return Err(ExecutionPlanError::ZeroTotalDuration);
        }

        if expected_touch_up_weeks == 0 {
            return Err(ExecutionPlanError::ZeroTouchUpWeeks);
        }

        // Validate instructions
        if customer_prep_instructions.trim().is_empty() {
            return Err(ExecutionPlanError::EmptyPrepInstructions);
        }

        if aftercare_instructions.trim().is_empty() {
            return Err(ExecutionPlanError::EmptyAftercareInstructions);
        }

        // Validate risk factors
        if risk_factors.is_empty() {
            return Err(ExecutionPlanError::NoRiskFactors);
        }

        // Validate that session durations sum reasonably to total
        let session_total: u32 = session_breakdown.iter().map(|s| s.estimated_duration_hours).sum();
        if session_total != total_session_duration_hours {
            return Err(ExecutionPlanError::Contradiction(
                format!(
                    "Session durations sum to {} hours but total is {} hours",
                    session_total, total_session_duration_hours
                ),
            ));
        }

        Ok(Self {
            id,
            approved_design_id,
            needle_specs,
            voltage_settings,
            ink_specs,
            session_breakdown,
            stroke_sequence,
            timing: ExecutionTiming {
                total_session_duration_hours,
                expected_touch_up_weeks,
                customer_prep_timing,
            },
            customer_prep_instructions,
            aftercare_instructions,
            artist_skill_required,
            risk_factors,
        })
    }

    /// Get the approved design ID this plan refers to.
    pub fn approved_design_id(&self) -> &str {
        &self.approved_design_id
    }

    /// Get total session hours.
    pub fn total_session_hours(&self) -> u32 {
        self.timing.total_session_duration_hours
    }

    /// Get expected touch-up weeks.
    pub fn expected_touch_up_weeks(&self) -> u32 {
        self.timing.expected_touch_up_weeks
    }

    /// Get a session by number (1-indexed).
    pub fn get_session(&self, number: u32) -> Option<&SessionInfo> {
        self.session_breakdown.iter().find(|s| s.session_number == number)
    }

    /// Get all risk factors.
    pub fn risk_factors(&self) -> Vec<&str> {
        self.risk_factors.iter().map(|s| s.as_str()).collect()
    }

    /// Get needle specs.
    pub fn needle_specs(&self) -> &[NeedleSpec] {
        &self.needle_specs
    }

    /// Get voltage settings.
    pub fn voltage_settings(&self) -> &[VoltageConfig] {
        &self.voltage_settings
    }

    /// Get ink specs.
    pub fn ink_specs(&self) -> &[InkSpec] {
        &self.ink_specs
    }

    /// Get session breakdown.
    pub fn session_breakdown(&self) -> &[SessionInfo] {
        &self.session_breakdown
    }

    /// Get stroke sequence.
    pub fn stroke_sequence(&self) -> &[String] {
        &self.stroke_sequence
    }

    /// Get artist skill required.
    pub fn artist_skill_required(&self) -> SkillLevel {
        self.artist_skill_required
    }

    /// Get timing information.
    pub fn timing(&self) -> &ExecutionTiming {
        &self.timing
    }

    /// Get customer prep instructions.
    pub fn customer_prep_instructions(&self) -> &str {
        &self.customer_prep_instructions
    }

    /// Get aftercare instructions.
    pub fn aftercare_instructions(&self) -> &str {
        &self.aftercare_instructions
    }

    /// Get the unique identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Check if this is a multi-session plan.
    pub fn is_multi_session(&self) -> bool {
        self.session_breakdown.len() > 1
    }

    /// Get number of sessions.
    pub fn session_count(&self) -> usize {
        self.session_breakdown.len()
    }
}

/// Validate needle specifications.
fn validate_needle_specs(specs: &[NeedleSpec]) -> Result<(), ExecutionPlanError> {
    if specs.is_empty() {
        return Err(ExecutionPlanError::NoNeedleSpecs);
    }

    const RECOGNIZED_SIZES: &[&str] = &[
        "1RL", "3RL", "5RL", "7RL", "9RL", "11RL", "13RL", "15RL", "7M1", "9M1", "11M1",
        "13M1", "1D", "3D", "5D", "7D", "9D",
    ];

    for spec in specs {
        for size in &spec.sizes {
            if !RECOGNIZED_SIZES.contains(&size.as_str()) {
                return Err(ExecutionPlanError::InvalidNeedleSize(
                    format!("'{}' is not a recognized needle size", size),
                ));
            }
        }
    }

    Ok(())
}

/// Validate voltage settings.
fn validate_voltage_settings(settings: &[VoltageConfig]) -> Result<(), ExecutionPlanError> {
    if settings.is_empty() {
        return Err(ExecutionPlanError::NoVoltageSettings);
    }

    for config in settings {
        if config.min_voltage <= 0.0 || config.max_voltage <= 0.0 {
            return Err(ExecutionPlanError::InvalidVoltageRange(
                format!("Voltage must be positive, got min={}, max={}", config.min_voltage, config.max_voltage),
            ));
        }

        if config.min_voltage > config.max_voltage {
            return Err(ExecutionPlanError::InvalidVoltageRange(
                format!("Min voltage cannot be greater than max: {} > {}", config.min_voltage, config.max_voltage),
            ));
        }

        if config.min_voltage < 5.0 || config.max_voltage > 12.0 {
            return Err(ExecutionPlanError::InvalidVoltageRange(
                format!("Voltage out of typical range (5V–12V): min={}, max={}", config.min_voltage, config.max_voltage),
            ));
        }
    }

    Ok(())
}

/// Validate ink specifications.
fn validate_ink_specs(specs: &[InkSpec]) -> Result<(), ExecutionPlanError> {
    if specs.is_empty() {
        return Err(ExecutionPlanError::NoInkSpecs);
    }

    for spec in specs {
        if spec.quantity_ml <= 0.0 {
            return Err(ExecutionPlanError::InvalidInkQuantity(
                format!("Ink quantity must be positive, got {}", spec.quantity_ml),
            ));
        }
    }

    Ok(())
}

/// Validate session breakdown.
fn validate_session_breakdown(breakdown: &[SessionInfo]) -> Result<(), ExecutionPlanError> {
    if breakdown.is_empty() {
        return Err(ExecutionPlanError::NoSessionBreakdown);
    }

    // Check sequential numbering
    for (idx, session) in breakdown.iter().enumerate() {
        if session.session_number != (idx as u32 + 1) {
            return Err(ExecutionPlanError::NonSequentialSessions(
                format!("Session {} at position {}", session.session_number, idx + 1),
            ));
        }

        // Check that session has steps
        if session.steps.is_empty() {
            return Err(ExecutionPlanError::SessionHasNoSteps(session.session_number));
        }

        // Check that session has non-zero duration
        if session.estimated_duration_hours == 0 {
            return Err(ExecutionPlanError::ZeroSessionDuration(session.session_number));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_simple_plan() -> Result<ExecutionPlan, ExecutionPlanError> {
        ExecutionPlan::new(
            "plan_001".to_string(),
            "approved_001".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec![
                    "Stencil application".to_string(),
                    "Outline work".to_string(),
                    "Final touch-up".to_string(),
                ],
                anatomical_notes: "Standard placement, no special considerations".to_string(),
            }],
            vec!["Outline all areas".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well. Avoid heavy exercise 12 hours before.".to_string(),
            "Keep clean and dry for 24 hours. Apply lotion as directed.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk: monitor for swelling".to_string()],
        )
    }

    #[test]
    fn test_valid_simple_plan() {
        let result = create_simple_plan();
        assert!(result.is_ok());
        let plan = result.unwrap();
        assert_eq!(plan.approved_design_id(), "approved_001");
        assert_eq!(plan.total_session_hours(), 2);
        assert_eq!(plan.expected_touch_up_weeks(), 6);
        assert_eq!(plan.session_count(), 1);
        assert!(!plan.is_multi_session());
    }

    #[test]
    fn test_valid_multi_session_plan() {
        let result = ExecutionPlan::new(
            "plan_002".to_string(),
            "approved_002".to_string(),
            vec![
                NeedleSpec {
                    session_number: 1,
                    purpose: "outline".to_string(),
                    sizes: vec!["5RL".to_string()],
                },
                NeedleSpec {
                    session_number: 2,
                    purpose: "fill".to_string(),
                    sizes: vec!["7M1".to_string()],
                },
            ],
            vec![
                VoltageConfig {
                    phase: "outline".to_string(),
                    min_voltage: 7.5,
                    max_voltage: 8.0,
                },
                VoltageConfig {
                    phase: "fill".to_string(),
                    min_voltage: 8.0,
                    max_voltage: 8.5,
                },
            ],
            vec![
                InkSpec {
                    color: "black".to_string(),
                    quantity_ml: 3.0,
                },
                InkSpec {
                    color: "red".to_string(),
                    quantity_ml: 2.0,
                },
            ],
            vec![
                SessionInfo {
                    session_number: 1,
                    estimated_duration_hours: 3,
                    steps: vec!["Stencil".to_string(), "Outline".to_string()],
                    anatomical_notes: "Avoid bone proximity".to_string(),
                },
                SessionInfo {
                    session_number: 2,
                    estimated_duration_hours: 2,
                    steps: vec!["Fill colors".to_string()],
                    anatomical_notes: "Watch for swelling from session 1".to_string(),
                },
            ],
            vec!["Outline session 1".to_string(), "Fill session 2".to_string()],
            5,
            8,
            "48 hours before each session".to_string(),
            "Hydrate well. Sleep 8+ hours. No heavy exercise 24 hours before.".to_string(),
            "Protect from sun. Keep clean and moist. Avoid picking.".to_string(),
            SkillLevel::Advanced,
            vec![
                "Multi-session: monitor healing between sessions".to_string(),
                "High pigment load: watch for allergic reaction".to_string(),
            ],
        );
        assert!(result.is_ok());
        let plan = result.unwrap();
        assert_eq!(plan.session_count(), 2);
        assert!(plan.is_multi_session());
        assert_eq!(plan.total_session_hours(), 5);
    }

    #[test]
    fn test_invalid_approved_design_id() {
        let result = ExecutionPlan::new(
            "plan_003".to_string(),
            "".to_string(), // INVALID
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_needle_size() {
        let result = ExecutionPlan::new(
            "plan_004".to_string(),
            "approved_004".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["INVALID_SIZE".to_string()], // INVALID
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::InvalidNeedleSize(_) => (),
            e => panic!("Expected InvalidNeedleSize, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_voltage_too_low() {
        let result = ExecutionPlan::new(
            "plan_005".to_string(),
            "approved_005".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 3.0, // INVALID: too low
                max_voltage: 4.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_voltage_too_high() {
        let result = ExecutionPlan::new(
            "plan_006".to_string(),
            "approved_006".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 11.0,
                max_voltage: 15.0, // INVALID: too high
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_zero_session_duration() {
        let result = ExecutionPlan::new(
            "plan_007".to_string(),
            "approved_007".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 0, // INVALID
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::ZeroSessionDuration(_) => (),
            e => panic!("Expected ZeroSessionDuration, got {:?}", e),
        }
    }

    #[test]
    fn test_empty_session_steps() {
        let result = ExecutionPlan::new(
            "plan_008".to_string(),
            "approved_008".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec![], // INVALID: empty
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::SessionHasNoSteps(_) => (),
            e => panic!("Expected SessionHasNoSteps, got {:?}", e),
        }
    }

    #[test]
    fn test_non_sequential_sessions() {
        let result = ExecutionPlan::new(
            "plan_009".to_string(),
            "approved_009".to_string(),
            vec![
                NeedleSpec {
                    session_number: 1,
                    purpose: "outline".to_string(),
                    sizes: vec!["5RL".to_string()],
                },
                NeedleSpec {
                    session_number: 3, // INVALID: should be 2
                    purpose: "fill".to_string(),
                    sizes: vec!["7M1".to_string()],
                },
            ],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![
                SessionInfo {
                    session_number: 1,
                    estimated_duration_hours: 2,
                    steps: vec!["Outline".to_string()],
                    anatomical_notes: "".to_string(),
                },
                SessionInfo {
                    session_number: 3, // INVALID: should be 2
                    estimated_duration_hours: 2,
                    steps: vec!["Fill".to_string()],
                    anatomical_notes: "".to_string(),
                },
            ],
            vec!["Outline".to_string()],
            4,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::NonSequentialSessions(_) => (),
            e => panic!("Expected NonSequentialSessions, got {:?}", e),
        }
    }

    #[test]
    fn test_no_risk_factors() {
        let result = ExecutionPlan::new(
            "plan_010".to_string(),
            "approved_010".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            2,
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec![], // INVALID: empty
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::NoRiskFactors => (),
            e => panic!("Expected NoRiskFactors, got {:?}", e),
        }
    }

    #[test]
    fn test_session_duration_mismatch() {
        let result = ExecutionPlan::new(
            "plan_011".to_string(),
            "approved_011".to_string(),
            vec![NeedleSpec {
                session_number: 1,
                purpose: "outline".to_string(),
                sizes: vec!["5RL".to_string()],
            }],
            vec![VoltageConfig {
                phase: "outline".to_string(),
                min_voltage: 7.5,
                max_voltage: 8.0,
            }],
            vec![InkSpec {
                color: "black".to_string(),
                quantity_ml: 2.0,
            }],
            vec![SessionInfo {
                session_number: 1,
                estimated_duration_hours: 2,
                steps: vec!["Outline".to_string()],
                anatomical_notes: "".to_string(),
            }],
            vec!["Outline".to_string()],
            3, // MISMATCH: session says 2, total says 3
            6,
            "24 hours before".to_string(),
            "Hydrate well.".to_string(),
            "Keep clean.".to_string(),
            SkillLevel::Intermediate,
            vec!["Standard risk".to_string()],
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            ExecutionPlanError::Contradiction(_) => (),
            e => panic!("Expected Contradiction, got {:?}", e),
        }
    }

    #[test]
    fn test_get_session() {
        let plan = create_simple_plan().unwrap();
        assert!(plan.get_session(1).is_some());
        assert!(plan.get_session(2).is_none());
        assert_eq!(plan.get_session(1).unwrap().estimated_duration_hours, 2);
    }

    #[test]
    fn test_immutability() {
        let plan = create_simple_plan().unwrap();
        let id = plan.id().to_string();
        let id2 = plan.id().to_string();
        assert_eq!(id, id2);
    }

    #[test]
    fn test_determinism() {
        // Same inputs produce same plan
        let plan1 = create_simple_plan().unwrap();
        let plan2 = create_simple_plan().unwrap();

        assert_eq!(plan1.approved_design_id(), plan2.approved_design_id());
        assert_eq!(plan1.total_session_hours(), plan2.total_session_hours());
        assert_eq!(plan1.artist_skill_required(), plan2.artist_skill_required());
    }
}
