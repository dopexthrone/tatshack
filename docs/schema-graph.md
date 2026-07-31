# Schema Graph: Type Relationships & Data Flow

This shows how all domain types relate, own, and reference each other.

---

## PHASE 1: STUDIO DISCOVERY

```
Customer
  └─ has need for tattoo
  
  ↓ searches for / evaluates via
  
ArtistSearchCriteria (Customer-provided)
  ├─ style_preferences: Vec<Style>
  ├─ budget_range: (min, max)
  ├─ timeline_weeks: u32
  ├─ placement_type: Option<Placement>
  ├─ experience_level: ExperienceLevel
  └─ geographic_preference: Location

  ↓ matches against (algorithm)
  
ArtistProfile (Studio-provided)
  ├─ id: ArtistId
  ├─ styles: Vec<Style>
  ├─ portfolio: Vec<Image>
  ├─ reviews: ReviewSummary
  ├─ availability: Availability
  ├─ pricing: PricingModel
  ├─ location: Location
  └─ specializations: Vec<Specialization>

  ↓ produces (ranked list)
  
ArtistRanking
  ├─ artist_id: ArtistId (ref to ArtistProfile)
  ├─ fit_score: f32
  ├─ reasons: Vec<String>
  └─ ranking_position: usize
  
  ↓ customer selects → initiates
  
BookingInquiry
  ├─ customer_id: CustomerId
  ├─ artist_id: ArtistId (ref)
  ├─ contact_method: BookingChannel
  ├─ message: String
  └─ status: InquiryStatus
```

**Key Invariants (Phase 1):**
- ArtistSearchCriteria must be valid (budget > 0, timeline > 0, etc.)
- ArtistRanking is deterministic (same criteria → same ranking)
- ArtistProfile is immutable snapshot (availability is point-in-time)

---

## PHASE 2: BOOKING & PRE-CONSULTATION

```
BookingInquiry (from Phase 1)
  ↓ artist responds → leads to
  
BookingAgreement (Contract)
  ├─ id: BookingId
  ├─ customer_id: CustomerId
  ├─ artist_id: ArtistId (ref to ArtistProfile)
  ├─ consultation_date: DateTime
  ├─ consultation_format: Format
  ├─ terms: BookingTerms
  │  ├─ deposit_amount_cents: u32
  │  ├─ cancellation_forfeit_within_days: u32
  │  ├─ refund_after_days: bool
  │  └─ rebook_new_deposit_required: bool
  ├─ locked: bool
  └─ expires_at: Option<DateTime>

  ├─ owns one → 
  │
  ├─ DepositLifecycle (State Machine)
  │  ├─ booking_id: BookingId (ref)
  │  ├─ amount_cents: u32
  │  ├─ state: DepositState (Active → Held → Applied/RolledOver/Refunded)
  │  ├─ state_history: Vec<(State, DateTime, reason)>
  │  └─ applied_toward_sessions: Vec<SessionId>
  │
  └─ owns one →
  
  PreConsultationData
    ├─ booking_id: BookingId (ref)
    ├─ customer_references: Vec<ImageUrl>
    ├─ customer_health_history: Option<String>
    ├─ customer_measurements: Option<String>
    ├─ artist_baseline_thoughts: Option<String>
    ├─ artist_prep_notes: Vec<String>
    └─ ready_for_consultation: bool
```

**Key Invariants (Phase 2):**
- BookingAgreement.locked = true → artist and date immutable
- DepositLifecycle.state transitions are recorded (audit trail)
- PreConsultationData.ready_for_consultation = true before consultation happens
- No booking without deposit agreement

**State Machine: Deposit**
```
Booking created
  ↓
DepositState::Active (customer owes money)
  ↓
[Either: Customer pays + moves to Held]
[Or: Booking cancelled + moves to Refunded/Forfeited]
  ↓
DepositState::Held (money is reserved for session)
  ↓
[Session day arrives]
  ↓
[Either: Session proceeds + moves to Applied]
[Or: No-show/cancel + moves to Forfeited]
[Or: Multi-session + moves to RolledOver]
```

