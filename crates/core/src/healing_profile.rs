/// HealingProfile: Immutable audit trail of tattoo healing progression over time.
///
/// It answers: **How is the tattoo healing over time? What's the progression?**
///
/// HealingProfile is an immutable time-series record that tracks healing observations
/// from session completion through full healing maturation. Each observation appends;
/// nothing is modified. This entity serves as the authoritative healing trajectory
/// for quality assessment, complication detection, and touch-up planning.
///
/// Completeness Rules:
/// - session_result_id must be non-empty
/// - booking_id must be non-empty
/// - created_at is hardcoded (ISO 8601)
/// - healing_observations can start empty (no observations yet)
/// - Each observation must be valid before appending
/// - Immutable after creation
use std::fmt;

/// Describes the stage of tattoo healing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealingStage {
    /// 0-3 days: raw, bleeding possible
    Initial,
    /// 3-7 days: maximum scab formation
    PeakScabbing,
    /// 7-14 days: scabs falling off
    Peeling,
    /// 14-30 days: scar tissue maturing
    ScarFormation,
    /// 1-3 months: colors settling
    Maturation,
    /// Fully healed, ready for touch-up assessment
    Healed,
}

impl fmt::Display for HealingStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealingStage::Initial => write!(f, "Initial"),
            HealingStage::PeakScabbing => write!(f, "PeakScabbing"),
            HealingStage::Peeling => write!(f, "Peeling"),
            HealingStage::ScarFormation => write!(f, "ScarFormation"),
            HealingStage::Maturation => write!(f, "Maturation"),
            HealingStage::Healed => write!(f, "Healed"),
        }
    }
}

impl HealingStage {
    /// Parse healing stage from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "initial" => Ok(HealingStage::Initial),
            "peakscabbing" | "peak_scabbing" => Ok(HealingStage::PeakScabbing),
            "peeling" => Ok(HealingStage::Peeling),
            "scarformation" | "scar_formation" => Ok(HealingStage::ScarFormation),
            "maturation" => Ok(HealingStage::Maturation),
            "healed" => Ok(HealingStage::Healed),
            other => Err(format!("Invalid healing stage: {}", other)),
        }
    }
}

/// Records a single healing observation at a point in time.
#[derive(Debug, Clone)]
pub struct HealingObservation {
    /// ISO 8601 date when this observation was recorded
    observation_date: String,
    /// Days since the session
    days_post_session: u32,
    /// Current healing stage
    stage: HealingStage,
    /// Is scabbing visible?
    scabbing_visible: bool,
    /// Redness level: none/mild/moderate/intense
    redness_level: String,
    /// Is there swelling?
    swelling: bool,
    /// Itching level: none/mild/moderate/intense
    itching_level: String,
    /// Is it weeping or bleeding?
    weeping: bool,
    /// List of complications observed
    complications: Vec<String>,
    /// Was a photo taken?
    photo_taken: bool,
    /// Customer's report of healing
    customer_notes: String,
}

impl HealingObservation {
    /// Create a new healing observation with validation.
    pub fn new(
        observation_date: String,
        days_post_session: u32,
        stage: HealingStage,
        scabbing_visible: bool,
        redness_level: String,
        swelling: bool,
        itching_level: String,
        weeping: bool,
        complications: Vec<String>,
        photo_taken: bool,
        customer_notes: String,
    ) -> Result<Self, HealingProfileError> {
        // Validate observation date
        validate_iso8601_date(&observation_date)?;

        // Validate redness level
        let redness_lower = redness_level.trim().to_lowercase();
        if !["none", "mild", "moderate", "intense"].contains(&redness_lower.as_str()) {
            return Err(HealingProfileError::ObservationValidationError(
                format!(
                    "Redness level must be none/mild/moderate/intense, got: {}",
                    redness_level
                ),
            ));
        }

        // Validate itching level
        let itching_lower = itching_level.trim().to_lowercase();
        if !["none", "mild", "moderate", "intense"].contains(&itching_lower.as_str()) {
            return Err(HealingProfileError::ObservationValidationError(
                format!(
                    "Itching level must be none/mild/moderate/intense, got: {}",
                    itching_level
                ),
            ));
        }

        Ok(Self {
            observation_date,
            days_post_session,
            stage,
            scabbing_visible,
            redness_level,
            swelling,
            itching_level,
            weeping,
            complications,
            photo_taken,
            customer_notes,
        })
    }

