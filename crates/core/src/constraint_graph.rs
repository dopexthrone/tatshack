use crate::ProblemSpace;

/// ConstraintGraph analyzes feasibility given a ProblemSpace.
///
/// It answers: **What is feasible given this ProblemSpace?**
///
/// ConstraintGraph is derived, not input. It takes a ProblemSpace and derives
/// constraints based on domain knowledge (anatomy, healing, economics, technique, timeline).
/// It is immutable, deterministic, and fully explainable.
///
/// Every constraint explains:
/// - What is the constraint? (statement)
/// - Why does it exist? (reason)
/// - What design choices does it rule out? (impact)
///
/// Every conflict shows:
/// - Which constraints conflict
/// - How to resolve it (resolution_options)
///
/// The feasibility score reflects how easily the design can succeed:
/// - High: Most constraints are soft/negotiable
/// - Medium: Mix of hard and soft constraints
/// - Low: Multiple hard constraints conflict
/// - Impossible: Cannot satisfy hard constraints
#[derive(Debug, Clone)]
pub struct ConstraintGraph {
    /// Feasibility score: is this design achievable?
    pub feasibility: FeasibilityScore,

    /// Why this feasibility score? (high-level summary)
    pub reason: String,

    /// Constraints derived from ProblemSpace + domain knowledge
    pub constraints: Vec<Constraint>,

    /// Conflicts between constraints (both must be satisfied but can't be easily)
    pub conflicts: Vec<Conflict>,

    /// Audit trail: which ProblemSpace this was derived from
    pub derived_from_problem_space_id: String,
}

/// Feasibility score: can this design succeed?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeasibilityScore {
    /// Design is highly feasible (most constraints soft)
    High,
    /// Design is doable but requires tradeoffs (mix of hard/soft)
    Medium,
    /// Very challenging (multiple hard constraints conflict)
    Low,
    /// Cannot satisfy hard constraints
    Impossible,
}

/// A single constraint: what's limited, why, and what it rules out
#[derive(Debug, Clone)]
pub struct Constraint {
    /// Category of constraint (anatomical, healing, economic, technique, timeline)
    pub category: ConstraintCategory,

    /// What is the constraint? (specific statement)
    pub statement: String,

    /// Hard = non-negotiable, Soft = negotiable
    pub severity: Severity,

    /// Why does this constraint exist? (domain reasoning)
    pub reason: String,

    /// What design choices does this rule out?
    pub impact: String,
}

/// Constraint category: what domain does this constraint come from?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintCategory {
    /// Anatomical: skin sensitivity, bone proximity, healing differences by location
    Anatomical,
    /// Healing: time needed, skin type, infection risk
    Healing,
    /// Economic: budget affects design detail and artist choice
    Economic,
    /// Technique: style, size, and complexity require specific skills
    Technique,
    /// Timeline: how long customer can wait affects design complexity
    Timeline,
}

/// Severity: how negotiable is this constraint?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Hard constraint: cannot be violated without invalidating design
    Hard,
    /// Soft constraint: can be negotiated or traded for other choices
    Soft,
}

/// A conflict: two constraints that can't both be satisfied easily
#[derive(Debug, Clone)]
pub struct Conflict {
    /// Indices of conflicting constraints (into constraints vec)
    pub between: [usize; 2],

    /// Ways to resolve this conflict
    pub resolution_options: Vec<String>,
}

/// Error type for ConstraintGraph derivation
#[derive(Debug, Clone)]
pub enum ConstraintGraphError {
    /// Invalid ProblemSpace (but this should never happen if ProblemSpace is valid)
    InvalidInput(String),
}

impl std::fmt::Display for ConstraintGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "Invalid input for ConstraintGraph: {}", msg),
        }
    }
}

impl std::error::Error for ConstraintGraphError {}