---

## PHASE 3: CONSULTATION

```
BookingAgreement (from Phase 2)
  + PreConsultationData
  + Consultation execution (phone/in-person)
  ↓ produces
  
ConsultationExecution (Record of what happened)
  ├─ booking_id: BookingId (ref)
  ├─ customer_data_confirmed: Vec<(field, value)>
  ├─ deeper_insights: String (what artist learned)
  └─ design_agreement: DesignAgreement
    ├─ size: SizeCategory
    ├─ placement: Placement
    ├─ composition: String (arrangement, flow)
    ├─ color: ColorChoice (Black, Color, GreyWash, etc.)
    └─ style_final: Style

  ↓ produces
  
ProblemSpace (Validated & Immutable)
  ├─ customer_id: CustomerId
  ├─ aesthetic_intent: String (what customer wants to see)
  ├─ references: Vec<String> (inspiration images)
  ├─ placement: String (named location)
  ├─ skin_profile: String (type, condition, scars)
  ├─ budget_cents: u32 (validated > 0)
  ├─ available_weeks: u32 (validated > 0)
  ├─ health_profile: String (allergies, keloid, etc.)
  ├─ constraints: String (cultural, professional, etc.)
  ├─ style_preference: String (validated style)
  └─ size_preference: String (small/medium/large)
  
  → Once created, ProblemSpace is immutable
  → All fields required (no Option<T>)
  → Constructor validates all fields + cross-field invariants
```

**Key Invariants (Phase 3):**
- ProblemSpace is fully validated (constructor returns Result)
- ProblemSpace is immutable once created
- Every field is required (no ambiguity)
- Cross-field contradictions are caught (e.g., photorealistic + $200 → error)

---

## PHASE 4: DESIGN PIPELINE

```
ProblemSpace (from Phase 3)
  ↓ analyzed by
  
ConstraintGraph (Derived, Immutable)
  ├─ feasibility: FeasibilityScore (High/Medium/Low/Impossible)
  ├─ constraints: Vec<Constraint>
  │  ├─ category: ConstraintCategory (anatomical, healing, economic, technique, timeline)
  │  ├─ statement: String
  │  ├─ severity: Severity (hard, soft)
  │  └─ reason: String
  ├─ conflicts: Vec<Conflict> (which constraints conflict with each other)
  │  └─ resolution_options: Vec<String> (ways to resolve)
  └─ derived_from: ProblemSpaceId (ref)
  
  ↓ produces search space
  
DesignSpace (All Valid Options)
  ├─ constraints_satisfied: ConstraintGraphId (ref)
  ├─ designs: Vec<Design>
  │  ├─ id: DesignId
  │  ├─ style: Style
  │  ├─ description: String
  │  ├─ complexity: u32 (1–10)
  │  ├─ estimated_size: String
  │  └─ constraint_satisfaction: ConstraintSatisfaction
  │     ├─ hard_constraints: Vec<bool> (all true)
  │     ├─ soft_constraint_violations: Vec<String> (soft only)
  │     └─ feasibility_score: f32
  ├─ decision_required: bool (are there conflicts to resolve?)
  └─ conflicts: Vec<String> (unresolved conflicts)
  
  ↓ customer selects one →
  
ApprovedDesign (Single Choice, Locked)
  ├─ design_id: DesignId (ref to Design in DesignSpace)
  ├─ design_space_id: DesignSpaceId (ref)
  ├─ customer_id: CustomerId
  ├─ selected_at: DateTime
  ├─ notes: String (why customer chose this)
  └─ locked: bool (true = final choice)
```

**Key Invariants (Phase 4):**
- ConstraintGraph derived from exactly one ProblemSpace (no sharing)
- All Designs in DesignSpace satisfy ALL hard constraints
- ApprovedDesign locks the choice (immutable after selection)
- Design selection is traceable (why did customer choose this?)

---

## PHASE 5: EXECUTION PLANNING