    /// Get observation date.
    pub fn observation_date(&self) -> &str {
        &self.observation_date
    }

    /// Get days post session.
    pub fn days_post_session(&self) -> u32 {
        self.days_post_session
    }

    /// Get healing stage.
    pub fn stage(&self) -> HealingStage {
        self.stage
    }

    /// Is scabbing visible?
    pub fn scabbing_visible(&self) -> bool {
        self.scabbing_visible
    }

    /// Get redness level.
    pub fn redness_level(&self) -> &str {
        &self.redness_level
    }

    /// Is there swelling?
    pub fn swelling(&self) -> bool {
        self.swelling
    }

    /// Get itching level.
    pub fn itching_level(&self) -> &str {
        &self.itching_level
    }

    /// Is it weeping?
    pub fn weeping(&self) -> bool {
        self.weeping
    }

    /// Get complications list.
    pub fn complications(&self) -> &[String] {
        &self.complications
    }

    /// Was a photo taken?
    pub fn photo_taken(&self) -> bool {
        self.photo_taken
    }

    /// Get customer notes.
    pub fn customer_notes(&self) -> &str {
        &self.customer_notes
    }
}

/// HealingProfile: Immutable record of healing progression.
#[derive(Debug, Clone)]
pub struct HealingProfile {
    /// Unique profile ID
    id: String,

    /// Reference to SessionResult
    session_result_id: String,

    /// Reference to booking
    booking_id: String,

    /// Hardcoded creation timestamp (ISO 8601)
    created_at: String,

    /// Append-only list of healing observations
    healing_observations: Vec<HealingObservation>,
}

/// Error type for HealingProfile operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealingProfileError {
    /// Profile ID is empty or invalid
    InvalidProfileId(String),

    /// Session result ID is empty or invalid
    InvalidSessionResultId(String),

    /// Booking ID is empty or invalid
    InvalidBookingId(String),

    /// Observation validation failed
    ObservationValidationError(String),
}

impl fmt::Display for HealingProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HealingProfileError::InvalidProfileId(msg) => write!(f, "InvalidProfileId: {}", msg),
            HealingProfileError::InvalidSessionResultId(msg) => {
                write!(f, "InvalidSessionResultId: {}", msg)
            }
            HealingProfileError::InvalidBookingId(msg) => write!(f, "InvalidBookingId: {}", msg),
            HealingProfileError::ObservationValidationError(msg) => {
                write!(f, "ObservationValidationError: {}", msg)
            }
        }
    }
}

impl std::error::Error for HealingProfileError {}

/// Helper to validate ISO 8601 date format (YYYY-MM-DD).
fn validate_iso8601_date(date_str: &str) -> Result<(), HealingProfileError> {
    let trimmed = date_str.trim();
    if trimmed.len() != 10 {
        return Err(HealingProfileError::ObservationValidationError(
            format!("Date must be YYYY-MM-DD format, got: {}", date_str),
        ));
    }

    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 {
        return Err(HealingProfileError::ObservationValidationError(
            format!("Invalid date format: {}", date_str),
        ));
    }

    let year: u32 = parts[0]
        .parse()
        .map_err(|_| HealingProfileError::ObservationValidationError(
            format!("Invalid year in date: {}", date_str),
        ))?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| HealingProfileError::ObservationValidationError(
            format!("Invalid month in date: {}", date_str),
        ))?;
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| HealingProfileError::ObservationValidationError(
            format!("Invalid day in date: {}", date_str),
        ))?;

    if !(1..=12).contains(&month) {
        return Err(HealingProfileError::ObservationValidationError(
            format!("Month must be 1-12, got: {}", month),
        ));
    }

    // Validate day against calendar rules
    let max_day_for_month = if month == 2 {
        let is_leap = year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100));
        if is_leap { 29 } else { 28 }
    } else if [4, 6, 9, 11].contains(&month) {
        30
    } else {
        31
    };

    if !(1..=max_day_for_month).contains(&day) {
        return Err(HealingProfileError::ObservationValidationError(
            format!(
                "Day must be 1-{} for month {}, got: {}",
                max_day_for_month, month, day
            ),
        ));
    }

    // Reject dates >= "2026-07-31" (current time)
    if trimmed >= "2026-07-31" {
        return Err(HealingProfileError::ObservationValidationError(
            format!("Date {} is in the future or current day (past events only)", date_str),
        ));
    }

    Ok(())
}