impl ConstraintGraph {
    /// Construct a new ConstraintGraph by deriving constraints from a ProblemSpace.
    ///
    /// This constructor is deterministic: same ProblemSpace always produces same constraints.
    /// No external data, no DateTime::now(), pure domain reasoning.
    ///
    /// Returns Ok(ConstraintGraph) if constraints are successfully derived.
    /// Returns Err if the ProblemSpace is fundamentally invalid (shouldn't happen).
    pub fn derive(problem_space: &ProblemSpace) -> Result<Self, ConstraintGraphError> {
        let mut constraints = Vec::new();

        // Derive anatomical constraints
        derive_anatomical_constraints(problem_space, &mut constraints);

        // Derive healing constraints
        derive_healing_constraints(problem_space, &mut constraints);

        // Derive economic constraints
        derive_economic_constraints(problem_space, &mut constraints);

        // Derive technique constraints
        derive_technique_constraints(problem_space, &mut constraints);

        // Derive timeline constraints
        derive_timeline_constraints(problem_space, &mut constraints);

        // Detect conflicts between constraints
        let conflicts = detect_conflicts(&constraints);

        // Compute feasibility score
        let feasibility = compute_feasibility(&constraints);
        let reason = feasibility_reason(&constraints, &conflicts);

        Ok(Self {
            feasibility,
            reason,
            constraints,
            conflicts,
            derived_from_problem_space_id: problem_space.customer_id.clone(),
        })
    }
}

/// Derive anatomical constraints from placement and skin profile
fn derive_anatomical_constraints(problem_space: &ProblemSpace, constraints: &mut Vec<Constraint>) {
    let placement = problem_space.placement.to_lowercase();
    let skin_profile = problem_space.skin_profile.to_lowercase();

    // Ankle-specific constraints
    if placement.contains("ankle") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Ankle has thin skin and constant movement".to_string(),
            severity: Severity::Hard,
            reason: "Ankle skin is subject to constant friction and UV exposure, affecting healing and longevity. This is a high-risk placement.".to_string(),
            impact: "Rules out fine-line styles. Requires thicker lines (minimum 2RL). Reduces design detail options.".to_string(),
        });

        // Fine lines on ankle is a conflict
        if problem_space.style_preference.to_lowercase() == "line art"
            || problem_space.style_preference.to_lowercase() == "minimalist"
        {
            constraints.push(Constraint {
                category: ConstraintCategory::Anatomical,
                statement: "Fine lines on ankle have poor retention".to_string(),
                severity: Severity::Hard,
                reason: "Fine lines on ankle typically blur or break within 2-3 years due to skin movement and exposure.".to_string(),
                impact: "Fine-line styles (line art, minimalist, script) are high-risk on ankle. Must either: (1) choose thicker line style, or (2) select different placement.".to_string(),
            });
        }
    }

    // Foot constraints
    if placement.contains("foot") || placement.contains("toe") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Feet have constant movement and ground contact".to_string(),
            severity: Severity::Hard,
            reason: "Feet are always in motion, subject to shoe friction, and in contact with ground. This causes rapid fading.".to_string(),
            impact: "Rules out photorealistic styles. Requires bold, simple designs. High touch-up rate expected.".to_string(),
        });
    }

    // Wrist/hand constraints
    if placement.contains("wrist") || placement.contains("hand") || placement.contains("finger") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Wrists and hands have high visibility and constant use".to_string(),
            severity: Severity::Soft,
            reason: "Hands are always visible and frequently used, affecting both healing and design perception.".to_string(),
            impact: "Design choices should be professional/appropriate for constant visibility.".to_string(),
        });
    }

    // Chest/back constraints
    if placement.contains("chest") || placement.contains("back") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Large flat surfaces allow complex, detailed designs".to_string(),
            severity: Severity::Soft,
            reason: "Chest and back have ample skin area with minimal movement, ideal for complex designs.".to_string(),
            impact: "Enables high-detail styles like photorealistic. Supports larger pieces.".to_string(),
        });
    }

    // Sensitive skin constraints
    if skin_profile.contains("sensitive") || skin_profile.contains("reactive") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Sensitive skin requires careful design choices".to_string(),
            severity: Severity::Soft,
            reason: "Sensitive skin is prone to inflammation and allergic reactions, affecting design choices.".to_string(),
            impact: "Should prefer simpler, less aggressive designs. May need extended aftercare. Recommend patch testing inks.".to_string(),
        });
    }

    // Existing tattoos/scars
    if skin_profile.contains("scar") || skin_profile.contains("existing tattoo") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Existing scars or tattoos affect design placement".to_string(),
            severity: Severity::Soft,
            reason: "Scarred tissue heals differently and can affect ink saturation. Existing tattoos need coverage or integration planning.".to_string(),
            impact: "Design must account for scar tissue or existing work. May require design modification or different placement.".to_string(),
        });
    }

    // Keloid history
    if skin_profile.contains("keloid") {
        constraints.push(Constraint {
            category: ConstraintCategory::Anatomical,
            statement: "Keloid history is a high-risk factor".to_string(),
            severity: Severity::Hard,
            reason: "Keloid-prone skin creates raised, enlarged scars that can distort tattoo over time. High-risk placements compound this risk.".to_string(),
            impact: "Rules out high-risk placements (ankle, chest, shoulder). Strongly recommends test patch or consultation with dermatologist.".to_string(),
        });

        // Keloid + high-risk placement = hard conflict
        if placement.contains("ankle") || placement.contains("chest") || placement.contains("shoulder") {
            constraints.push(Constraint {
                category: ConstraintCategory::Anatomical,
                statement: "Keloid history + high-risk placement is extremely high-risk".to_string(),
                severity: Severity::Hard,
                reason: "Keloid-prone skin on high-risk placements (ankle, chest, shoulder) has very high complication rate.".to_string(),
                impact: "Strongly recommend test patch on small area. Consider alternative placement.".to_string(),
            });
        }
    }
}