```
ApprovedDesign (from Phase 4)
  ↓ refined into
  
ExecutionPlan (Exact Instructions)
  ├─ approved_design_id: ApprovedDesignId (ref)
  ├─ needle_specs: Vec<NeedleSpec>
  │  ├─ session_number: u32
  │  ├─ purpose: String (outline, fill, shade)
  │  └─ sizes: Vec<NeedleSize> (5RL, 7M1, etc.)
  ├─ voltage_settings: Vec<VoltageConfig>
  │  ├─ phase: String (outline, fill, etc.)
  │  └─ voltage_range: (min_v, max_v)
  ├─ ink_specs: Vec<InkSpec>
  │  ├─ color: Color
  │  └─ quantity_ml: f32
  ├─ session_breakdown: Vec<Session>
  │  ├─ session_number: u32
  │  ├─ estimated_duration_hours: u32
  │  ├─ steps: Vec<String> (ordered execution steps)
  │  └─ anatomical_notes: String
  ├─ stroke_sequence: Vec<String> (exact order of execution)
  ├─ timing: ExecutionTiming
  │  ├─ total_session_duration_hours: u32
  │  ├─ expected_touch_up_weeks: u32
  │  └─ customer_prep_timing: String
  ├─ customer_prep_instructions: String
  ├─ aftercare_instructions: String
  ├─ artist_skill_required: SkillLevel
  └─ risk_factors: Vec<String> (what could go wrong, how to mitigate)
```

**Key Invariants (Phase 5):**
- ExecutionPlan is one-to-one with ApprovedDesign (no reuse)
- All specifications are measurable (no vague "medium voltage")
- Safety constraints are explicit (risk factors named)
- Timing is achievable within booked session slots

---

## PHASE 6: SESSION ARRIVAL LOGIC

```
BookingAgreement (from Phase 2, updated with ExecutionPlan ref)
  + Session date arrives
  ↓ customer attempts to arrive
  
SessionArrivalStatus
  ├─ booking_id: BookingId (ref)
  ├─ scheduled_time: DateTime
  ├─ actual_arrival_time: Option<DateTime> (None = no-show)
  └─ arrival_status: ArrivalStatus (OnTime, Early, Late(min), NoShow)

  ↓ triggers decision logic
  
SessionArrivalDecision
  ├─ booking_id: BookingId (ref)
  ├─ decision: ArrivalDecision (Proceed, ProceedAdjusted, Postpone, NoShow)
  ├─ adjusted_end_time: Option<DateTime>
  ├─ deposit_action: DepositAction (Held, Forfeited, Refunded, Applied)
  ├─ session_status: SessionStatus (Active, Postponed, Cancelled, NoShow)
  └─ timestamp: DateTime

  ↓ updates
  
DepositLifecycle (State transition)
  └─ state: Held → Applied (if session proceeds)
     or → Forfeited (if no-show per terms)
     or → Refunded (if customer eligible for refund)
```

**Key Invariants (Phase 6):**
- Deposit state change is recorded with reason & timestamp
- Decisions are deterministic (same arrival → same decision)
- No-show is declared at specific time threshold (e.g., 30 min)
- Artist time protection: if no-show, deposit compensates

---

## PHASE 7: SESSION EXECUTION

