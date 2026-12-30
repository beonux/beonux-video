-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # Where a person stopped

A model of `Places` in `src/places.rs`: a list of films with a place in each, the last one first. -/

namespace VideoProofs

variable {Film : Type} [DecidableEq Film]

/-- `Places::note`. The place is `none` when the film begins from its beginning next time. -/
def stop (most : Nat) (list : List (Film × Nat)) (film : Film) : Option Nat → List (Film × Nat)
  | none => list.filter (·.1 ≠ film)
  | some place => ((film, place) :: list.filter (·.1 ≠ film)).take most

/-- `Places::place` -/
def placeOf (list : List (Film × Nat)) (film : Film) : Option Nat :=
  (list.find? (·.1 = film)).map (·.2)

/-- `is_between`, for a film whose length is known -/
def isBetween (place length minute : Nat) : Prop :=
  minute ≤ place ∧ 5 * minute ≤ length ∧ place < length - min (length / 20) (5 * minute)

/-- The list never has more films than it may. -/
theorem never_too_long {most : Nat} {list : List (Film × Nat)} (film : Film) (place : Option Nat)
    (h : list.length ≤ most) : (stop most list film place).length ≤ most := by
  cases place with
  | none => exact Nat.le_trans (List.length_filter_le ..) h
  | some place => simp only [stop, List.length_take]; omega

/-- A film goes on where a person stopped. -/
theorem goes_on_there {most : Nat} (h : 0 < most) (list : List (Film × Nat)) (film : Film)
    (place : Nat) : placeOf (stop most list film (some place)) film = some place := by
  cases most with
  | zero => omega
  | succ most => simp [stop, placeOf]

/-- Nothing of a film stays that is forgotten. -/
theorem forgets (most : Nat) (list : List (Film × Nat)) (film : Film) :
    placeOf (stop most list film none) film = none := by
  simp [stop, placeOf]

/-- To forget a film changes no other one. -/
theorem forgets_no_other (most : Nat) (list : List (Film × Nat)) {film other : Film}
    (h : other ≠ film) : placeOf (stop most list film none) other = placeOf list other := by
  induction list with
  | nil => rfl
  | cons entry rest ih =>
    simp only [stop, placeOf] at ih ⊢
    by_cases first : entry.1 = film
    · have : entry.1 ≠ other := fun same => h (same ▸ first)
      simpa [List.filter_cons, first, List.find?_cons, this, Ne.symm h] using ih
    · by_cases same : entry.1 = other
      · simp [same, h]
      · simpa [List.filter_cons, first, List.find?_cons, same] using ih

/-- A place that is remembered lies inside the film. -/
theorem lies_inside {place length minute : Nat} (h : isBetween place length minute) :
    place < length := by
  unfold isBetween at h; omega

end VideoProofs