/// Derive healing constraints from placement, skin type, and style
fn derive_healing_constraints(problem_space: &ProblemSpace, constraints: &mut Vec<Constraint>) {
    let placement = problem_space.placement.to_lowercase();
    let style = problem_space.style_preference.to_lowercase();
    let skin_profile = problem_space.skin_profile.to_lowercase();

    // High-detail styles require longer healing
    if style == "photorealistic" || style == "realism" {
        constraints.push(Constraint {
            category: ConstraintCategory::Healing,
            statement: "Photorealistic/realism styles require extended healing time".to_string(),
            severity: Severity::Soft,
            reason: "High-detail work needs multiple sessions for ink saturation and color layering. Each session requires 4+ weeks healing between passes.".to_string(),
            impact: "Timeline must accommodate 4+ weeks between sessions for multi-session work. Single-session photorealistic is rare.".to_string(),
        });
    }

    // Ankle healing
    if placement.contains("ankle") {
        constraints.push(Constraint {
            category: ConstraintCategory::Healing,
            statement: "Ankle takes longer to heal and is prone to complications".to_string(),
            severity: Severity::Hard,
            reason: "Ankle movement disrupts scabbing and ink settling. High infection risk due to constant friction. Healing typically 3-4 weeks.".to_string(),
            impact: "Aftercare must be strict. Requires extended wearing of protective coverings (socks, wrapping). Risk of complications is higher.".to_string(),
        });
    }

    // Dark skin healing considerations
    if skin_profile.contains("dark") || skin_profile.contains("deep") {
        constraints.push(Constraint {
            category: ConstraintCategory::Healing,
            statement: "Dark skin requires careful ink selection and visibility considerations".to_string(),
            severity: Severity::Soft,
            reason: "Some ink colors are difficult to see on dark skin. Healing time may vary. Keloid risk is higher for darker skin types.".to_string(),
            impact: "Color selection should prioritize visibility (brights, golds, whites rather than blacks/deep colors). May need stronger ink coverage.".to_string(),
        });
    }

    // Fine lines healing difficulty
    if style == "line art" || style == "minimalist" || style.contains("fine") {
        constraints.push(Constraint {
            category: ConstraintCategory::Healing,
            statement: "Fine lines require precise aftercare to retain clarity".to_string(),
            severity: Severity::Soft,
            reason: "Fine lines can blur or fade if scabbing isn't managed carefully. Requires excellent aftercare compliance.".to_string(),
            impact: "Design must be placed where customer can maintain strict aftercare. Regular touch-ups may be needed (1-2 years).".to_string(),
        });
    }
}