```
ExecutionPlan (from Phase 5)
  + Artist execution
  ↓ produces
  
SessionExecution (In-progress record)
  ├─ execution_plan_id: ExecutionPlanId (ref)
  ├─ artist_id: ArtistId (ref)
  ├─ actual_start_time: DateTime
  ├─ actual_end_time: Option<DateTime> (None if in-progress)
  ├─ needle_used: Vec<NeedleUsed> (actual vs. planned)
  ├─ voltage_used: Vec<VoltageUsed> (actual vs. planned)
  ├─ steps_completed: Vec<(step, time_start, time_end)>
  ├─ deviations: Vec<Deviation>
  │  ├─ what: String
  │  ├─ why: String
  │  └─ impact: String
  └─ notes: Vec<String> (artist observations)

  ↓ completes to produce
  
SessionResult (Immutable Record)
  ├─ session_execution_id: SessionExecutionId (ref)
  ├─ booking_id: BookingId (ref)
  ├─ session_date: DateTime
  ├─ actual_duration_min: u32
  ├─ needle_specs_used: Vec<NeedleSpec> (actual)
  ├─ deviations_from_plan: Vec<Deviation> (why different)
  ├─ complications: Vec<Complication>
  │  ├─ type: ComplicationType (swelling, bleeding, allergic_reaction, pain, etc.)
  │  ├─ severity: Severity (mild, moderate, severe)
  │  ├─ description: String
  │  ├─ managed_how: String
  │  └─ impact_on_outcome: Impact
  ├─ ink_saturation_visual: String (assessment)
  ├─ line_quality: String (assessment)
  ├─ design_match: bool (does it match approved design?)
  ├─ photos: Vec<SessionPhoto>
  │  ├─ stage: PhotoStage (progress, final_wet, final_clean)
  │  └─ ref: String (image path)
  ├─ artist_notes: String
  ├─ predictive_healing: String (artist's prediction)
  ├─ touch_up_needed: bool
  └─ next_steps: String
  
  ↓ updates
  
DepositLifecycle (State transition)
  └─ state: Held → Applied (deposit applied to this session)

  ↓ triggers
  
AftercareBrief
  ├─ session_result_id: SessionResultId (ref)
  ├─ instructions_text: String
  ├─ customer_signed_receipt: bool
  ├─ photos_provided: bool
  └─ timestamp: DateTime
```

**Key Invariants (Phase 7):**
- SessionResult is immutable (no rewriting history)
- All deviations and complications are logged with reasons
- Photos are captured at defined stages (progress, wet, clean)
- Deposit state moves to Applied after session completes

---

## PHASE 8: POST-SESSION AUTOMATIONS

```
SessionResult (from Phase 7)
  ↓ triggers sequence
  
AutomationCheckpoint (Day 1)
  ├─ session_id: SessionId (ref)
  ├─ checkpoint_type: Day1
  ├─ scheduled_time: DateTime (24h post-session ±2h)
  ├─ message_template_id: String ("24h_checkup")
  ├─ personalization: PersonalizationData
  │  ├─ customer_name: String
  │  ├─ artist_name: String
  │  └─ studio_name: String
  ├─ sent_time: Option<DateTime>
  └─ delivered: bool

  ← customer response (optional)
  
  AutomationResponse (Day 1)
    ├─ checkpoint_id: CheckpointId (ref)
    ├─ response_type: ResponseType (ConcernReport, etc.)
    ├─ content: String
    ├─ escalation_needed: bool
    └─ timestamp: DateTime

  ↓ (if escalation)
  
  CheckpointEscalation
    ├─ checkpoint_id: CheckpointId (ref)
    ├─ reason: String ("Infection suspected", etc.)
    ├─ alert_sent_to: Vec<String> (artist emails, studio contact)
    └─ timestamp: DateTime

  ↓ (7 days post)
  
AutomationCheckpoint (Day 7)
  ├─ checkpoint_type: Day7
  ├─ scheduled_time: DateTime (7d post-session)
  ├─ message_template_id: String ("7d_checkup")
  ├─ photo_upload_requested: bool
  └─ [same pattern: response + optional escalation]

  ← photo optional
  
  HealingPhotoData
    ├─ checkpoint_id: CheckpointId (ref)
    ├─ photo_ref: String
    ├─ visual_assessment: String (artist reviews photo)
    └─ timestamp: DateTime

  ↓ (30 days post)
  
AutomationCheckpoint (Day 30)
  ├─ checkpoint_type: Day30
  ├─ scheduled_time: DateTime (30d post-session)
  ├─ message_template_id: String ("1mo_checkup")
  ├─ touch_up_offered: bool
  ├─ review_requested: bool
  └─ [same pattern: response + optional escalation]

  ← customer response
  
  ReviewRequest
    ├─ checkpoint_id: CheckpointId (ref)
    ├─ session_id: SessionId (ref)
    ├─ rating: Option<u32> (1–5)
    ├─ comment: Option<String>
    ├─ submitted_at: Option<DateTime>
    └─ published: bool
```

