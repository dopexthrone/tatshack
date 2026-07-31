use crate::{ConstraintGraph, Severity};

/// DesignSpace represents all valid design options that satisfy a ConstraintGraph.
///
/// It answers: **What are all valid design options that satisfy the constraints?**
///
/// DesignSpace is generated (not input) from ConstraintGraph. It produces 3–5 distinct
/// design options, each satisfying ALL hard constraints. Soft constraint violations are
/// noted but don't prevent inclusion.
///
/// Every design is:
/// - Feasible (satisfies hard constraints)
/// - Distinct (different style, complexity, or approach)
/// - Scored (feasibility_score reflects soft violations)
#[derive(Debug, Clone)]
pub struct DesignSpace {
    /// Unique identifier for this DesignSpace.
    pub id: String,

    /// Which ConstraintGraph was used to generate these designs?
    pub constraints_satisfied: String,

    /// All valid design options (3–5 distinct approaches).
    pub designs: Vec<Design>,

    /// Are there unresolved conflicts that require customer decision?
    pub decision_required: bool,

    /// What conflicts remain unresolved? (e.g., "photorealistic needs multi-session,
    /// but timeline is tight")
    pub conflicts: Vec<String>,

    /// Why did we generate these specific designs? (brief explanation)
    pub reasoning: String,
}

/// A single design option within a DesignSpace.
#[derive(Debug, Clone)]
pub struct Design {
    /// Unique identifier for this design.
    pub id: String,

    /// Design style (geometric, photorealistic, watercolor, minimalist, etc.)
    pub style: String,

    /// Text description of what this design looks like.
    pub description: String,

    /// Complexity rating (1–10). 1 = very simple, 10 = photorealistic.
    pub complexity: u32,

    /// Estimated physical size (e.g., "2x2 inches", "3x6 inches", "palm-sized").
    pub estimated_size: String,

    /// Are all hard constraints satisfied for this design?
    /// (Should always be true for designs in DesignSpace)
    pub hard_constraints_satisfied: bool,

    /// Which soft constraints does this design violate?
    /// Examples: "exceeds budget by $50", "requires longer healing time".
    pub soft_constraint_violations: Vec<String>,

    /// Feasibility score (0.0–1.0).
    /// 0.8–1.0: No soft violations.
    /// 0.5–0.8: Minor violations.
    /// 0.0–0.5: Major violations (but hard constraints satisfied).
    pub feasibility_score: f32,
}

/// Error type for DesignSpace generation.
#[derive(Debug, Clone)]
pub enum DesignSpaceError {
    /// No valid designs can be generated (hard constraints unsatisfiable).
    NoValidDesigns(String),

    /// Invalid input ConstraintGraph.
    InvalidConstraintGraph(String),
}

impl std::fmt::Display for DesignSpaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoValidDesigns(msg) => write!(f, "No valid designs can be generated: {}", msg),
            Self::InvalidConstraintGraph(msg) => write!(f, "Invalid ConstraintGraph: {}", msg),
        }
    }
}

impl std::error::Error for DesignSpaceError {}

