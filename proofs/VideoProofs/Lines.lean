-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # The words under the film

A model of `words_at` in `src/lines.rs`. It looks only at the lines that have begun. A line is
its first moment and the moment after its last. -/

namespace VideoProofs

/-- The lines up to the first one that has not begun. -/
def begun (place : Nat) (lines : List (Nat × Nat)) : List (Nat × Nat) :=
  lines.takeWhile fun line => decide (line.1 ≤ place)

/-- What the program shows. -/
def shown (place : Nat) (lines : List (Nat × Nat)) : List (Nat × Nat) :=
  (begun place lines).filter fun line => decide (place < line.2)

/-- In the order of their times, exactly those stand under the film whose time it is. None is
missed, and none stays too long. -/
theorem shown_when_due (place : Nat) (lines : List (Nat × Nat))
    (sorted : lines.Pairwise fun one other => one.1 ≤ other.1) :
    shown place lines = lines.filter fun line => decide (line.1 ≤ place) && decide (place < line.2) := by
  induction lines with
  | nil => rfl
  | cons first rest known =>
    obtain ⟨before, sorted⟩ := List.pairwise_cons.mp sorted
    by_cases there : first.1 ≤ place
    · have rest_shown := known sorted
      simp only [shown, begun] at rest_shown ⊢
      by_cases stays : place < first.2 <;> simp [there, stays, rest_shown]
    · have none_begun : rest.filter (fun line => decide (line.1 ≤ place) && decide (place < line.2)) = [] := by
        apply List.filter_eq_nil_iff.mpr
        intro line inside
        have := before line inside
        have late : ¬ line.1 ≤ place := by omega
        simp [late]
      simp [shown, begun, there, none_begun]

end VideoProofs