impl HealingProfile {
    /// Create a new HealingProfile with optional initial observations.
    pub fn new(
        id: String,
        session_result_id: String,
        booking_id: String,
        healing_observations: Option<Vec<HealingObservation>>,
    ) -> Result<Self, HealingProfileError> {
        // Validate IDs
        if id.trim().is_empty() {
            return Err(HealingProfileError::InvalidProfileId(
                "Profile ID cannot be empty".to_string(),
            ));
        }

        if session_result_id.trim().is_empty() {
            return Err(HealingProfileError::InvalidSessionResultId(
                "Session result ID cannot be empty".to_string(),
            ));
        }

        if booking_id.trim().is_empty() {
            return Err(HealingProfileError::InvalidBookingId(
                "Booking ID cannot be empty".to_string(),
            ));
        }

        let observations = healing_observations.unwrap_or_default();

        Ok(Self {
            id,
            session_result_id,
            booking_id,
            created_at: "2026-07-31T00:00:00Z".to_string(),
            healing_observations: observations,
        })
    }

    /// Add a new observation and return new HealingProfile (immutable append).
    pub fn add_observation(self, observation: HealingObservation) -> Result<Self, HealingProfileError> {
        let mut new_observations = self.healing_observations.clone();
        new_observations.push(observation);

        Ok(Self {
            id: self.id,
            session_result_id: self.session_result_id,
            booking_id: self.booking_id,
            created_at: self.created_at,
            healing_observations: new_observations,
        })
    }

    /// Get the current healing stage from latest observation.
    /// Returns Initial if no observations yet.
    pub fn get_current_stage(&self) -> HealingStage {
        self.healing_observations
            .last()
            .map(|obs| obs.stage)
            .unwrap_or(HealingStage::Initial)
    }

    /// Check if any complications have been recorded.
    pub fn has_complications(&self) -> bool {
        self.healing_observations
            .iter()
            .any(|obs| !obs.complications.is_empty())
    }

    /// Get days since session based on latest observation.
    pub fn days_since_session(&self) -> u32 {
        self.healing_observations
            .last()
            .map(|obs| obs.days_post_session)
            .unwrap_or(0)
    }

    /// Get human-readable timeline summary.
    pub fn get_timeline_summary(&self) -> String {
        if self.healing_observations.is_empty() {
            return "No observations recorded yet.".to_string();
        }

        let mut summary = String::new();
        summary.push_str(&format!(
            "Healing profile started. Current stage: {}. ",
            self.get_current_stage()
        ));

        let days = self.days_since_session();
        summary.push_str(&format!("Days since session: {}. ", days));

        let num_observations = self.healing_observations.len();
        summary.push_str(&format!("{} observation(s) recorded. ", num_observations));

        if self.has_complications() {
            let comp_count: usize = self
                .healing_observations
                .iter()
                .map(|o| o.complications.len())
                .sum();
            summary.push_str(&format!("Complications detected: {}. ", comp_count));
        } else {
            summary.push_str("No complications detected. ");
        }

        let photo_count = self
            .healing_observations
            .iter()
            .filter(|o| o.photo_taken)
            .count();
        summary.push_str(&format!("Photos taken: {}.", photo_count));

        summary.trim_end().to_string()
    }

