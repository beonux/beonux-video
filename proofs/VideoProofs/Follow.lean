-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: MIT OR Apache-2.0
import VideoProofs.Place

/-! # Pictures and sound together

Models of `Follow::hear` in `src/follow.rs` and `Queue::take_due` in `src/queue.rs`. -/

namespace VideoProofs

structure Follow where
  start : Nat
  heard : Nat
  moved : Nat
  isAlone : Bool

/-- `follow::PATIENCE` -/
def patience : Nat := 300000000

/-- `Follow::hear`: what it keeps, and whether it takes the film to the place of the sound. -/
def Follow.hear (follow : Follow) (heard there now : Nat) : Follow × Bool :=
  let moves := decide (heard > follow.heard)
  let at_ := if moves then { follow with heard := heard, moved := now } else follow
  let comes := moves || decide (heard < there)
  let isLate := decide (now - at_.moved > patience)
  let isAlone := !moves && (follow.isAlone || (comes && isLate))
  ({ at_ with isAlone := isAlone }, comes && !isAlone)

/-- `Playing::follow`: the place of the sound. -/
def Follow.place (follow : Follow) (percent end_ : Nat) : Nat :=
  reached follow.start follow.heard percent end_

/-- Whenever more of the sound was heard, the film is where the sound is, also when it had gone
on alone. So picture and sound are never apart for longer than from one look to the next. -/
theorem goes_with_the_sound {follow : Follow} {heard : Nat} (more : heard > follow.heard)
    (there now percent end_ : Nat) :
    (follow.hear heard there now).2 = true ∧
      (follow.hear heard there now).1.place percent end_ =
        reached follow.start heard percent end_ := by
  simp [Follow.hear, Follow.place, more]

/-- A sound that stands still holds the film only for as long as its patience. -/
theorem a_silent_sound_holds_no_film {follow : Follow} {heard now : Nat}
    (silent : heard ≤ follow.heard) (late : now - follow.moved > patience) (there : Nat) :
    (follow.hear heard there now).2 = false := by
  have not_more : ¬ follow.heard < heard := by omega
  by_cases some_left : heard < there <;> simp [Follow.hear, not_more, late, some_left]

/-- A film that goes on alone stays alone until more is heard. A pause does not bring it back. -/
theorem stays_alone {follow : Follow} {heard : Nat} (alone : follow.isAlone = true)
    (silent : heard ≤ follow.heard) (there now : Nat) :
    (follow.hear heard there now).2 = false ∧ (follow.hear heard there now).1.isAlone = true := by
  have not_more : ¬ follow.heard < heard := by omega
  simp [Follow.hear, not_more, alone]

/-- `Queue::take_due`, with the times of the pictures: the one to show, and those that wait. -/
def takeDue (place : Nat) : Bool → List Nat → Option Nat × List Nat
  | _, [] => (none, [])
  | isNew, time :: rest =>
    if isNew || decide (time ≤ place) then
      let later := takeDue place false rest
      (later.1.or (some time), later.2)
    else (none, time :: rest)

/-- The last picture that is due is shown, those before it are left out, and no other is. -/
theorem shows_the_last_that_is_due (place : Nat) (times : List Nat) :
    takeDue place false times =
      ((times.takeWhile (· ≤ place)).getLast?, times.dropWhile (· ≤ place)) := by
  induction times with
  | nil => rfl
  | cons time rest ih =>
    by_cases due : time ≤ place
    · simp only [takeDue, due, decide_true, Bool.or_true, ite_true, ih]
      simp [due, List.getLast?_cons]
    · simp [takeDue, due]

/-- After the first one, no picture is shown before its time. -/
theorem never_too_early {place time : Nat} {times : List Nat}
    (shown : (takeDue place false times).1 = some time) : time ≤ place := by
  rw [shows_the_last_that_is_due] at shown
  have inside := List.mem_of_getLast? shown
  have due := List.all_eq_true.mp (List.all_takeWhile (p := (· ≤ place)) (l := times)) time inside
  simpa using due

/-- A person who jumps sees a picture as soon as one is there. -/
theorem the_first_is_shown_at_once (place time : Nat) (rest : List Nat) :
    (takeDue place true (time :: rest)).1 ≠ none := by
  cases later : (takeDue place false rest).1 <;> simp [takeDue, later]

end VideoProofs