/// Derive economic constraints from budget and style preferences
fn derive_economic_constraints(problem_space: &ProblemSpace, constraints: &mut Vec<Constraint>) {
    let budget_dollars = problem_space.budget_cents as f64 / 100.0;
    let style = problem_space.style_preference.to_lowercase();
    let size = problem_space.size_preference.to_lowercase();

    // Budget constraints
    if budget_dollars < 100.0 {
        constraints.push(Constraint {
            category: ConstraintCategory::Economic,
            statement: "Budget under $100 limits artist selection significantly".to_string(),
            severity: Severity::Soft,
            reason: "Most experienced artists have minimum pricing. Very low budget may limit quality.".to_string(),
            impact: "Must select from budget artists or portfolio builders. Design complexity should be modest.".to_string(),
        });
    }

    if budget_dollars < 200.0 {
        constraints.push(Constraint {
            category: ConstraintCategory::Economic,
            statement: "Budget under $200 rules out complex multi-session work".to_string(),
            severity: Severity::Soft,
            reason: "Multi-session pieces (photorealistic, large) cost more per session.".to_string(),
            impact: "Design should be single-session (small to medium size). Consider simpler styles.".to_string(),
        });
    }

    // Photorealistic budget requirement
    if style == "photorealistic" && budget_dollars < 500.0 {
        constraints.push(Constraint {
            category: ConstraintCategory::Economic,
            statement: "Photorealistic style requires $500+ minimum".to_string(),
            severity: Severity::Hard,
            reason: "Photorealistic requires skilled artists and often multiple sessions. Minimum cost is typically $400–800.".to_string(),
            impact: "Either: (1) increase budget to $500+, (2) choose simpler style (geometric, line art), or (3) reduce design scope.".to_string(),
        });
    }

    // Large + complex + low budget
    if size == "large" && (style == "photorealistic" || style == "realism") && budget_dollars < 800.0 {
        constraints.push(Constraint {
            category: ConstraintCategory::Economic,
            statement: "Large photorealistic/realism requires $800+ budget".to_string(),
            severity: Severity::Hard,
            reason: "Large detailed pieces need multiple sessions and experienced artists. Cost scales with size and complexity.".to_string(),
            impact: "Options: (1) increase budget to $800+, (2) reduce size to medium, or (3) simplify design.".to_string(),
        });
    }

    // Color adds cost
    if style.contains("watercolor") || style.contains("color") {
        constraints.push(Constraint {
            category: ConstraintCategory::Economic,
            statement: "Color work typically costs more than black/greyscale".to_string(),
            severity: Severity::Soft,
            reason: "Color requires additional ink costs and artist expertise.".to_string(),
            impact: "Budget should increase 20–30% for color work vs. black only.".to_string(),
        });
    }
}

/// Derive technique constraints from style, size, and placement
fn derive_technique_constraints(problem_space: &ProblemSpace, constraints: &mut Vec<Constraint>) {
    let style = problem_space.style_preference.to_lowercase();
    let size = problem_space.size_preference.to_lowercase();
    let placement = problem_space.placement.to_lowercase();

    // Large designs on small areas
    if size == "large" && (placement.contains("ankle") || placement.contains("wrist") || placement.contains("finger")) {
        constraints.push(Constraint {
            category: ConstraintCategory::Technique,
            statement: "Large designs don't fit small body areas".to_string(),
            severity: Severity::Hard,
            reason: "Size preference doesn't match placement space. Anatomically limited.".to_string(),
            impact: "Either: (1) choose larger placement (chest, back, thigh), or (2) reduce design to medium or small.".to_string(),
        });
    }

    // Photorealistic requires multi-session
    if style == "photorealistic" {
        constraints.push(Constraint {
            category: ConstraintCategory::Technique,
            statement: "Photorealistic style requires multiple sessions for quality".to_string(),
            severity: Severity::Soft,
            reason: "Building photorealistic detail requires layering ink and color. Single-session limits quality.".to_string(),
            impact: "Plan for 2-4 sessions depending on size. Each session 4+ weeks apart.".to_string(),
        });
    }

    // Geometric requires precision
    if style == "geometric" {
        constraints.push(Constraint {
            category: ConstraintCategory::Technique,
            statement: "Geometric designs require high precision and straight lines".to_string(),
            severity: Severity::Soft,
            reason: "Geometric patterns demand accuracy. Any deviation is visible.".to_string(),
            impact: "Artist must have strong geometric skills. Design is unforgiving of mistakes.".to_string(),
        });
    }

    // Fine lines require skill
    if style == "line art" || style == "minimalist" || style.contains("fine") {
        constraints.push(Constraint {
            category: ConstraintCategory::Technique,
            statement: "Fine-line styles require artist precision and experience".to_string(),
            severity: Severity::Soft,
            reason: "Fine lines demand steady hand and perfect needle depth. Requires experienced artist.".to_string(),
            impact: "Artist selection is critical. Portfolio should show clean, consistent fine-line work.".to_string(),
        });
    }

    // Script/lettering
    if style == "script" || style.contains("lettering") || style.contains("text") {
        constraints.push(Constraint {
            category: ConstraintCategory::Technique,
            statement: "Script/lettering requires font precision and readability".to_string(),
            severity: Severity::Soft,
            reason: "Text tattoos are unforgiving. Misspellings are permanent and visible.".to_string(),
            impact: "Design must be finalized and double-checked. Choose readable fonts. Consider placement for visibility.".to_string(),
        });
    }
}