**Key Invariants (Phase 8):**
- Messages sent at precise times (24h ±2h, 7d, 30d from SessionResult.date)
- Escalations auto-trigger on concerning symptoms
- Review collection is optional but encouraged
- All interactions logged (audit trail for customer history)

---

## PHASE 9: HEALING TRACKING

```
SessionResult (from Phase 7)
  + Customer reports over time
  ↓ produces (immutable append-only)
  
HealingProfile
  ├─ session_id: SessionId (ref)
  ├─ start_date: DateTime (session date)
  ├─ observations: Vec<HealingObservation>
  │  ├─ days_post_session: u32
  │  ├─ date: DateTime
  │  ├─ appearance: String
  │  ├─ scabbing: ScabbingLevel (none, light, moderate, heavy)
  │  ├─ swelling: SwellingLevel (none, mild, moderate, severe)
  │  ├─ complications: Vec<Complication>
  │  ├─ photo_ref: Option<String>
  │  ├─ customer_report: String
  │  ├─ aftercare_adherence: bool
  │  └─ notes: String
  │
  └─ observations are APPEND-ONLY (immutable once recorded)

  ↓ finalized after full healing (~6 weeks)
  
HealingOutcome (Final Assessment)
  ├─ healing_profile_id: HealingProfileId (ref)
  ├─ final_date: DateTime (when healing complete)
  ├─ quality: QualityLevel (excellent, good, acceptable, poor)
  ├─ line_retention: LineRetention
  │  ├─ overall_percent: u32 (95%)
  │  └─ by_section: Map<String, u32> (outer: 90%, inner: 98%)
  ├─ color_retention: ColorRetention
  │  ├─ saturation: SaturationLevel
  │  └─ fading: FadingLevel
  ├─ complications: Vec<Complication> (permanent effects?)
  ├─ longevity_prediction_years: Range (7–10 years)
  ├─ touch_up_recommendation: TouchUpRecommendation (yes, optional, no)
  │  ├─ what: String (which areas)
  │  ├─ when_weeks: u32
  │  └─ effort_minutes: u32
  └─ final_approval: bool (approved by artist or customer)
```

**Key Invariants (Phase 9):**
- HealingProfile observations are immutable (append-only)
- HealingOutcome is created only after full healing (4–6 weeks)
- Line/color retention percentages are visual assessments
- Longevity predictions are evidence-based (from KnowledgeBase patterns)

---

## PHASE 10: REVIEW & KNOWLEDGE

```
HealingOutcome (from Phase 9)
  + Customer reflection
  ↓ produces
  
Review
  ├─ session_id: SessionId (ref)
  ├─ healing_outcome_id: HealingOutcomeId (ref)
  ├─ customer_id: CustomerId
  ├─ review_date: DateTime
  ├─ overall_rating: u32 (1–5)
  ├─ quote: String (customer summary)
  ├─ aspect_ratings: AspectRatings
  │  ├─ design_accuracy: u32
  │  ├─ execution_quality: u32
  │  ├─ artist_skill: u32
  │  ├─ aftercare_guidance: u32
  │  └─ value_for_money: u32
  ├─ feedback: Feedback
  │  ├─ went_well: Vec<String>
  │  ├─ could_improve: Vec<String>
  │  └─ unexpected: Vec<String>
  ├─ recommendations: Recommendations
  │  ├─ would_return: bool
  │  ├─ would_refer: bool
  │  ├─ referral_likelihood_1_10: u32
  │  └─ interest_in_follow_up: bool
  ├─ post_healing_complications: Vec<String>
  └─ published: bool

  ↓ aggregated into (no single session changes global knowledge)
  
KnowledgeBase (Patterns & Learnings)
  ├─ aggregated_from: Vec<Review> (many sessions)
  ├─ success_patterns: Vec<Pattern>
  │  ├─ combination: String (e.g., "fair_skin + ankle + geometric = 95% success")
  │  ├─ success_rate: f32
  │  └─ sample_size: u32 (how many tattoos in pattern?)
  ├─ risk_patterns: Vec<Pattern>
  │  ├─ combination: String (e.g., "dark_skin + fine_lines = 20% touch_up_needed")
  │  ├─ risk_level: RiskLevel
  │  └─ sample_size: u32
  ├─ placement_data: Map<Placement, PlacementStats>
  │  ├─ healing_time_weeks: Range
  │  ├─ touch_up_rate: f32
  │  ├─ complication_rate: f32
  │  └─ longevity_avg_years: f32
  ├─ artist_effectiveness: Map<ArtistId, ArtistStats>
  │  ├─ avg_rating: f32
  │  ├─ designs_completed: u32
  │  ├─ specializations: Vec<Style>
  │  └─ customer_return_rate: f32
  ├─ design_system_outcomes: Vec<DesignOutcome>
  │  ├─ design_id: DesignId
  │  ├─ times_chosen: u32
  │  ├─ avg_rating: f32
  │  ├─ success_rate: f32
  │  └─ common_feedback: String
  └─ last_updated: DateTime
```

