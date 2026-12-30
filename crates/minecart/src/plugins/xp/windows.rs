//! The window system behind the pause screen's desktop: which windows are open, which one is in
//! front, where they stand, what the focus is on, and the Tools menu. Nothing here draws or
//! reads a device: `super` turns the pad, the keys and the mouse into these calls and draws what
//! comes of them, so all of it is tested without a game.
//!
//! Lengths are the desktop's own pixels ([`super::look::HEIGHT`] of them from top to bottom,
//! whatever the screen).

use bevy::prelude::{Resource, Vec2};

use crate::plugins::display::DisplayKind;
use crate::plugins::ride_cam::Follow;

/// The windows there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Win {
    /// The pause window: the ride that is running.
    Ride,
    Controls,
    Display,
    About,
    /// The number pad for a seed: a gamepad has no digits.
    Seed,
    /// The tuning panel. It stands over the ride too, and hears and draws itself (`super::super::tuning`):
    /// here it is a window among the others.
    Tuning,
}

impl Win {
    pub const ALL: [Win; 6] = [
        Win::Ride,
        Win::Controls,
        Win::Display,
        Win::About,
        Win::Seed,
        Win::Tuning,
    ];

    fn no(self) -> usize {
        self as usize
    }

    pub fn title(self) -> &'static str {
        match self {
            Win::Ride => "Runaway Minecart",
            Win::Controls => "Controls",
            Win::Display => "Display Properties",
            Win::About => "About Runaway Minecart",
            Win::Seed => "Pick a Seed",
            Win::Tuning => "Tuning",
        }
    }

    /// Its name on the taskbar's button.
    pub fn short_title(self) -> &'static str {
        match self {
            Win::Display => "Display",
            Win::About => "About",
            win => win.title(),
        }
    }

    /// What can be chosen in it, top to bottom.
    pub fn items(self) -> &'static [Item] {
        match self {
            Win::Ride => &[
                Item::Resume,
                Item::Retry,
                Item::NewSeed,
                Item::StepSeed(-1),
                Item::StepSeed(1),
                Item::Open(Win::Seed),
                Item::RideSeed,
                Item::Balance,
                Item::NextDisplay,
                Item::Open(Win::Display),
                Item::Quit,
            ],
            Win::Controls | Win::About => &[Item::Close],
            Win::Display => &[
                Item::Mode(DisplayKind::Windowed),
                Item::Mode(DisplayKind::FullscreenWindowed),
                Item::Mode(DisplayKind::Fullscreen),
                Item::Readout { dev: false },
                Item::Readout { dev: true },
                Item::Camera(Follow::Rails),
                Item::Camera(Follow::Cinematic),
                Item::Resolution,
                Item::Close,
            ],
            Win::Seed => &[
                Item::Digit('1'),
                Item::Digit('2'),
                Item::Digit('3'),
                Item::Digit('4'),
                Item::Digit('5'),
                Item::Digit('6'),
                Item::Digit('7'),
                Item::Digit('8'),
                Item::Digit('9'),
                Item::Erase,
                Item::Digit('0'),
                Item::RideSeed,
            ],
            Win::Tuning => &[],
        }
    }

    /// How many of them stand side by side in each line, top to bottom.
    fn lines(self) -> &'static [usize] {
        match self {
            // (The fourth is the seed's: two arrows, Digits... and Ride; the sixth the display's,
            // with the button to its settings.)
            Win::Ride => &[1, 1, 1, 4, 1, 2, 1],
            Win::Controls | Win::About => &[1],
            Win::Display => &[1; 9],
            Win::Seed => &[PAD_COLUMNS; 4],
            Win::Tuning => &[],
        }
    }

    /// The line item `at` stands in, that line's first item, and how many are in it.
    fn line_of(self, at: usize) -> (usize, usize, usize) {
        let mut first = 0;
        for (line, n) in self.lines().iter().enumerate() {
            if at < first + n {
                return (line, first, *n);
            }
            first += n;
        }
        (0, 0, self.lines()[0])
    }

    /// Where it opens the first time. The cart is in the middle of the picture, so the pause
    /// window stands to its left.
    fn first_place(self) -> Vec2 {
        match self {
            Win::Ride => Vec2::new(16.0, 40.0),
            Win::Controls => Vec2::new(520.0, 16.0),
            Win::Display => Vec2::new(486.0, 90.0),
            Win::About => Vec2::new(486.0, 170.0),
            Win::Seed => Vec2::new(486.0, 150.0),
            // (At the right edge, wherever that is: the panel sees to it.)
            Win::Tuning => Vec2::new(672.0, 10.0),
        }
    }
}