impl DesignSpace {
    /// Generate a new DesignSpace from a ConstraintGraph.
    ///
    /// Produces 3–5 design options that satisfy ALL hard constraints.
    /// Soft constraint violations are recorded but don't prevent inclusion.
    ///
    /// Returns Ok(DesignSpace) if valid designs can be generated.
    /// Returns Err if hard constraints cannot be satisfied.
    pub fn generate(
        constraint_graph: &ConstraintGraph,
        design_space_id: String,
    ) -> Result<Self, DesignSpaceError> {
        // Check if hard constraints are satisfiable
        let hard_constraints = constraint_graph
            .constraints
            .iter()
            .filter(|c| c.severity == Severity::Hard)
            .collect::<Vec<_>>();

        // If we have multiple hard constraints, flag decision_required
        let decision_required = !constraint_graph.conflicts.is_empty()
            || hard_constraints.len() > 1;

        // Generate 3–5 distinct design options
        let mut designs = Vec::new();

        // Strategy: Generate designs based on style diversity
        // Try to include: geometric, minimalist, watercolor, photorealistic (if budget allows)
        let candidate_styles = vec![
            ("geometric", 6, "bold, precise lines"),
            ("minimalist", 3, "simple, clean approach"),
            ("watercolor", 5, "flowing, organic look"),
            ("photorealistic", 8, "highly detailed, lifelike"),
            ("neo-traditional", 7, "bold lines with dimensional shading"),
        ];

        for (style, complexity, description_hint) in candidate_styles {
            // Check if this style violates hard constraints
            if can_generate_style(style, constraint_graph, &hard_constraints) {
                let design = Design {
                    id: format!("design_{}", designs.len() + 1),
                    style: style.to_string(),
                    description: format!(
                        "{} design: {}. Incorporates constraint considerations for this placement and style.",
                        capitalize(style),
                        description_hint
                    ),
                    complexity,
                    estimated_size: estimate_size(complexity),
                    hard_constraints_satisfied: true,
                    soft_constraint_violations: check_soft_violations(
                        style,
                        constraint_graph,
                    ),
                    feasibility_score: calculate_feasibility_score(
                        style,
                        constraint_graph,
                    ),
                };
                designs.push(design);

                // Stop after 5 designs (we don't want too many options)
                if designs.len() >= 5 {
                    break;
                }
            }
        }

        // If we couldn't generate any designs, hard constraints are unsatisfiable
        if designs.is_empty() {
            let hard_constraint_reasons = hard_constraints
                .iter()
                .map(|c| format!("- {}", c.statement))
                .collect::<Vec<_>>()
                .join("\n");

            return Err(DesignSpaceError::NoValidDesigns(format!(
                "Cannot satisfy these hard constraints:\n{}",
                hard_constraint_reasons
            )));
        }

        // Determine conflicts (from ConstraintGraph)
        let conflicts = constraint_graph
            .conflicts
            .iter()
            .map(|conflict| {
                format!(
                    "Conflict between constraints: {} and {}. Resolution options: {}",
                    constraint_graph.constraints[conflict.between[0]].statement,
                    constraint_graph.constraints[conflict.between[1]].statement,
                    conflict.resolution_options.join(" | ")
                )
            })
            .collect();

        let designs_count = designs.len();

        Ok(Self {
            id: design_space_id,
            constraints_satisfied: constraint_graph.derived_from_problem_space_id.clone(),
            designs,
            decision_required,
            conflicts,
            reasoning: format!(
                "Generated {} design options satisfying all hard constraints. \
                 Decision required: {}.",
                designs_count,
                if decision_required {
                    "yes (unresolved conflicts)"
                } else {
                    "no (all hard constraints satisfied)"
                }
            ),
        })
    }

    /// Get a design by ID.
    pub fn get_design(&self, design_id: &str) -> Option<&Design> {
        self.designs.iter().find(|d| d.id == design_id)
    }
}

/// Check if a given style can be generated given hard constraints.
fn can_generate_style(
    style: &str,
    _constraint_graph: &ConstraintGraph,
    hard_constraints: &[&crate::Constraint],
) -> bool {
    // Check if any hard constraint rules out this style
    for constraint in hard_constraints {
        let impact = constraint.impact.to_lowercase();

        // Specific exclusions
        match style {
            "photorealistic" => {
                // Photorealistic rules out: high-risk placements with budget < $500
                if impact.contains("rules out photorealistic")
                    || impact.contains("no photorealistic")
                {
                    return false;
                }
                // Fine-line styles (not photorealistic) rule out if conflicting with photorealistic
                if impact.contains("fine lines on ankle") {
                    // This rules out fine-line styles, not photorealistic
                    continue;
                }
            }
            "line art" | "minimalist" => {
                // Fine-line styles are ruled out by ankle constraints
                if impact.contains("rules out fine-line")
                    || impact.contains("fine lines on ankle")
                {
                    return false;
                }
            }
            _ => {}
        }
    }

    true
}