/// Derive timeline constraints from available weeks and style complexity
fn derive_timeline_constraints(problem_space: &ProblemSpace, constraints: &mut Vec<Constraint>) {
    let weeks = problem_space.available_weeks;
    let style = problem_space.style_preference.to_lowercase();
    let size = problem_space.size_preference.to_lowercase();

    // Very tight timeline
    if weeks < 2 {
        constraints.push(Constraint {
            category: ConstraintCategory::Timeline,
            statement: "Very tight timeline (< 2 weeks) limits options significantly".to_string(),
            severity: Severity::Hard,
            reason: "Less than 2 weeks doesn't allow time for design iteration, artist scheduling, or pre-session prep.".to_string(),
            impact: "Must find artist with immediate availability. Design must be pre-approved. No room for revisions.".to_string(),
        });
    }

    // Tight timeline
    if weeks < 4 && (style == "photorealistic" || style == "realism") {
        constraints.push(Constraint {
            category: ConstraintCategory::Timeline,
            statement: "Photorealistic style needs 4+ weeks minimum timeline".to_string(),
            severity: Severity::Hard,
            reason: "Photorealistic work requires design approval, artist scheduling, and potentially multiple sessions with healing time between.".to_string(),
            impact: "Either: (1) extend timeline to 4+ weeks, (2) choose simpler style, or (3) reduce design complexity to single session.".to_string(),
        });
    }

    // Multi-session work needs timeline
    if size == "large" && weeks < 8 {
        constraints.push(Constraint {
            category: ConstraintCategory::Timeline,
            statement: "Large designs typically need 8+ weeks for multi-session work".to_string(),
            severity: Severity::Soft,
            reason: "Large pieces often require 2+ sessions, each 4+ weeks apart for proper healing.".to_string(),
            impact: "If timeline is 4-8 weeks, design should be single-session. For multi-session, plan 8+ weeks.".to_string(),
        });
    }

    // Generous timeline
    if weeks >= 12 {
        constraints.push(Constraint {
            category: ConstraintCategory::Timeline,
            statement: "Generous timeline (12+ weeks) allows complex, multi-session work".to_string(),
            severity: Severity::Soft,
            reason: "12+ weeks provides ample time for design iteration, artist booking, and multi-session healing.".to_string(),
            impact: "Enables high-complexity designs. Can accommodate complex styles (photorealistic, large pieces).".to_string(),
        });
    }
}

/// Detect conflicts between constraints
fn detect_conflicts(constraints: &[Constraint]) -> Vec<Conflict> {
    let mut conflicts = Vec::new();

    // Check all pairs of constraints for conflicts
    for (i, c1) in constraints.iter().enumerate() {
        for (j, c2) in constraints.iter().enumerate().skip(i + 1) {
            if let Some(resolution_options) = check_conflict(c1, c2) {
                conflicts.push(Conflict {
                    between: [i, j],
                    resolution_options,
                });
            }
        }
    }

    conflicts
}