/// The number pad's keys side by side.
pub const PAD_COLUMNS: usize = 3;

/// Everything that can be chosen, in a window or in the Tools menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Resume,
    Retry,
    NewSeed,
    /// An arrow beside the seed: one less, one more; held, it counts on (`super::held_steps`).
    StepSeed(i64),
    /// The number pad's keys.
    Digit(char),
    Erase,
    /// Ride the seed shown, whether it is another or not.
    RideSeed,
    /// Who holds the cart's balance: easy or hard.
    Balance,
    /// The pause window's Display row: the next of the three modes.
    NextDisplay,
    Quit,
    /// Close the window it stands in.
    Close,
    Open(Win),
    Mode(DisplayKind),
    /// The speed and distance alone, or the full readout (F1).
    Readout {
        dev: bool,
    },
    ToggleReadout,
    /// How the camera follows the cart.
    Camera(Follow),
    /// The slider for how large the ride is drawn: left and right move it.
    Resolution,
    /// The tuning panel (F2).
    Tuning,
    /// The guide lines (F3).
    Guides,
    /// The next cart (F4).
    NextCart,
    /// The camera round the cart (F5).
    LookRound,
}

/// The Tools menu's two columns; the last of each stands in the blue strip at the bottom.
pub const START: [&[Item]; 2] = [
    &[
        Item::Resume,
        Item::Open(Win::Controls),
        Item::Open(Win::Display),
        Item::Open(Win::About),
        Item::Retry,
    ],
    &[
        Item::ToggleReadout,
        Item::Tuning,
        Item::Guides,
        Item::NextCart,
        Item::LookRound,
        Item::Quit,
    ],
];

/// An open window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pane {
    pub win: Win,
    /// In the taskbar only.
    pub min: bool,
    /// Which of [`Win::items`] has the focus.
    pub focus: usize,
}

/// What "back" (B, Esc) came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// Something on the desktop closed.
    Closed,
    /// Nothing was left to close: back to the ride.
    Resume,
}

#[derive(Resource, Debug, Clone)]
pub struct Desktop {
    /// The room for windows: the screen without the taskbar.
    pub area: Vec2,
    /// Open windows, the front one last.
    pub stack: Vec<Pane>,
    /// The same in the order they were opened: the taskbar's.
    pub tasks: Vec<Win>,
    /// The focus in the open Tools menu: column and row.
    pub start: Option<(usize, usize)>,
    /// Where each window stands, or stood when it was closed.
    places: [Vec2; Win::ALL.len()],
    sizes: [Vec2; Win::ALL.len()],
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            area: Vec2::new(1066.0, 568.0),
            stack: Vec::new(),
            tasks: Vec::new(),
            start: None,
            places: Win::ALL.map(Win::first_place),
            sizes: [Vec2::new(300.0, 200.0); Win::ALL.len()],
        }
    }
}

impl Desktop {
    /// The ride was paused: its window in front with the focus on Resume, the others where they
    /// were left.
    pub fn arrive(&mut self) {
        self.start = None;
        self.open(Win::Ride);
        if let Some(ride) = self.stack.last_mut() {
            ride.focus = 0;
        }
    }

    pub fn pane(&self, win: Win) -> Option<&Pane> {
        self.stack.iter().find(|p| p.win == win)
    }

    /// The window in front: the last that is not in the taskbar only.
    pub fn active(&self) -> Option<Win> {
        self.stack.iter().rev().find(|p| !p.min).map(|p| p.win)
    }

    /// Its place in the order of drawing, 0 at the back.
    fn depth(&self, win: Win) -> usize {
        self.stack.iter().position(|p| p.win == win).unwrap_or(0)
    }

    /// Its layer on the screen.
    pub fn layer(&self, win: Win) -> i32 {
        20 + self.depth(win) as i32
    }

    pub fn open(&mut self, win: Win) {
        if self.pane(win).is_none() {
            self.tasks.push(win);
            self.stack.push(Pane {
                win,
                min: false,
                focus: 0,
            });
        }
        self.raise(win);
    }

    /// To the front, out of the taskbar if it was there.
    pub fn raise(&mut self, win: Win) {
        if let Some(i) = self.stack.iter().position(|p| p.win == win) {
            let mut pane = self.stack.remove(i);
            pane.min = false;
            self.stack.push(pane);
            self.keep_in(win);
        }
    }

    pub fn close(&mut self, win: Win) {
        self.stack.retain(|p| p.win != win);
        self.tasks.retain(|w| *w != win);
    }

    /// It is on the screen, not in the taskbar only.
    pub fn shows(&self, win: Win) -> bool {
        self.pane(win).is_some_and(|p| !p.min)
    }

