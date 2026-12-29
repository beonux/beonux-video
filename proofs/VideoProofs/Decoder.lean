-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # When a turn is over, and the times in it

A model of `Ends` and `Sink::place` in `decoder/src/sink.rs`. A film has a sink for its
pictures and one for its sound. The window hears of the end once, from the last of them. -/

namespace Decoder

/-- `over` holds, for each sink, the turn that it has finished. -/
structure Ends where
  count : Nat
  over : List (Option Nat)
  failed : Bool

/-- `Ends::are_over` -/
def Ends.areOver (ends : Ends) (turn : Nat) : Prop :=
  ends.failed = false ∧ (ends.over ≠ [] ∧ ends.count ≤ ends.over.length) ∧ ∀ sink ∈ ends.over, sink = some turn

/-- `Turns::end`, up to its answer: this sink has finished the turn. -/
def Ends.finish (ends : Ends) (sink turn : Nat) : Ends :=
  { ends with over := ends.over.set sink (some turn) }

/-- When at least as many sinks are there as were expected, a turn is over exactly when each of
them has finished it. That holds too for pictures that come when only sound was expected. -/
theorem over_when_all_have_finished {ends : Ends} (whole : ends.failed = false)
    (there : ends.over ≠ [] ∧ ends.count ≤ ends.over.length) (turn : Nat) : ends.areOver turn ↔ ∀ sink ∈ ends.over, sink = some turn :=
  ⟨fun over => over.2.2, fun all => ⟨whole, there, all⟩⟩

/-- A film without pictures and sound is never over, so the window hears what is wrong with it. -/
theorem nothing_is_not_over {ends : Ends} (none : ends.over = []) (turn : Nat) :
    ¬ ends.areOver turn := fun over => over.2.1.1 none

/-- Only the last sink ends a turn: before that the turn was not over, as this sink had not
finished it. So the window hears of the end once. -/
theorem only_the_last_ends_it {ends : Ends} {sink turn : Nat} (is : sink < ends.over.length)
    (new : ends.over[sink] ≠ some turn) : ¬ ends.areOver turn :=
  fun over => new (over.2.2 _ (List.getElem_mem is))

/-- What one sink finishes takes nothing from another turn that it had not finished either. -/
theorem another_turn_is_not_over {ends : Ends} {sink turn other : Nat}
    (is : sink < ends.over.length) (differ : turn ≠ other) :
    ¬ (ends.finish sink turn).areOver other := by
  have inside : sink < (ends.finish sink turn).over.length := by simpa [Ends.finish] using is
  exact only_the_last_ends_it inside (by simp [Ends.finish, differ])

open Classical in
/-- `Turns::fail`: a turn that is over does not fail any more. -/
noncomputable def Ends.fail (ends : Ends) (turn : Nat) : Ends :=
  { ends with failed := !decide (ends.areOver turn) }

/-- The window hears of the end of a turn or of a trouble, and never of both: once a film has
failed no turn is over, whichever sink comes to its end afterwards. -/
theorem a_failed_film_has_no_end {ends : Ends} {turn : Nat} (goes_on : ¬ ends.areOver turn)
    (sink other : Nat) : ¬ ((ends.fail turn).finish sink other).areOver other := by
  have failed : (ends.fail turn).failed = true := by simp [Ends.fail, goes_on]
  intro over
  have whole : (ends.fail turn).failed = false := over.1
  simp [failed] at whole

/-- A turn that is over stays over, and the window hears of no trouble. -/
theorem a_turn_that_is_over_does_not_fail {ends : Ends} {turn : Nat} (over : ends.areOver turn) :
    (ends.fail turn).failed = false := by
  simp [Ends.fail, over]

/-- `Sink::place`: the time that a piece gets, after the one before it. -/
def place (last : Nat) (time : Option Nat) (start : Nat) : Nat :=
  max ((time.map (· - start)).getD last) last

/-- The times of a turn never go back, whatever a damaged film says. -/
theorem times_never_go_back (last : Nat) (time : Option Nat) (start : Nat) :
    last ≤ place last time start := Nat.le_max_right _ _

/-- In a whole film each piece keeps its own time, counted from where the film begins. -/
theorem a_whole_film_keeps_its_times {last time start : Nat} (goes_on : last ≤ time - start) :
    place last (some time) start = time - start := by
  simp [place, Nat.max_eq_left goes_on]

end Decoder