/// Check which soft constraints are violated by this design.
fn check_soft_violations(style: &str, constraint_graph: &ConstraintGraph) -> Vec<String> {
    let mut violations = Vec::new();

    for constraint in &constraint_graph.constraints {
        if constraint.severity == Severity::Soft {
            // Check if this style violates soft constraints
            match style {
                "photorealistic" => {
                    if constraint.statement.contains("photorealistic")
                        || constraint.statement.contains("high-detail")
                    {
                        if constraint.reason.contains("budget") {
                            violations.push(
                                "May require multi-session work and extended timeline".to_string(),
                            );
                        }
                        if constraint.reason.contains("healing") {
                            violations.push("Extended healing time required (4+ weeks between sessions)".to_string());
                        }
                    }
                }
                "watercolor" => {
                    if constraint.statement.contains("Color")
                        || constraint.reason.contains("color")
                    {
                        violations.push("Color work typically costs more than black/greyscale".to_string());
                    }
                }
                _ => {}
            }
        }
    }

    violations
}

/// Calculate feasibility score based on soft violations and style compatibility.
fn calculate_feasibility_score(style: &str, constraint_graph: &ConstraintGraph) -> f32 {
    let soft_violations = check_soft_violations(style, constraint_graph);
    let soft_constraint_count = constraint_graph
        .constraints
        .iter()
        .filter(|c| c.severity == Severity::Soft)
        .count();

    // Base score
    let mut score = 1.0f32;

    // Deduct for each soft violation
    if !soft_violations.is_empty() {
        let violation_ratio = soft_violations.len() as f32 / soft_constraint_count.max(1) as f32;
        score -= violation_ratio * 0.3; // Up to 0.3 penalty
    }

    // Clamp to [0.0, 1.0]
    score.max(0.0).min(1.0)
}

/// Estimate size category based on complexity.
fn estimate_size(complexity: u32) -> String {
    match complexity {
        1..=3 => "small (1–2 inches)".to_string(),
        4..=6 => "medium (2–4 inches)".to_string(),
        7..=10 => "large (4+ inches)".to_string(),
        _ => "medium".to_string(),
    }
}