**Key Invariants (Phase 10):**
- Review is immutable once submitted
- KnowledgeBase aggregates across many sessions (no single session changes global stats)
- Patterns require minimum sample size (n ≥ 5) to be published
- Feedback is traceable to specific session outcomes

---

## PHASE 11: REPEAT CYCLE

```
HealingOutcome + Review (from Phases 9–10)
  + Customer decision (want more?)
  ↓
  
RepeatBookingContext
  ├─ customer_id: CustomerId
  ├─ prior_session_ids: Vec<SessionId>
  ├─ prior_artist_preference: Option<ArtistId>
  ├─ customer_history: CustomerProfile
  │  ├─ skin_profile_known: bool
  │  ├─ style_preferences_known: bool
  │  └─ known_risks: Vec<String>
  ├─ loyalty_status: LoyaltyStatus (FirstTime, Returning, Frequent)
  └─ lifetime_spend_cents: u32

  ↓ [if multi-session piece]
  
  FollowUpSession (Session 2 of 3, etc.)
    ├─ original_session_id: SessionId (ref to session 1)
    ├─ follow_up_number: u32
    ├─ scheduled_date: DateTime
    ├─ deposit_treatment: DepositTreatment (RolledOver, NewDeposit, Waived)
    ├─ artist_continuity_required: bool
    └─ [creates new BookingAgreement for session 2]

  ↓ [or if new tattoo]
  
  NewTattooBooking
    ├─ returning_customer_id: CustomerId (ref)
    ├─ prior_session_ids: Vec<SessionId> (history available)
    ├─ reuse_skin_profile: bool
    ├─ loyalty_discount_eligible: bool
    ├─ expedited_process: bool (skip some steps)
    └─ [creates new BookingAgreement for new tattoo]

  ↓ [or if touch-up]
  
  TouchUpSession
    ├─ original_session_id: SessionId (ref)
    ├─ reason: String ("Edge definition", "Color depth", etc.)
    ├─ estimated_duration_min: u32 (15–30 min)
    ├─ deposit_required: bool
    ├─ urgency: Urgency (Within30Days, Flexible, Whenever)
    └─ [creates quick BookingAgreement]

  ↓ [all paths loop back to]
  
  [BOOKING → CONSULTATION → DESIGN → SESSION → HEALING → REPEAT]
```

**Key Invariants (Phase 11):**
- RepeatBookingContext preserves customer history (skin profile, preferences, risks)
- Artist continuity is honored when possible (same artist for follow-ups)
- Deposits from prior sessions are tracked (applied, rolled-over, or refunded)
- Customer loyalty data informs discounts and expedited processes

---

## SUMMARY: FULL SYSTEM FLOW

