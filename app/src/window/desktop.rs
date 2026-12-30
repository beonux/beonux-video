// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the media keys, the control centre and the lock screen reach of a film.

use std::rc::Rc;

use beonux_video::film::Time;
use beonux_video::Speed;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::deeds::toggle;
use super::Window;
use crate::player::Player;
use crate::remote::{Hold, Item, Now, Order, Remote, Status};

impl Window {
    /// The desktop reaches the window that was used last through this.
    pub fn hold(&self, remote: &Rc<Remote>) {
        let window = self.downgrade();
        let hold = remote.hold(move |order| {
            window.upgrade().inspect(|window| window.obey(&order));
        });
        hold.take();
        self.imp().hold.replace(Some(hold));
        self.connect_is_active_notify(|window| window.take_turn(window.is_active()));
        self.tell_the_desktop();
    }

    /// The window that a person uses is the one that the desktop reaches.
    pub fn take_turn(&self, is_used: bool) {
        let hold = self.imp().hold.borrow();
        hold.iter().filter(|_| is_used).for_each(Hold::take);
        drop(hold);
        self.tell_the_desktop();
    }

    pub(super) fn tell_the_desktop(&self) {
        let hold = self.imp().hold.borrow();
        hold.iter().for_each(|hold| hold.tell(self.now()));
    }

    fn now(&self) -> Now {
        let film = self.ask(|player, now| player.can_play().then(|| told(player, now)));
        let mut now = film.flatten().unwrap_or_default();
        now.item.iter_mut().for_each(|item| {
            item.number = self.imp().film.get().into();
            item.path.clone_from(&self.imp().path.borrow());
            item.title = self.parts().name.label().into();
        });
        now
    }

    fn obey(&self, order: &Order) {
        match order {
            Order::Raise => self.present(),
            Order::Quit => self.close(),
            Order::Open(path) => self.open(path),
            _ => self.change(|player, now| obey(player, order, now)),
        }
    }
}

fn told(player: &Player, now: Time) -> Now {
    let playing = player.playing();
    let is_wanted = player.is_wanted();
    Now {
        status: if is_wanted {
            Status::Playing
        } else {
            Status::Paused
        },
        item: Some(Item {
            length: playing.film().length,
            ..Item::default()
        }),
        place: playing.place(now),
        volume: if playing.is_muted() {
            0
        } else {
            playing.volume()
        },
        speed: f64::from(playing.speed().percent()) / 100.0,
        order: None,
    }
}

/// Do to the film what the desktop asks for. A film has no next one.
fn obey(player: &mut Player, order: &Order, now: Time) {
    match *order {
        Order::Play => player.play(now),
        Order::Pause => player.pause(now),
        Order::Toggle => toggle(player, now),
        Order::Stop => {
            player.pause(now);
            player.jump_to(0, now);
        }
        Order::Jump(place) => player.jump_to(place, now),
        Order::Volume(volume) => player.set_volume(volume),
        Order::Speed(speed) => player.set_speed(nearest(speed), now),
        _ => (),
    }
}

/// The speed of ours that is nearest to this one.
fn nearest(speed: f64) -> Speed {
    let far = |other: &Speed| (f64::from(other.percent()) - speed * 100.0).abs();
    let all = Speed::ALL.into_iter();
    all.min_by(|one, other| far(one).total_cmp(&far(other)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_speed_between_two_is_the_nearer_one() {
        assert_eq!(nearest(1.1), Speed::Normal);
        assert_eq!(nearest(1.2), Speed::Quick);
        assert_eq!(nearest(-3.0), Speed::Half);
        assert_eq!(nearest(f64::INFINITY), Speed::Half);
        assert_eq!(nearest(9.0), Speed::Double);
    }
}