    /// Shown and hidden by one key.
    pub fn toggle(&mut self, win: Win) {
        self.start = None;
        if self.shows(win) {
            self.close(win);
        } else {
            self.open(win);
        }
    }

    pub fn minimise(&mut self, win: Win) {
        if let Some(p) = self.stack.iter_mut().find(|p| p.win == win) {
            p.min = true;
        }
    }

    /// A click on its button in the taskbar: the front window goes down, any other comes up.
    pub fn task(&mut self, win: Win) {
        self.start = None;
        if self.active() == Some(win) {
            self.minimise(win);
        } else {
            self.raise(win);
        }
    }

    /// The next window (or the one before) in the taskbar's order comes to the front.
    pub fn next(&mut self, by: i32) {
        self.start = None;
        let n = self.tasks.len() as i32;
        if n == 0 {
            return;
        }
        let at = (self.active()).and_then(|w| self.tasks.iter().position(|t| *t == w));
        let to = match at {
            Some(i) => (i as i32 + by).rem_euclid(n),
            None => 0,
        };
        self.raise(self.tasks[to as usize]);
    }

    pub fn place(&self, win: Win) -> Vec2 {
        self.places[win.no()]
    }

    pub fn move_by(&mut self, win: Win, by: Vec2) {
        self.places[win.no()] += by;
        self.keep_in(win);
    }

    /// Its size as drawn.
    pub fn measured(&mut self, win: Win, size: Vec2) {
        if self.sizes[win.no()] != size {
            self.sizes[win.no()] = size;
            self.keep_in(win);
        }
    }

    pub fn set_area(&mut self, area: Vec2) {
        if self.area != area {
            self.area = area;
            Win::ALL.into_iter().for_each(|w| self.keep_in(w));
        }
    }

    /// A window stays whole on the screen, over the taskbar; one that is larger keeps its title
    /// bar there.
    fn keep_in(&mut self, win: Win) {
        let room = (self.area - self.sizes[win.no()]).max(Vec2::ZERO);
        let place = &mut self.places[win.no()];
        *place = place.clamp(Vec2::ZERO, room);
    }

    pub fn toggle_start(&mut self) {
        self.start = match self.start {
            Some(_) => None,
            None => Some((0, 0)),
        };
    }

    /// What the focus is on: in the Tools menu while it is open, else in the front window.
    pub fn focused(&self) -> Option<Item> {
        if let Some((column, row)) = self.start {
            return START[column].get(row).copied();
        }
        let win = self.active()?;
        win.items().get(self.pane(win)?.focus).copied()
    }

    /// Digits on the keyboard go to the seed: on its line in the pause window, and on the number
    /// pad.
    pub fn typing(&self) -> bool {
        let on_its_line = matches!(
            self.focused(),
            Some(Item::StepSeed(_) | Item::Open(Win::Seed) | Item::RideSeed)
        );
        self.start.is_none() && (on_its_line || self.active() == Some(Win::Seed))
    }

    /// The keyboard changed the seed: Enter rides it.
    pub fn typed(&mut self) {
        if let Some((win, focus)) = self.front_focus() {
            if let Some(at) = win.items().iter().position(|i| *i == Item::RideSeed) {
                *focus = at;
            }
        }
    }

    /// Up (-1) and down (1), round at the ends.
    pub fn up_down(&mut self, by: i32) {
        if let Some((column, row)) = &mut self.start {
            *row = step(*row, by, START[*column].len());
        } else if let Some((win, focus)) = self.front_focus() {
            let (line, first, _) = win.line_of(*focus);
            let to = step(line, by, win.lines().len());
            let across = (*focus - first).min(win.lines()[to] - 1);
            *focus = win.lines()[..to].iter().sum::<usize>() + across;
        }
    }

    /// Left (-1) and right (1): the Tools menu's other column, the next button of a line.
    pub fn left_right(&mut self, by: i32) {
        if let Some((column, row)) = &mut self.start {
            let last = START[*column].len() - 1;
            *column = step(*column, by, START.len());
            let to = START[*column].len() - 1;
            // (The strip at the bottom goes to the strip, a line to a line.)
            *row = if *row == last { to } else { (*row).min(to - 1) };
        } else if let Some((win, focus)) = self.front_focus() {
            let (_, first, n) = win.line_of(*focus);
            *focus = first + step(*focus - first, by, n);
        }
    }

    /// The front window and its focus. (The tuning panel keeps its own.)
    fn front_focus(&mut self) -> Option<(Win, &mut usize)> {
        let win = self.active().filter(|w| *w != Win::Tuning)?;
        let pane = self.stack.iter_mut().find(|p| p.win == win)?;
        Some((win, &mut pane.focus))
    }