```
┌─────────────────────────────────────────────────────────────┐
│ DISCOVERY PHASE: Find Artist                               │
│ Input: Customer need                                         │
│ Output: ArtistProfile selected                              │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ BOOKING PHASE: Secure Date + Deposit                        │
│ Types: BookingAgreement, DepositLifecycle, PreConsult      │
│ Output: Confirmed date + artist preparing                   │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ CONSULTATION PHASE: Gather Data → ProblemSpace             │
│ Types: ConsultationExecution, ProblemSpace (validated)      │
│ Output: Fully validated customer intent                     │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ DESIGN PIPELINE: Analyze → Generate → Select → Plan         │
│ Types: ConstraintGraph, DesignSpace, ApprovedDesign        │
│         ExecutionPlan                                        │
│ Output: Exact instructions for artist                       │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ SESSION PHASE: Arrival → Execution → Recording              │
│ Types: SessionArrivalLogic, SessionExecution, SessionResult│
│ Output: Complete record of what happened                    │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ POST-SESSION PHASE: Automated Checkups + Reviews            │
│ Types: AutomationCheckpoint, ReviewRequest                 │
│ Output: Customer feedback + healing progression             │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ HEALING PHASE: Track Recovery                               │
│ Types: HealingProfile, HealingOutcome                       │
│ Output: Final healed state assessment                       │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ REVIEW & KNOWLEDGE PHASE: Learn & Improve                   │
│ Types: Review, KnowledgeBase                                │
│ Output: Patterns for future recommendations                 │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
┌─────────────────────────────────────────────────────────────┐
│ REPEAT CYCLE: Follow-up or New Tattoo                       │
│ Types: RepeatBookingContext, FollowUpSession,               │
│        NewTattooBooking, TouchUpSession                     │
│ Output: Loop back to BOOKING or CONSULTATION                │
└──────────────────┬──────────────────────────────────────────┘
                   ↓
                 [Loop or End]
```

---

## Key Design Principles

1. **Immutability:** Once a type is created and marked as valid/locked, it doesn't change.
   - ProblemSpace: immutable once validated
   - ApprovedDesign: immutable once locked
   - SessionResult: immutable (no rewriting history)
   - HealingProfile: append-only (new observations, old ones don't change)

2. **One-to-One Derivation:** Each output type comes from exactly one input type (no sharing).
   - ConstraintGraph derives from exactly one ProblemSpace
   - DesignSpace derives from exactly one ConstraintGraph
   - ExecutionPlan derives from exactly one ApprovedDesign

3. **Determinism:** Same input always produces same output.
   - ConstraintGraph is deterministic
   - DesignSpace is deterministic
   - ArtistRanking is deterministic

4. **State Machines:** Complex flows use explicit state machines.
   - DepositLifecycle: Active → Held → Applied/Forfeited/RolledOver/Refunded
   - ProblemSpace validation: Invalid → Valid

5. **Data Ownership:** Each type owns its data. Others reference by ID.
   - BookingAgreement owns DepositLifecycle + PreConsultationData
   - SessionResult owns photos + deviations + complications
   - KnowledgeBase aggregates across many Reviews (not owned by single Review)

6. **Audit Trail:** All state changes are recorded with timestamp and reason.
   - DepositLifecycle.state_history
   - HealingProfile.observations (timestamped, immutable)
   - CheckpointEscalation.timestamp

---

## Composition Examples

**Minimal: Just booking + scheduling**
```
Use: ArtistProfile, BookingAgreement, DepositLifecycle
Skip: ProblemSpace, ConstraintGraph, DesignSpace, ExecutionPlan, etc.
```

**Session tracking only**
```
Use: SessionArrivalLogic, SessionExecution, SessionResult, HealingProfile
Skip: Discovery, Booking, Consultation, Design Pipeline, Automations
```

**Full customer journey**
```
Use: All types, all phases, all interconnections
```

**Healing analytics**
```
Use: HealingProfile, HealingOutcome, Review, KnowledgeBase
Skip: Booking, Consultation, Design, Session Execution
```

Each type is independently useful; compose as needed.