/// Check if two constraints conflict and return resolution options if they do
fn check_conflict(c1: &Constraint, c2: &Constraint) -> Option<Vec<String>> {
    // Both hard constraints = hard conflict
    let both_hard = c1.severity == Severity::Hard && c2.severity == Severity::Hard;

    // Ankle + fine lines conflict
    if (c1.statement.contains("fine lines on ankle") || c2.statement.contains("fine lines on ankle"))
        && both_hard
    {
        return Some(vec![
            "Choose thicker line styles (minimum 2RL)".to_string(),
            "Select different placement with less movement".to_string(),
            "Accept higher touch-up rate and plan for re-inking in 2-3 years".to_string(),
        ]);
    }

    // Photorealistic + low budget conflict
    if (c1.statement.contains("Photorealistic style requires")
        || c2.statement.contains("Photorealistic style requires"))
        && both_hard
        && (c1.category == ConstraintCategory::Economic || c2.category == ConstraintCategory::Economic)
    {
        return Some(vec![
            "Increase budget to meet photorealistic requirements ($500–800+)".to_string(),
            "Choose simpler, less detailed style (geometric, line art, watercolor)".to_string(),
            "Reduce design scope to what fits budget".to_string(),
        ]);
    }

    // Photorealistic + tight timeline conflict
    if (c1.statement.contains("Photorealistic") || c2.statement.contains("Photorealistic"))
        && (c1.statement.contains("tight timeline") || c2.statement.contains("tight timeline")
            || c1.statement.contains("4+ weeks")
            || c2.statement.contains("4+ weeks"))
        && both_hard
    {
        return Some(vec![
            "Extend timeline to 4+ weeks minimum for photorealistic".to_string(),
            "Switch to simpler style that works faster".to_string(),
            "Plan for multiple sessions with longer healing breaks if budget allows".to_string(),
        ]);
    }

    // Large design on small placement
    if (c1.statement.contains("Large designs don't fit") || c2.statement.contains("Large designs don't fit"))
        && both_hard
    {
        return Some(vec![
            "Choose larger body placement (chest, back, thigh instead of ankle, wrist)".to_string(),
            "Reduce design size to medium or small".to_string(),
            "Split design across multiple placements".to_string(),
        ]);
    }

    // Keloid history + high-risk placement
    if (c1.statement.contains("Keloid history + high-risk")
        || c2.statement.contains("Keloid history + high-risk"))
        && both_hard
    {
        return Some(vec![
            "Perform patch test on small area first to assess keloid response".to_string(),
            "Choose lower-risk placement (forearm, upper arm, etc.)".to_string(),
            "Consult dermatologist before proceeding".to_string(),
        ]);
    }

    // Generic hard constraint conflict
    if both_hard {
        // Only report conflicts we explicitly identified
        return None;
    }

    None
}

/// Compute feasibility score based on constraints
fn compute_feasibility(constraints: &[Constraint]) -> FeasibilityScore {
    let hard_count = constraints.iter().filter(|c| c.severity == Severity::Hard).count();
    let soft_count = constraints.iter().filter(|c| c.severity == Severity::Soft).count();

    // No constraints means high feasibility (unlikely but theoretically possible)
    if hard_count == 0 && soft_count == 0 {
        return FeasibilityScore::High;
    }

    // Any multiple hard constraints = Low or Impossible
    if hard_count > 1 {
        return FeasibilityScore::Low;
    }

    // Single hard constraint with soft constraints = Medium
    if hard_count == 1 && soft_count > 0 {
        return FeasibilityScore::Medium;
    }

    // Single hard constraint only = Medium (needs resolution but doable)
    if hard_count == 1 {
        return FeasibilityScore::Medium;
    }

    // Only soft constraints = High
    if hard_count == 0 && soft_count > 0 {
        return FeasibilityScore::High;
    }

    FeasibilityScore::High
}

