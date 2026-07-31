# Architecture

TatShack is a compiler that transforms customer intent into a complete tattoo session and outcome.

## The Complete Journey

This is a reusable library for any tattoo software. The journey spans discovery, booking, consultation, design, execution, and repeat cycles.

```
STUDIO DISCOVERY PHASE
Customer Need
    ↓
ArtistSearchCriteria (what is the customer looking for?)
    ↓
ArtistProfiles (matching artists/studios)
    ↓
ArtistRanking (ranked by fit)
    ↓
BookingInquiry (customer contacts artist)

BOOKING & PRE-CONSULTATION PHASE
BookingAgreement (artist confirmed, deposit agreed)
    ↓
ConsultationSchedule (date, time, format: phone or in-person)
    ↓
DepositLifecycle (holds money, tracks state: active/held/applied/rolled-over)
    ↓
PreConsultationData (artist reviews references, prepares baseline)

CONSULTATION PHASE (Phone or In-Person)
ConsultationExecution (meet, greet, data gathering, back-and-forth)
    ↓
DataConfirmation (verify customer context accuracy)
    ↓
DesignAgreement (agreement on size, placement, composition, color)
    ↓
ProblemSpace (structured, validated customer intent)

DESIGN PIPELINE
ConstraintGraph (what's feasible given anatomy, economics, time?)
    ↓
DesignSpace (all valid design options that satisfy constraints)
    ↓
ApprovedDesign (customer selects one)

EXECUTION PLANNING
ExecutionPlan (exact needle, voltage, sequence, timing, session breakdown)

SESSION PHASE
SessionArrivalLogic (on-time, late, early, no-show → actions & deposit rules)
    ↓
SessionExecution (artist performs tattoo; stencil → linework → shading/color)
    ↓
SessionResult (what actually happened vs. plan)
    ↓
AftercareBrief (instructions provided to customer)
    ↓
BookingResolution (close booking or schedule follow-up)

POST-SESSION AUTOMATIONS
CheckoutReceipt (customer gets receipt, aftercare sent)
    ↓
24hCheckup (automated: advice, reassurance, problem detection)
    ↓
7dCheckup (automated: healing stage confirmation, scabbing expected?)
    ↓
1moCheckup (automated: final assessment, touch-up offer, marketing)
    ↓
ReviewRequest (collect feedback at each checkpoint)

HEALING TRACKING
HealingProfile (customer reports healing progression over weeks)
    ↓
HealingOutcome (final healed state assessment)

REVIEW & KNOWLEDGE
Review (customer satisfaction, feedback, recommendations)
    ↓
KnowledgeBase (patterns extracted: what works, what fails, success rates)

REPEAT CYCLE
RepeatBookingLogic (follow-up session or future tattoo)
    ↓
[Deposit rollover? New deposit? Timeline? Loop back to BOOKING or CONSULTATION]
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