    /// Get profile ID.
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

    /// Get creation timestamp.
    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    /// Get healing observations.
    pub fn healing_observations(&self) -> &[HealingObservation] {
        &self.healing_observations
    }

    /// Get number of observations recorded.
    pub fn observation_count(&self) -> usize {
        self.healing_observations.len()
    }

    /// Get all complications across all observations.
    pub fn all_complications(&self) -> Vec<String> {
        self.healing_observations
            .iter()
            .flat_map(|obs| obs.complications.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_simple_profile() -> Result<HealingProfile, HealingProfileError> {
        HealingProfile::new(
            "profile_001".to_string(),
            "session_001".to_string(),
            "booking_001".to_string(),
            None,
        )
    }

    fn create_observation_day_1() -> Result<HealingObservation, HealingProfileError> {
        HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec![],
            true,
            "Looks raw but expected.".to_string(),
        )
    }

    fn create_observation_day_7() -> Result<HealingObservation, HealingProfileError> {
        HealingObservation::new(
            "2026-07-24".to_string(),
            7,
            HealingStage::PeakScabbing,
            true,
            "moderate".to_string(),
            false,
            "intense".to_string(),
            false,
            vec![],
            true,
            "Scabbing as expected.".to_string(),
        )
    }

    #[test]
    fn test_create_valid_empty_profile() {
        let profile = create_simple_profile();
        assert!(profile.is_ok());
        let p = profile.unwrap();
        assert_eq!(p.id(), "profile_001");
        assert_eq!(p.session_result_id(), "session_001");
        assert_eq!(p.booking_id(), "booking_001");
        assert_eq!(p.observation_count(), 0);
    }

    #[test]
    fn test_invalid_profile_id_empty() {
        let result = HealingProfile::new(
            "".to_string(),
            "session_001".to_string(),
            "booking_001".to_string(),
            None,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            HealingProfileError::InvalidProfileId(_) => (),
            e => panic!("Expected InvalidProfileId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_session_result_id_empty() {
        let result = HealingProfile::new(
            "profile_001".to_string(),
            "".to_string(),
            "booking_001".to_string(),
            None,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            HealingProfileError::InvalidSessionResultId(_) => (),
            e => panic!("Expected InvalidSessionResultId, got {:?}", e),
        }
    }

    #[test]
    fn test_invalid_booking_id_empty() {
        let result = HealingProfile::new(
            "profile_001".to_string(),
            "session_001".to_string(),
            "".to_string(),
            None,
        );
        assert!(result.is_err());
        match result.unwrap_err() {
            HealingProfileError::InvalidBookingId(_) => (),
            e => panic!("Expected InvalidBookingId, got {:?}", e),
        }
    }

    #[test]
    fn test_create_observation_valid() {
        let obs = create_observation_day_1();
        assert!(obs.is_ok());
        let o = obs.unwrap();
        assert_eq!(o.observation_date(), "2026-07-30");
        assert_eq!(o.days_post_session(), 1);
        assert_eq!(o.stage(), HealingStage::Initial);
        assert!(o.scabbing_visible());
        assert_eq!(o.redness_level(), "intense");
        assert!(o.swelling());
    }

    #[test]
    fn test_observation_invalid_redness_level() {
        let result = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "super_red".to_string(),
            true,
            "mild".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_observation_invalid_itching_level() {
        let result = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "mild".to_string(),
            true,
            "extremely_itchy".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_observation_invalid_date_future() {
        let result = HealingObservation::new(
            "2026-08-01".to_string(),
            1,
            HealingStage::Initial,
            true,
            "mild".to_string(),
            true,
            "mild".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_add_observation_immutable() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.observation_count(), 0);

        let obs = create_observation_day_1().unwrap();
        let new_profile = profile.clone().add_observation(obs).unwrap();

        // Original is unchanged
        assert_eq!(profile.observation_count(), 0);

        // New has observation
        assert_eq!(new_profile.observation_count(), 1);
    }

    #[test]
    fn test_add_multiple_observations() {
        let profile = create_simple_profile().unwrap();
        let obs1 = create_observation_day_1().unwrap();
        let profile2 = profile.add_observation(obs1).unwrap();

        let obs2 = create_observation_day_7().unwrap();
        let profile3 = profile2.add_observation(obs2).unwrap();

        assert_eq!(profile3.observation_count(), 2);
    }

    #[test]
    fn test_get_current_stage_empty() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.get_current_stage(), HealingStage::Initial);
    }

    #[test]
    fn test_get_current_stage_with_observation() {
        let profile = create_simple_profile().unwrap();
        let obs = create_observation_day_7().unwrap();
        let profile_with_obs = profile.add_observation(obs).unwrap();

        assert_eq!(profile_with_obs.get_current_stage(), HealingStage::PeakScabbing);
    }

    #[test]
    fn test_has_complications_false() {
        let profile = create_simple_profile().unwrap();
        let obs = create_observation_day_1().unwrap();
        let profile_with_obs = profile.add_observation(obs).unwrap();

        assert!(!profile_with_obs.has_complications());
    }

    #[test]
    fn test_has_complications_true() {
        let profile = create_simple_profile().unwrap();
        let obs = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec!["Infection signs".to_string()],
            true,
            "Concern noted.".to_string(),
        )
        .unwrap();
        let profile_with_obs = profile.add_observation(obs).unwrap();

        assert!(profile_with_obs.has_complications());
    }

    #[test]
    fn test_days_since_session_empty() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.days_since_session(), 0);
    }

