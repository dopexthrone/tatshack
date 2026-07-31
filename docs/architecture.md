# Architecture

TatShack is a compiler that transforms customer intent into a complete tattoo session and outcome.

## The Pipeline

```
Customer Idea
    ↓
Consultation (structured intent capture)
    ↓
ProblemSpace (what does the customer want, under what conditions?)
    ↓
ConstraintGraph (what's feasible given anatomy, economics, time?)
    ↓
DesignSpace (all valid design options that satisfy constraints)
    ↓
ApprovedDesign (customer selects one)
    ↓
ExecutionPlan (exact needle, voltage, stroke sequence, timing)
    ↓
Session (artist performs tattoo; deviations recorded)
    ↓
SessionResult (what actually happened vs. plan)
    ↓
HealingProfile (tracking over 3-6 weeks post-session)
    ↓
HealingOutcome (final result: retention, saturation, complications)
    ↓
Review (customer feedback, satisfaction, impact)
    ↓
KnowledgeBase (patterns extracted for future recommendations)
```

## Design Principles

**One module, one business capability.** 

Problem space doesn't handle constraints. Constraints don't handle design. Design doesn't handle execution. Each owns exactly one question.

**Types before services before persistence.**

Domain objects exist independently. Infrastructure serves the domain.

**Data flows one direction.**

No backflow. Once a stage produces output, it doesn't mutate based on downstream decisions. Feedback loops feed into KnowledgeBase for *future* consultations, not current ones.

**Every stage is testable.**

Each transformation has defined inputs, rules, and outputs. Valid inputs produce valid outputs. Invalid inputs are rejected with reasons.

**Explainability everywhere.**

"Why this needle?" "Why this placement works?" "Why healing took this long?" Every decision point records its reasoning.

## Stage Boundaries

| Stage | Question | Input | Output |
|-------|----------|-------|--------|
| Consultation | What does the customer want? | Customer intent (verbal, references, placement idea) | ProblemSpace |
| ConstraintAnalysis | What's actually feasible? | ProblemSpace | ConstraintGraph |
| Design | What are all valid options? | ConstraintGraph | DesignSpace |
| Selection | Which one? | DesignSpace + customer preference | ApprovedDesign |
| Execution | How exactly? | ApprovedDesign | ExecutionPlan |
| Session | What happened? | ExecutionPlan + artist execution | SessionResult |
| Healing | How is it healing? | SessionResult + time | HealingProfile |
| Outcome | What's the final result? | HealingProfile | HealingOutcome |
| Review | Is the customer satisfied? | HealingOutcome + customer reflection | Review |
| Learning | What did we learn? | Review + all prior stages | KnowledgeBase update |

## Data Ownership

- **ProblemSpace** owns customer context and constraints
- **ConstraintGraph** owns feasibility analysis
- **DesignSpace** owns all valid options (not evaluation, just generation)
- **ApprovedDesign** owns the chosen option
- **ExecutionPlan** owns the exact instructions
- **SessionResult** owns what actually happened
- **HealingProfile** owns time-series healing data
- **HealingOutcome** owns the final healed state
- **Review** owns customer satisfaction and feedback
- **KnowledgeBase** owns patterns and recommendations

No data appears in two places. If it does, one owns it and others reference it.

## Invariants (Universal)

1. Every ProblemSpace is valid or rejected. No partial, ambiguous ProblemSpaces.
2. Every ConstraintGraph is derived from exactly one ProblemSpace. No external constraints.
3. Every Design in DesignSpace satisfies all constraints in ConstraintGraph.
4. Every ExecutionPlan is derived from exactly one ApprovedDesign.
5. SessionResult only records what happened—no rewriting history.
6. HealingProfile is immutable once recorded. New observations append; old ones don't change.
7. Review is final customer feedback. It doesn't change the tattoo; it changes future knowledge.
8. KnowledgeBase aggregates across many sessions. No single session changes global knowledge unilaterally.

## Error Handling

At each stage, transformation can fail. Failures are explicit:

- ProblemSpace validation fails → customer needs clarification
- ConstraintGraph derivation fails → design impossible, explain why
- DesignSpace is empty → no valid designs exist, explain constraints
- ExecutionPlan generation fails → approved design not executable, replan
- SessionResult deviates significantly → record deviation with reason
- HealingProfile shows complications → flag for knowledge review
- Review is negative → investigate root cause

Failures don't cascade. Each stage either produces valid output or returns structured error with reason.
