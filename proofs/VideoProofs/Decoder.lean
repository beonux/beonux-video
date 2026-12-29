-- SPDX-License-Identifier: MIT OR Apache-2.0

/-! # When a turn is over, and the times in it

A model of `Ends` and `Sink::place` in `decoder/src/sink.rs`. A film has a sink for its
pictures and one for its sound. The window hears of the end once, from the last of them. -/

namespace Decoder

/-- `over` holds, for each sink, the turn that it has finished. -/
structure Ends where
  count : Nat
  over : List (Option Nat)

/-- `Ends::are_over` -/
def Ends.areOver (ends : Ends) (turn : Nat) : Prop :=
  ends.count ≤ ends.over.length ∧ ∀ sink ∈ ends.over, sink = some turn

/-- `Turns::end`, up to its answer: this sink has finished the turn. -/
def Ends.finish (ends : Ends) (sink turn : Nat) : Ends :=
  { ends with over := ends.over.set sink (some turn) }

/-- When at least as many sinks are there as were expected, a turn is over exactly when each of
them has finished it. That holds too for pictures that come when only sound was expected. -/
theorem over_when_all_have_finished {ends : Ends} (there : ends.count ≤ ends.over.length)
    (turn : Nat) : ends.areOver turn ↔ ∀ sink ∈ ends.over, sink = some turn :=
  ⟨And.right, fun all => ⟨there, all⟩⟩

/-- Only the last sink ends a turn: before that the turn was not over, as this sink had not
finished it. So the window hears of the end once. -/
theorem only_the_last_ends_it {ends : Ends} {sink turn : Nat} (is : sink < ends.over.length)
    (new : ends.over[sink] ≠ some turn) : ¬ ends.areOver turn :=
  fun over => new (over.2 _ (List.getElem_mem is))

/-- What one sink finishes takes nothing from another turn that it had not finished either. -/
theorem another_turn_is_not_over {ends : Ends} {sink turn other : Nat}
    (is : sink < ends.over.length) (differ : turn ≠ other) :
    ¬ (ends.finish sink turn).areOver other := by
  have inside : sink < (ends.finish sink turn).over.length := by simpa [Ends.finish] using is
  exact only_the_last_ends_it inside (by simp [Ends.finish, differ])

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