    /// The mouse is on item `at` of `win`, which has to be the front window: one behind does not
    /// take the focus from it.
    pub fn focus_item(&mut self, win: Win, at: usize) {
        if self.start.is_none() && self.active() == Some(win) {
            if let Some(p) = self.stack.iter_mut().find(|p| p.win == win) {
                p.focus = at.min(win.items().len().saturating_sub(1));
            }
        }
    }

    /// One step back: the Tools menu closes, else the front window; the pause window, or an
    /// empty desktop, is the way back to the ride.
    pub fn back(&mut self) -> Back {
        if self.start.take().is_some() {
            return Back::Closed;
        }
        match self.active() {
            None | Some(Win::Ride) => Back::Resume,
            Some(win) => {
                self.close(win);
                Back::Closed
            }
        }
    }
}

/// `by` further along `n` things in a ring.
fn step(at: usize, by: i32, n: usize) -> usize {
    (at as i32 + by).rem_euclid(n as i32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paused() -> Desktop {
        let mut d = Desktop::default();
        d.arrive();
        d
    }

    #[test]
    fn pausing_puts_the_ride_in_front_on_resume() {
        let mut d = paused();
        assert_eq!(d.active(), Some(Win::Ride));
        assert_eq!(d.focused(), Some(Item::Resume));
        // Left with another window in front, the pause window down and the focus elsewhere:
        d.up_down(1);
        d.minimise(Win::Ride);
        d.open(Win::Controls);
        d.toggle_start();
        d.arrive();
        assert_eq!(d.active(), Some(Win::Ride));
        assert_eq!(d.focused(), Some(Item::Resume));
        assert!(d.pane(Win::Controls).is_some(), "the others stay open");
    }

    #[test]
    fn one_window_is_in_front_and_the_taskbar_keeps_its_order() {
        let mut d = paused();
        d.open(Win::Controls);
        d.open(Win::Display);
        assert_eq!(d.active(), Some(Win::Display));
        d.open(Win::Ride);
        assert_eq!(d.active(), Some(Win::Ride));
        assert_eq!(d.stack.len(), 3, "opened again, it is the same window");
        assert_eq!(d.tasks, [Win::Ride, Win::Controls, Win::Display]);
        d.next(1);
        assert_eq!(d.active(), Some(Win::Controls));
        d.next(-1);
        d.next(-1);
        assert_eq!(d.active(), Some(Win::Display));
        d.close(Win::Display);
        assert_eq!(d.active(), Some(Win::Ride), "the one behind comes forward");
    }

    #[test]
    fn the_taskbar_puts_a_window_down_and_brings_it_up() {
        let mut d = paused();
        d.open(Win::Controls);
        d.task(Win::Controls);
        assert_eq!(d.active(), Some(Win::Ride));
        d.task(Win::Ride);
        assert_eq!(d.active(), None, "the whole picture to look at");
        assert_eq!(d.focused(), None);
        d.up_down(1);
        d.next(1);
        assert_eq!(d.active(), Some(Win::Ride));
        d.task(Win::Controls);
        assert_eq!(d.active(), Some(Win::Controls));
    }

    #[test]
    fn a_window_cannot_leave_the_screen() {
        let mut d = paused();
        d.measured(Win::Ride, Vec2::new(340.0, 400.0));
        d.move_by(Win::Ride, Vec2::splat(-5000.0));
        assert_eq!(d.place(Win::Ride), Vec2::ZERO);
        d.move_by(Win::Ride, Vec2::splat(5000.0));
        assert_eq!(d.place(Win::Ride), Vec2::new(726.0, 168.0));
        d.set_area(Vec2::new(800.0, 300.0));
        assert_eq!(
            d.place(Win::Ride),
            Vec2::new(460.0, 0.0),
            "a smaller screen"
        );
    }

    #[test]
    fn back_closes_one_thing_at_a_time_and_ends_at_the_ride() {
        let mut d = paused();
        d.open(Win::About);
        d.toggle_start();
        assert_eq!(d.back(), Back::Closed);
        assert_eq!(d.start, None);
        assert_eq!(d.back(), Back::Closed);
        assert_eq!(d.active(), Some(Win::Ride));
        assert_eq!(d.back(), Back::Resume);
        assert!(d.pane(Win::Ride).is_some());
        d.minimise(Win::Ride);
        assert_eq!(d.back(), Back::Resume);
    }

    #[test]
    fn everything_can_be_reached_with_up_down_left_right() {
        let mut d = paused();
        for win in Win::ALL.into_iter().filter(|w| *w != Win::Tuning) {
            d.open(win);
            let mut seen = Vec::new();
            for n in win.lines() {
                for _ in 0..*n {
                    seen.push(d.focused().unwrap());
                    d.left_right(1);
                }
                d.up_down(1);
            }
            assert_eq!(seen, win.items());
            assert_eq!(d.focused(), Some(win.items()[0]), "round at the end");
        }
        d.toggle_start();
        let mut seen = 0;
        for column in START {
            for item in column {
                assert_eq!(d.focused(), Some(*item));
                seen += 1;
                d.up_down(1);
            }
            d.left_right(1);
        }
        assert_eq!(seen, 11);
        // The windows that are not open yet are opened from there (the number pad: from the
        // pause window's seed).
        for win in [Win::Controls, Win::Display, Win::About] {
            assert!(START[0].contains(&Item::Open(win)));
        }
    }

    /// User, 2026-12-25: "the left/right movement of the controller stick should navigate between
    /// all these buttons".
    #[test]
    fn left_and_right_go_along_the_seeds_line() {
        let mut d = paused();
        (0..3).for_each(|_| d.up_down(1));
        let line = [
            Item::StepSeed(-1),
            Item::StepSeed(1),
            Item::Open(Win::Seed),
            Item::RideSeed,
        ];
        for item in line {
            assert_eq!(d.focused(), Some(item));
            assert!(d.typing());
            d.left_right(1);
        }
        assert_eq!(d.focused(), Some(line[0]), "round at the end");
        d.left_right(-1);
        d.up_down(1);
        assert_eq!(d.focused(), Some(Item::Balance));
        assert!(!d.typing());
        d.up_down(-1);
        // Typed on the keyboard, Enter rides it, here and on the number pad.
        d.typed();
        assert_eq!(d.focused(), Some(Item::RideSeed));
        d.open(Win::Seed);
        d.typed();
        assert_eq!(d.focused(), Some(Item::RideSeed));
    }

    /// User, 2026-12-30: "a little button next to the Display dropdown in the pause menu [...]
    /// which could take you to display settings".
    #[test]
    fn the_button_beside_display_opens_its_settings_with_the_slider() {
        let mut d = paused();
        (0..5).for_each(|_| d.up_down(1));
        assert_eq!(d.focused(), Some(Item::NextDisplay));
        d.left_right(1);
        assert_eq!(d.focused(), Some(Item::Open(Win::Display)));
        d.open(Win::Display);
        d.up_down(-1);
        d.up_down(-1);
        assert_eq!(d.focused(), Some(Item::Resolution));
        d.left_right(1);
        assert_eq!(d.focused(), Some(Item::Resolution));
    }

    #[test]
    fn the_strip_of_the_tools_menu_is_one_line() {
        let mut d = paused();
        d.toggle_start();
        d.up_down(-1);
        assert_eq!(d.focused(), Some(Item::Retry));
        d.left_right(1);
        assert_eq!(d.focused(), Some(Item::Quit));
        d.up_down(-1);
        assert_eq!(d.focused(), Some(Item::LookRound));
        d.left_right(1);
        assert_eq!(d.focused(), Some(Item::Open(Win::About)));
    }

    /// F2 over the ride, then a pause: the panel stays, the pause window is in front of it.
    #[test]
    fn the_tuning_panel_is_a_window_that_outlives_the_pause() {
        let mut d = Desktop::default();
        d.toggle(Win::Tuning);
        assert!(d.shows(Win::Tuning));
        d.arrive();
        assert_eq!(d.active(), Some(Win::Ride));
        assert_eq!(d.tasks, [Win::Tuning, Win::Ride]);
        d.next(1);
        assert_eq!((d.active(), d.focused()), (Some(Win::Tuning), None));
        d.up_down(1);
        d.left_right(1);
        d.focus_item(Win::Tuning, 3);
        assert!(!d.typing());
        // Down in the taskbar, F2 brings it up again.
        d.minimise(Win::Tuning);
        assert!(!d.shows(Win::Tuning));
        d.toggle(Win::Tuning);
        assert!(d.shows(Win::Tuning));
        d.toggle(Win::Tuning);
        assert!(d.pane(Win::Tuning).is_none());
    }

    #[test]
    fn the_mouse_takes_the_focus_in_the_front_window_only() {
        let mut d = paused();
        d.open(Win::Display);
        d.focus_item(Win::Ride, 3);
        assert_eq!(d.pane(Win::Ride).unwrap().focus, 0);
        d.focus_item(Win::Display, 2);
        assert_eq!(d.focused(), Some(Item::Mode(DisplayKind::Fullscreen)));
    }
}