    #[test]
    fn test_days_since_session_with_observation() {
        let profile = create_simple_profile().unwrap();
        let obs = create_observation_day_7().unwrap();
        let profile_with_obs = profile.add_observation(obs).unwrap();

        assert_eq!(profile_with_obs.days_since_session(), 7);
    }

    #[test]
    fn test_get_timeline_summary_empty() {
        let profile = create_simple_profile().unwrap();
        let summary = profile.get_timeline_summary();
        assert!(summary.contains("No observations recorded yet"));
    }

    #[test]
    fn test_get_timeline_summary_with_observations() {
        let profile = create_simple_profile().unwrap();
        let obs1 = create_observation_day_1().unwrap();
        let obs2 = create_observation_day_7().unwrap();

        let profile_with_obs = profile.add_observation(obs1).unwrap().add_observation(obs2).unwrap();
        let summary = profile_with_obs.get_timeline_summary();

        assert!(summary.contains("PeakScabbing"));
        assert!(summary.contains("2 observation(s)"));
        assert!(summary.contains("Days since session: 7"));
    }

    #[test]
    fn test_observation_with_complications() {
        let comps = vec![
            "Slight infection signs".to_string(),
            "Excessive redness".to_string(),
        ];
        let obs = HealingObservation::new(
            "2026-07-25".to_string(),
            6,
            HealingStage::PeakScabbing,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            false,
            comps.clone(),
            true,
            "Some concerns.".to_string(),
        )
        .unwrap();

        assert_eq!(obs.complications().len(), 2);
        assert_eq!(obs.complications()[0], "Slight infection signs");
    }

    #[test]
    fn test_all_complications_across_profile() {
        let profile = create_simple_profile().unwrap();

        let obs1 = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec!["Bleeding".to_string()],
            true,
            "Raw.".to_string(),
        )
        .unwrap();

        let obs2 = HealingObservation::new(
            "2026-07-25".to_string(),
            6,
            HealingStage::PeakScabbing,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            false,
            vec!["Itching intensifies".to_string(), "Slight swelling".to_string()],
            true,
            "Progressing.".to_string(),
        )
        .unwrap();

        let profile_with_obs = profile.add_observation(obs1).unwrap().add_observation(obs2).unwrap();
        let all_comps = profile_with_obs.all_complications();