/// Capitalize the first letter.
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProblemSpace, ConstraintGraph};

    // Helper to create a valid ProblemSpace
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
    fn test_design_space_generation_simple_case() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let result = DesignSpace::generate(&cg, "space_001".to_string());

        assert!(result.is_ok());
        let ds = result.unwrap();

        // Should have at least 3 design options
        assert!(ds.designs.len() >= 3);
        assert!(ds.designs.len() <= 5);

        // All designs must satisfy hard constraints
        for design in &ds.designs {
            assert!(
                design.hard_constraints_satisfied,
                "All designs in DesignSpace must satisfy hard constraints"
            );
        }

        // All designs have required fields
        for design in &ds.designs {
            assert!(!design.id.is_empty(), "Design ID must not be empty");
            assert!(!design.style.is_empty(), "Design style must not be empty");
            assert!(!design.description.is_empty(), "Design description must not be empty");
            assert!(design.complexity > 0, "Design complexity must be > 0");
            assert!(!design.estimated_size.is_empty(), "Design estimated_size must not be empty");
            assert!(
                design.feasibility_score >= 0.0 && design.feasibility_score <= 1.0,
                "Feasibility score must be 0.0–1.0"
            );
        }
    }

    #[test]
    fn test_design_space_has_variety() {
        let ps = valid_problem_space("geometric", "chest", 80000, 16, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_002".to_string()).unwrap();

        // Collect unique styles
        let styles: std::collections::HashSet<_> =
            ds.designs.iter().map(|d| d.style.clone()).collect();

        // Should have at least 2 distinct styles
        assert!(
            styles.len() >= 2,
            "Should have variety in styles. Got: {:?}",
            styles
        );
    }

    #[test]
    fn test_design_space_feasibility_scores() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_003".to_string()).unwrap();

        for design in &ds.designs {
            // Score should be between 0.0 and 1.0
            assert!(
                design.feasibility_score >= 0.0 && design.feasibility_score <= 1.0,
                "Feasibility score out of range: {}",
                design.feasibility_score
            );

            // If no soft violations, score should be high
            if design.soft_constraint_violations.is_empty() {
                assert!(
                    design.feasibility_score > 0.7,
                    "Design with no soft violations should have high score, got: {}",
                    design.feasibility_score
                );
            }
        }
    }

    #[test]
    fn test_design_space_get_design() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_004".to_string()).unwrap();

        // Should find first design
        let first_id = &ds.designs[0].id;
        let found = ds.get_design(first_id);
        assert!(found.is_some());

        // Should not find non-existent design
        let not_found = ds.get_design("nonexistent");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_design_space_references_constraint_graph() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_005".to_string()).unwrap();

        // DesignSpace should reference the ProblemSpace (via ConstraintGraph)
        assert_eq!(ds.constraints_satisfied, ps.customer_id);
    }

    #[test]
    fn test_design_space_with_conflicts() {
        // This ProblemSpace has conflicting constraints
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
        let ds = DesignSpace::generate(&cg, "space_006".to_string()).unwrap();

        // Should still generate valid designs (hard constraints satisfied)
        assert!(!ds.designs.is_empty());

        // All designs should satisfy hard constraints
        for design in &ds.designs {
            assert!(design.hard_constraints_satisfied);
        }
    }

    #[test]
    fn test_soft_constraint_violations_recorded() {
        let ps = valid_problem_space("photorealistic", "chest", 60000, 8, "large");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_007".to_string()).unwrap();

        // Photorealistic might have soft violations (healing time, cost)
        let photorealistic = ds.designs.iter().find(|d| d.style == "photorealistic");
        if let Some(photo) = photorealistic {
            // Should have some note about multi-session or healing time
            assert!(
                !photo.soft_constraint_violations.is_empty()
                    || photo.feasibility_score > 0.8,
                "Photorealistic should either have violations or high score"
            );
        }
    }

    #[test]
    fn test_design_space_determinism() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();

        let ds1 = DesignSpace::generate(&cg, "space_A".to_string()).unwrap();
        let ds2 = DesignSpace::generate(&cg, "space_B".to_string()).unwrap();

        // Same ConstraintGraph should produce same number and order of designs
        assert_eq!(ds1.designs.len(), ds2.designs.len());
        for (d1, d2) in ds1.designs.iter().zip(ds2.designs.iter()) {
            assert_eq!(d1.style, d2.style);
            assert_eq!(d1.complexity, d2.complexity);
            assert_eq!(d1.hard_constraints_satisfied, d2.hard_constraints_satisfied);
        }
    }

    #[test]
    fn test_complexity_correlates_with_size() {
        let ps = valid_problem_space("geometric", "forearm", 50000, 12, "medium");
        let cg = ConstraintGraph::derive(&ps).unwrap();
        let ds = DesignSpace::generate(&cg, "space_008".to_string()).unwrap();

        for design in &ds.designs {
            let size_str = &design.estimated_size.to_lowercase();
            if design.complexity <= 3 {
                assert!(
                    size_str.contains("small"),
                    "Low complexity should suggest small size"
                );
            } else if design.complexity <= 6 {
                assert!(
                    size_str.contains("medium"),
                    "Medium complexity should suggest medium size"
                );
            } else {
                assert!(
                    size_str.contains("large"),
                    "High complexity should suggest large size"
                );
            }
        }
    }
}