/// Generate feasibility reason based on constraints
fn feasibility_reason(constraints: &[Constraint], conflicts: &[Conflict]) -> String {
    let hard_count = constraints.iter().filter(|c| c.severity == Severity::Hard).count();
    let soft_count = constraints.iter().filter(|c| c.severity == Severity::Soft).count();
    let conflict_count = conflicts.len();

    if hard_count == 0 && soft_count == 0 {
        return "No constraints detected. Design is highly feasible.".to_string();
    }

    if conflict_count > 0 {
        return format!(
            "{} hard constraint(s), {} soft constraint(s), {} conflict(s) requiring resolution.",
            hard_count, soft_count, conflict_count
        );
    }

    if hard_count > 1 {
        return format!(
            "Multiple hard constraints ({}) make this challenging. Design requires significant tradeoffs.",
            hard_count
        );
    }

    if hard_count == 1 && soft_count > 0 {
        return format!(
            "One hard constraint with {} soft constraint(s). Feasible with design compromises.",
            soft_count
        );
    }

    if hard_count == 1 {
        return "One hard constraint to resolve. Feasible with customer decision.".to_string();
    }

    format!("{} soft constraint(s) only. Design is flexible with minor tradeoffs.", soft_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create a valid ProblemSpace for testing
    fn valid_problem_space(
        style: &str,
        placement: &str,
        budget_cents: u32,
        weeks: u32,
        size: &str,
    ) -> ProblemSpace {
        ProblemSpace::new(
            "test_customer".to_string(),
            "Geometric mandala with fine lines".to_string(),
            vec![],
            placement.to_string(),
            "fair skin, no scars".to_string(),
            budget_cents,
            weeks,
            "no allergies".to_string(),
            "".to_string(),
            style.to_string(),
            size.to_string(),
        )
        .unwrap()
    }

    #[test]
    fn test_valid_simple_case() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should have constraints
        assert!(!cg.constraints.is_empty());

        // Should have feasibility score
        assert!(cg.feasibility != FeasibilityScore::Impossible);

        // Should have some soft constraints (geometric is straightforward)
        let has_soft_constraints = cg.constraints.iter().any(|c| c.severity == Severity::Soft);
        assert!(has_soft_constraints, "Should have soft constraints");
    }

    #[test]
    fn test_valid_complex_case() {
        let ps = valid_problem_space("geometric", "chest", 80000, 16, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Chest is favorable (large flat surface, good for complex work)
        let has_chest_positive = cg.constraints.iter().any(|c| {
            c.category == ConstraintCategory::Anatomical && c.statement.contains("Large flat surfaces")
        });
        assert!(has_chest_positive, "Should have positive constraint for chest placement");

        // Should have high feasibility (good budget, no conflicts)
        assert_eq!(cg.feasibility, FeasibilityScore::High);
    }

    #[test]
    fn test_photorealistic_technique_constraint() {
        // Create a valid ProblemSpace with photorealistic
        let ps = valid_problem_space("photorealistic", "forearm", 60000, 8, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect technique constraint for photorealistic (multi-session requirement)
        let has_technique = cg.constraints.iter().any(|c| {
            c.category == ConstraintCategory::Technique
                && c.statement.contains("Photorealistic")
        });
        assert!(has_technique, "Should have technique constraint for photorealistic");

        // Should have constraints
        assert!(!cg.constraints.is_empty(), "Should have constraints");
    }

    #[test]
    fn test_photorealistic_healing_constraint() {
        // Create a valid ProblemSpace with photorealistic
        let ps = valid_problem_space("photorealistic", "chest", 80000, 8, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect healing constraint for photorealistic requiring extended time
        let has_healing = cg.constraints.iter().any(|c| {
            c.category == ConstraintCategory::Healing
                && c.statement.contains("Photorealistic")
        });
        assert!(has_healing, "Should have healing constraint for photorealistic");

        // Should have constraints
        assert!(!cg.constraints.is_empty(), "Should have constraints");
    }

    #[test]
    fn test_ankle_fine_lines_challenge() {
        // Use minimalist style (fine lines) on ankle
        let ps = ProblemSpace::new(
            "test_customer".to_string(),
            "Minimalist geometric shape".to_string(),
            vec![],
            "ankle".to_string(),
            "fair skin".to_string(),
            50000,
            12,
            "none".to_string(),
            "".to_string(),
            "minimalist".to_string(),
            "small".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect ankle-specific constraint
        let has_ankle = cg.constraints.iter().any(|c| {
            c.category == ConstraintCategory::Anatomical && c.statement.contains("ankle")
        });
        assert!(has_ankle, "Should detect ankle anatomical constraint");

        // Should detect fine-line healing challenge
        let has_fine_lines = cg.constraints.iter().any(|c| {
            c.statement.contains("fine lines") || c.statement.contains("Fine lines")
        });
        assert!(has_fine_lines, "Should detect fine-line challenge");
    }

    #[test]
    fn test_large_design_small_placement_conflict() {
        let ps = valid_problem_space("geometric", "ankle", 50000, 12, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect large design on small placement constraint
        let has_conflict = cg.constraints.iter().any(|c| {
            c.statement.contains("Large designs don't fit") && c.severity == Severity::Hard
        });
        assert!(
            has_conflict,
            "Should detect large design on small placement conflict"
        );
    }

    #[test]
    fn test_keloid_history_high_risk() {
        let ps = ProblemSpace::new(
            "test_customer".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "chest".to_string(),
            "fair skin, keloid history".to_string(),
            50000,
            12,
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect keloid constraint
        let has_keloid = cg.constraints.iter().any(|c| {
            c.statement.contains("Keloid history") && c.severity == Severity::Hard
        });
        assert!(has_keloid, "Should detect keloid history constraint");

        // Chest + keloid history should add extra hard constraint
        let has_keloid_placement = cg.constraints.iter().any(|c| {
            c.statement.contains("Keloid history + high-risk")
        });
        assert!(has_keloid_placement, "Should detect keloid + high-risk placement");
    }

    #[test]
    fn test_determinism() {
        // Same input should always produce same constraints
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");

        let cg1 = ConstraintGraph::derive(&ps).unwrap();
        let cg2 = ConstraintGraph::derive(&ps).unwrap();

        assert_eq!(cg1.feasibility, cg2.feasibility);
        assert_eq!(cg1.constraints.len(), cg2.constraints.len());
        assert_eq!(cg1.conflicts.len(), cg2.conflicts.len());
    }

    #[test]
    fn test_constraints_are_explainable() {
        let ps = valid_problem_space("photorealistic", "ankle", 60000, 8, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Every constraint should have all fields
        for c in &cg.constraints {
            assert!(!c.statement.is_empty(), "Constraint statement must not be empty");
            assert!(!c.reason.is_empty(), "Constraint reason must not be empty");
            assert!(!c.impact.is_empty(), "Constraint impact must not be empty");
        }
    }

    #[test]
    fn test_conflicts_have_resolution_options() {
        // Create ProblemSpace that will have conflicts
        let ps = ProblemSpace::new(
            "test_customer".to_string(),
            "Minimalist fine-line design".to_string(),
            vec![],
            "ankle".to_string(),
            "fair skin".to_string(),
            50000,
            12,
            "none".to_string(),
            "".to_string(),
            "minimalist".to_string(),
            "small".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Check that any conflicts have resolution options
        for conflict in &cg.conflicts {
            assert!(!conflict.resolution_options.is_empty(), "Conflict must have resolution options");
        }
    }

    #[test]
    fn test_generous_timeline_enables_complexity() {
        let ps = valid_problem_space("photorealistic", "chest", 80000, 16, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should have positive timeline constraint
        let has_generous = cg.constraints.iter().any(|c| {
            c.statement.contains("Generous timeline") && c.severity == Severity::Soft
        });
        assert!(has_generous, "Should recognize generous timeline as advantage");
    }

    #[test]
    fn test_dark_skin_considerations() {
        let ps = ProblemSpace::new(
            "test_customer".to_string(),
            "Geometric mandala".to_string(),
            vec![],
            "forearm".to_string(),
            "dark skin type".to_string(),
            50000,
            12,
            "no allergies".to_string(),
            "".to_string(),
            "geometric".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should mention dark skin considerations
        let has_dark_skin = cg.constraints.iter().any(|c| {
            c.statement.contains("Dark skin") || c.reason.contains("dark skin")
        });
        assert!(has_dark_skin, "Should have constraints for dark skin");
    }

    #[test]
    fn test_low_budget_impact() {
        let ps = valid_problem_space("geometric", "forearm", 9000, 12, "small");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should detect low budget constraint
        let has_low_budget = cg.constraints.iter().any(|c| {
            c.category == ConstraintCategory::Economic && c.statement.contains("under $100")
        });
        assert!(has_low_budget, "Should detect very low budget constraint");
    }

    #[test]
    fn test_script_lettering_considerations() {
        let ps = ProblemSpace::new(
            "test_customer".to_string(),
            "My name in beautiful script".to_string(),
            vec![],
            "forearm".to_string(),
            "fair skin".to_string(),
            50000,
            12,
            "none".to_string(),
            "".to_string(),
            "script".to_string(),
            "medium".to_string(),
        )
        .unwrap();

        let cg = ConstraintGraph::derive(&ps).unwrap();

        // Should mention script-specific considerations
        let has_script = cg.constraints.iter().any(|c| {
            c.statement.contains("Script") || c.statement.contains("lettering")
        });
        assert!(has_script, "Should have constraints for script/lettering");
    }

    #[test]
    fn test_feasibility_score_correlates_with_constraints() {
        // High budget, generous timeline, safe placement = High
        let ps_high = valid_problem_space("geometric", "forearm", 100000, 16, "large");
        let cg_high = ConstraintGraph::derive(&ps_high).unwrap();
        assert_eq!(cg_high.feasibility, FeasibilityScore::High);

        // Photorealistic with moderate timeline and budget
        let ps_moderate = valid_problem_space("photorealistic", "chest", 80000, 8, "large");
        let cg_moderate = ConstraintGraph::derive(&ps_moderate).unwrap();
        // Should be High or Medium (has constraints but no conflicts)
        assert!(
            cg_moderate.feasibility == FeasibilityScore::High || cg_moderate.feasibility == FeasibilityScore::Medium
        );
    }
}