        assert_eq!(all_comps.len(), 3);
        assert!(all_comps.contains(&"Bleeding".to_string()));
        assert!(all_comps.contains(&"Itching intensifies".to_string()));
    }

    #[test]
    fn test_created_at_hardcoded() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.created_at(), "2026-07-31T00:00:00Z");
    }

    #[test]
    fn test_healing_stage_parse() {
        assert_eq!(HealingStage::parse("initial").unwrap(), HealingStage::Initial);
        assert_eq!(HealingStage::parse("peakscabbing").unwrap(), HealingStage::PeakScabbing);
        assert_eq!(HealingStage::parse("peak_scabbing").unwrap(), HealingStage::PeakScabbing);
        assert_eq!(HealingStage::parse("peeling").unwrap(), HealingStage::Peeling);
        assert_eq!(
            HealingStage::parse("scarformation").unwrap(),
            HealingStage::ScarFormation
        );
        assert_eq!(HealingStage::parse("scar_formation").unwrap(), HealingStage::ScarFormation);
        assert_eq!(HealingStage::parse("maturation").unwrap(), HealingStage::Maturation);
        assert_eq!(HealingStage::parse("healed").unwrap(), HealingStage::Healed);
    }

    #[test]
    fn test_healing_stage_parse_invalid() {
        let result = HealingStage::parse("unknown_stage");
        assert!(result.is_err());
    }

    #[test]
    fn test_healing_stage_display() {
        assert_eq!(format!("{}", HealingStage::Initial), "Initial");
        assert_eq!(format!("{}", HealingStage::PeakScabbing), "PeakScabbing");
        assert_eq!(format!("{}", HealingStage::Peeling), "Peeling");
        assert_eq!(format!("{}", HealingStage::ScarFormation), "ScarFormation");
        assert_eq!(format!("{}", HealingStage::Maturation), "Maturation");
        assert_eq!(format!("{}", HealingStage::Healed), "Healed");
    }

    #[test]
    fn test_stage_progression() {
        let profile = create_simple_profile().unwrap();

        let obs1 = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec![],
            true,
            "Day 1.".to_string(),
        )
        .unwrap();

        let obs2 = HealingObservation::new(
            "2026-07-25".to_string(),
            6,
            HealingStage::PeakScabbing,
            true,
            "moderate".to_string(),
            false,
            "intense".to_string(),
            false,
            vec![],
            true,
            "Day 6.".to_string(),
        )
        .unwrap();

        let obs3 = HealingObservation::new(
            "2026-07-18".to_string(),
            13,
            HealingStage::Peeling,
            true,
            "mild".to_string(),
            false,
            "moderate".to_string(),
            false,
            vec![],
            true,
            "Day 13.".to_string(),
        )
        .unwrap();

        let p1 = profile.add_observation(obs1).unwrap();
        assert_eq!(p1.get_current_stage(), HealingStage::Initial);

        let p2 = p1.add_observation(obs2).unwrap();
        assert_eq!(p2.get_current_stage(), HealingStage::PeakScabbing);

        let p3 = p2.add_observation(obs3).unwrap();
        assert_eq!(p3.get_current_stage(), HealingStage::Peeling);
    }

    #[test]
    fn test_photo_tracking() {
        let profile = create_simple_profile().unwrap();

        let obs_with_photo = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec![],
            true,
            "With photo.".to_string(),
        )
        .unwrap();

        let obs_no_photo = HealingObservation::new(
            "2026-07-25".to_string(),
            6,
            HealingStage::PeakScabbing,
            true,
            "moderate".to_string(),
            false,
            "moderate".to_string(),
            false,
            vec![],
            false,
            "No photo.".to_string(),
        )
        .unwrap();

        let p1 = profile.add_observation(obs_with_photo).unwrap();
        let p2 = p1.add_observation(obs_no_photo).unwrap();

        let summary = p2.get_timeline_summary();
        assert!(summary.contains("Photos taken: 1"));
    }

    #[test]
    fn test_observation_date_validation_invalid_format() {
        let result = HealingObservation::new(
            "30/07/2026".to_string(),
            1,
            HealingStage::Initial,
            true,
            "mild".to_string(),
            false,
            "none".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_observation_february_leap_year() {
        // 2024 is a leap year, so Feb 29 should be valid
        let result = HealingObservation::new(
            "2024-02-29".to_string(),
            1,
            HealingStage::Initial,
            true,
            "mild".to_string(),
            false,
            "none".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_observation_february_non_leap_year() {
        // 2026 is not a leap year, so Feb 29 should be invalid
        let result = HealingObservation::new(
            "2026-02-29".to_string(),
            1,
            HealingStage::Initial,
            true,
            "mild".to_string(),
            false,
            "none".to_string(),
            false,
            vec![],
            true,
            "Note.".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_observation_all_redness_levels() {
        let levels = vec!["none", "mild", "moderate", "intense"];
        for level in levels {
            let obs = HealingObservation::new(
                "2026-07-30".to_string(),
                1,
                HealingStage::Initial,
                true,
                level.to_string(),
                false,
                "none".to_string(),
                false,
                vec![],
                true,
                "Note.".to_string(),
            );
            assert!(obs.is_ok(), "Failed for redness level: {}", level);
        }
    }

    #[test]
    fn test_observation_all_itching_levels() {
        let levels = vec!["none", "mild", "moderate", "intense"];
        for level in levels {
            let obs = HealingObservation::new(
                "2026-07-30".to_string(),
                1,
                HealingStage::Initial,
                true,
                "none".to_string(),
                false,
                level.to_string(),
                false,
                vec![],
                true,
                "Note.".to_string(),
            );
            assert!(obs.is_ok(), "Failed for itching level: {}", level);
        }
    }

    #[test]
    fn test_immutability_profile_preserved_on_observation_add() {
        let profile = create_simple_profile().unwrap();
        let id_before = profile.id().to_string();

        let obs = create_observation_day_1().unwrap();
        let _ = profile.clone().add_observation(obs).unwrap();

        let id_after = profile.id().to_string();
        assert_eq!(id_before, id_after);
        assert_eq!(profile.observation_count(), 0);
    }

    #[test]
    fn test_get_timeline_summary_with_complications() {
        let profile = create_simple_profile().unwrap();

        let obs = HealingObservation::new(
            "2026-07-30".to_string(),
            1,
            HealingStage::Initial,
            true,
            "intense".to_string(),
            true,
            "moderate".to_string(),
            true,
            vec!["Bleeding".to_string(), "Swelling".to_string()],
            true,
            "Problematic.".to_string(),
        )
        .unwrap();

        let profile_with_obs = profile.add_observation(obs).unwrap();
        let summary = profile_with_obs.get_timeline_summary();

        assert!(summary.contains("Complications detected: 2"));
    }

    #[test]
    fn test_observation_count_accessor() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.observation_count(), 0);

        let obs1 = create_observation_day_1().unwrap();
        let p1 = profile.add_observation(obs1).unwrap();
        assert_eq!(p1.observation_count(), 1);

        let obs2 = create_observation_day_7().unwrap();
        let p2 = p1.add_observation(obs2).unwrap();
        assert_eq!(p2.observation_count(), 2);
    }

    #[test]
    fn test_all_getters_populated() {
        let profile = create_simple_profile().unwrap();
        assert_eq!(profile.id(), "profile_001");
        assert_eq!(profile.session_result_id(), "session_001");
        assert_eq!(profile.booking_id(), "booking_001");
        assert_eq!(profile.created_at(), "2026-07-31T00:00:00Z");
        assert_eq!(profile.observation_count(), 0);
    }

    #[test]
    fn test_create_with_initial_observations() {
        let obs = create_observation_day_1().unwrap();
        let profile = HealingProfile::new(
            "profile_002".to_string(),
            "session_002".to_string(),
            "booking_002".to_string(),
            Some(vec![obs]),
        )
        .unwrap();

        assert_eq!(profile.observation_count(), 1);
        assert_eq!(profile.get_current_stage(), HealingStage::Initial);
    }
}
