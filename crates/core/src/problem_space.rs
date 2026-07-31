/// ProblemSpace is the structured representation of what a customer wants to get tattooed.
///
/// It answers the question: **What does the customer actually want?**
///
/// ProblemSpace captures:
/// - Aesthetic intent (what they want to see on their body)
/// - Placement (where on their body)
/// - Physical context (skin type, existing marks)
/// - Constraints (budget, timeline, health factors)
///
/// It is immutable once formed. It contains only customer input, no analysis or recommendations.
/// All data must be explicitly stated or rejected as too vague.
#[derive(Debug, Clone)]
pub struct ProblemSpace;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problem_space_exists() {
        let _ps = ProblemSpace;
    }
}
