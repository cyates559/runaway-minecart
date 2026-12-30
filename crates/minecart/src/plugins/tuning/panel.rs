//! What the tuning panel does, without drawing or devices: the tabs and their pages, what the focus
//! is on, a number being typed, and the list of what was changed. `super` turns the pad, the keys
//! and the mouse into these calls; `super::view` draws what comes of them.

use super::settings::{changed, Page, Setting, Shape, Values, SETTINGS};
use crate::plugins::cart_model::CartStyle;
use crate::plugins::xp::Press;

/// A row's height and what stands over the first one in its page, in the desktop's own pixels.
pub const ROW: f32 = 23.0;
pub const OVER_ROWS: f32 = 20.0;
/// Room for the focus's edge under the last one.
const UNDER: f32 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// What the user changed: what the panel opens on.
    #[default]
    Changed,
    Cart,
    Ride,
    Camera,
    Picture,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::Changed,
        Tab::Cart,
        Tab::Ride,
        Tab::Camera,
        Tab::Picture,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tab::Changed => "Changed",
            Tab::Cart => "Cart",
            Tab::Ride => "Ride",
            Tab::Camera => "Camera",
            Tab::Picture => "Picture",
        }
    }

    pub fn pages(self) -> &'static [Page] {
        match self {
            Tab::Changed => &[],
            Tab::Cart => &[
                Page::Wheels,
                Page::Tub,
                Page::Planks,
                Page::Steel,
                Page::Colours,
            ],
            Tab::Ride => &[Page::Balance, Page::Speed, Page::Air, Page::Runaway],
            Tab::Camera => &[Page::Camera],
            Tab::Picture => &[Page::Picture],
        }
    }
}

/// Something the focus can be on. A row is a setting's place in [`SETTINGS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Tab(Tab),
    /// The cart to start from.
    Preset,
    Look,
    /// A page of the tab, by its place in [`Tab::pages`].
    Part(usize),
    Row(usize),
    Copy,
    Load,
    Reset,
    Restart,
}

/// What the panel cannot do by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Copy,
    Load,
    Restart,
    Look,
    Close,
}

/// A number being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typing {
    pub row: usize,
    pub text: String,
    /// The number that was there, all of it picked: the first key replaces it.
    pub picked: bool,
}

/// No number is longer than this.
const LONGEST: usize = 9;

#[derive(Debug, Clone)]
pub struct Panel {
    pub tab: Tab,
    /// The page each tab was left on.
    part: [usize; Tab::ALL.len()],
    pub focus: Spot,
    /// The rows of Changed. One that is pulled back to its start stays until the tab is opened
    /// again, so that no row goes from under the hand.
    listed: Vec<usize>,
    /// How far Changed is scrolled down, in the desktop's own pixels.
    pub scroll: f32,
    /// The focus went to a row that may be out of sight.
    pub seek: bool,
    pub typing: Option<Typing>,
    /// The user's own cart, kept while they look at the presets.
    own: Option<CartStyle>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            part: [0; Tab::ALL.len()],
            focus: Spot::Tab(Tab::default()),
            listed: Vec::new(),
            scroll: 0.0,
            seek: false,
            typing: None,
            own: None,
        }
    }
}

impl Panel {
    /// The page that is open; none on Changed.
    pub fn page(&self) -> Option<Page> {
        self.tab.pages().get(self.open_part()).copied()
    }

    pub fn open_part(&self) -> usize {
        self.part[self.tab as usize]
    }

    /// The settings on it, top to bottom.
    pub fn rows(&self) -> Vec<usize> {
        match self.page() {
            None => self.listed.clone(),
            Some(page) => (0..SETTINGS.len())
                .filter(|i| SETTINGS[*i].page == page)
                .collect(),
        }
    }

    /// Everything the focus can be on, line by line.
    pub fn lines(&self) -> Vec<Vec<Spot>> {
        let mut lines = vec![vec![Spot::Tab(self.tab)]];
        if self.tab == Tab::Cart {
            lines.push(vec![Spot::Preset, Spot::Look]);
        }
        if self.tab.pages().len() > 1 {
            lines.push(vec![Spot::Part(self.open_part())]);
        }
        lines.extend(self.rows().into_iter().map(|i| vec![Spot::Row(i)]));
        lines.push(if self.tab == Tab::Changed {
            vec![Spot::Copy, Spot::Load, Spot::Reset, Spot::Restart]
        } else {
            vec![Spot::Copy, Spot::Reset, Spot::Restart]
        });
        lines
    }

    fn at(&self) -> (usize, usize) {
        let lines = self.lines();
        let on = |l: &Vec<Spot>| l.iter().position(|s| *s == self.focus);
        let at = lines.iter().enumerate();
        at.filter_map(|(n, l)| Some((n, on(l)?)))
            .next()
            .unwrap_or((0, 0))
    }

    pub fn open_tab(&mut self, tab: Tab, now: &Values, home: &Values) {
        self.tab = tab;
        self.focus = Spot::Tab(tab);
        self.list_anew(now, home);
    }

    fn open_page(&mut self, part: usize) {
        self.part[self.tab as usize] = part;
        self.focus = Spot::Part(part);
    }

    /// The panel came up: what was changed, first of all.
    pub fn arrive(&mut self, now: &Values, home: &Values) {
        self.typing = None;
        self.list_anew(now, home);
        if self.at() == (0, 0) {
            self.focus = Spot::Tab(self.tab);
        }
    }

    fn list_anew(&mut self, now: &Values, home: &Values) {
        self.listed = changed(now, home);
        self.scroll = 0.0;
    }

    /// What was changed since (F3, F4, or here) joins the list.
    pub fn keep_list(&mut self, now: &Values, home: &Values) {
        for i in changed(now, home) {
            if !self.listed.contains(&i) {
                self.listed.push(i);
            }
        }
    }

    /// One value back to its start; on Changed its row goes.
    pub fn put_back(&mut self, row: usize, now: &mut Values, home: &Values) {
        let s = &SETTINGS[row];
        if s.is_players() {
            return;
        }
        (s.set)(now, (s.get)(home));
        self.typing = None;
        if self.tab != Tab::Changed {
            return;
        }
        if let Some(at) = self.listed.iter().position(|i| *i == row) {
            self.listed.remove(at);
            if self.focus == Spot::Row(row) {
                let next = self.listed.get(at).or(self.listed.last());
                self.focus = next.map_or(Spot::Tab(self.tab), |i| Spot::Row(*i));
            }
        }
    }

    /// The page's values back to their start; on Changed, all there are.
    fn reset(&mut self, now: &mut Values, home: &Values) {
        let all = self.tab == Tab::Changed;
        let rows = if all {
            (0..SETTINGS.len()).collect()
        } else {
            self.rows()
        };
        for s in rows.into_iter().map(|i| &SETTINGS[i]) {
            if s.changed(now, home) {
                (s.set)(now, (s.get)(home));
            }
        }
        if all {
            self.list_anew(now, home);
        }
    }

    /// The next cart to start from: the game's own first, then the older ones, and the user's again.
    fn next_cart(&mut self, cart: &mut CartStyle) {
        let n = CartStyle::PRESETS.len();
        let start = CartStyle::default().preset_index().unwrap_or(0);
        let next = match cart.preset_index() {
            None => {
                self.own = Some(*cart);
                start
            }
            Some(i) => (i + 1) % n,
        };
        *cart = match self.own {
            Some(own) if next == start && cart.preset_index().is_some() => own,
            _ => CartStyle::PRESETS[next].1,
        };
    }

    /// The focus's button is pressed, or the mouse clicked it.
    pub fn choose(&mut self, spot: Spot, now: &mut Values, home: &Values) -> Option<Deed> {
        self.finish_typing(now);
        match spot {
            Spot::Tab(tab) => self.open_tab(tab, now, home),
            Spot::Part(part) => self.open_page(part),
            Spot::Preset => self.next_cart(&mut now.cart),
            Spot::Row(row) => {
                let s = &SETTINGS[row];
                match s.shape {
                    Shape::Slide { .. } => self.type_in(row, now),
                    Shape::Tick => s.nudge(now, if (s.get)(now) > 0.5 { -1 } else { 1 }),
                    Shape::Pick(_) => s.nudge(now, 1),
                }
            }
            Spot::Reset => self.reset(now, home),
            Spot::Copy => return Some(Deed::Copy),
            Spot::Load => return Some(Deed::Load),
            Spot::Restart => return Some(Deed::Restart),
            Spot::Look => return Some(Deed::Look),
        }
        None
    }

    /// A press of the pad or the keys.
    pub fn hear(&mut self, press: Press, now: &mut Values, home: &Values) -> Option<Deed> {
        if self.typing.is_some() {
            match press {
                Press::Back => {
                    self.typing = None;
                    return None;
                }
                Press::Choose => {
                    self.finish_typing(now);
                    return None;
                }
                _ => self.finish_typing(now),
            }
        }
        match press {
            Press::Up => self.up_down(-1),
            Press::Down => self.up_down(1),
            Press::Left => self.left_right(-1, now, home),
            Press::Right => self.left_right(1, now, home),
            Press::Choose => return self.choose(self.focus, now, home),
            // X takes the value back: a slip here must not throw the ride away.
            Press::NewRide => {
                if let Spot::Row(row) = self.focus {
                    self.put_back(row, now, home);
                }
            }
            Press::Back => return Some(Deed::Close),
            _ => {}
        }
        None
    }

    fn up_down(&mut self, by: i32) {
        let lines = self.lines();
        let (line, across) = self.at();
        let to = &lines[ring(line, by, lines.len())];
        self.focus = to[across.min(to.len() - 1)];
        self.seek = true;
    }

    /// Along a line of buttons; on the tabs, to the next page; on a value, a step of it.
    fn left_right(&mut self, by: i32, now: &mut Values, home: &Values) {
        match self.focus {
            Spot::Tab(tab) => {
                let to = ring(tab as usize, by, Tab::ALL.len());
                self.open_tab(Tab::ALL[to], now, home);
            }
            Spot::Part(part) => self.open_page(ring(part, by, self.tab.pages().len())),
            Spot::Row(row) => SETTINGS[row].nudge(now, by.into()),
            _ => {
                let (line, across) = self.at();
                let line = &self.lines()[line];
                self.focus = line[ring(across, by, line.len())];
            }
        }
    }

    /// The setting a held left or right goes on with.
    pub fn slider(&self) -> Option<&'static Setting> {
        match self.focus {
            Spot::Row(row) => {
                Some(&SETTINGS[row]).filter(|s| matches!(s.shape, Shape::Slide { .. }))
            }
            _ => None,
        }
    }

    /// The mouse is over it.
    pub fn point_at(&mut self, spot: Spot) {
        // (A tab or a page that is not open can be clicked, but the focus stays on the open one.)
        if self.lines().iter().any(|l| l.contains(&spot)) {
            self.focus = spot;
        }
    }

    pub fn type_in(&mut self, row: usize, now: &mut Values) {
        self.finish_typing(now);
        self.focus = Spot::Row(row);
        self.typing = Some(Typing {
            row,
            text: SETTINGS[row].number(now),
            picked: true,
        });
    }

    pub fn key(&mut self, c: char) {
        let Some(t) = &mut self.typing else { return };
        if !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-')) {
            return;
        }
        if std::mem::take(&mut t.picked) {
            t.text.clear();
        }
        if t.text.len() < LONGEST {
            t.text.push(c);
        }
    }

    pub fn erase(&mut self) {
        if let Some(t) = &mut self.typing {
            if std::mem::take(&mut t.picked) {
                t.text.clear();
            } else {
                t.text.pop();
            }
        }
    }

    /// The number stands; what is no number leaves the value as it was.
    pub fn finish_typing(&mut self, now: &mut Values) {
        if let Some(t) = self.typing.take().filter(|t| !t.picked) {
            SETTINGS[t.row].typed(now, &t.text);
        }
    }

    /// Scroll so that the focus's row is seen in a list `room` high.
    pub fn show_focus(&mut self, room: f32) {
        if !std::mem::take(&mut self.seek) {
            return;
        }
        let Spot::Row(row) = self.focus else { return };
        let Some(n) = self.rows().iter().position(|i| *i == row) else {
            return;
        };
        let top = n as f32 * ROW;
        // (With the first row, what stands over it.)
        let over = if n == 0 { 0.0 } else { top + OVER_ROWS };
        self.scroll = self
            .scroll
            .min(over)
            .max(top + OVER_ROWS + ROW + UNDER - room)
            .max(0.0);
    }
}

/// `by` further along `n` things in a ring.
fn ring(at: usize, by: i32, n: usize) -> usize {
    (at as i32 + by).rem_euclid(n as i32) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str) -> usize {
        SETTINGS.iter().position(|s| s.key == key).unwrap()
    }

    #[test]
    fn every_setting_is_on_one_page_and_every_page_can_be_reached_with_the_pad() {
        let home = Values::default();
        let mut now = home;
        let mut p = Panel::default();
        let mut seen = Vec::new();
        for tab in Tab::ALL {
            assert_eq!((p.tab, p.focus), (tab, Spot::Tab(tab)));
            for part in 0..tab.pages().len().max(1) {
                if tab.pages().len() > 1 {
                    let to = Spot::Part(part);
                    p.focus = Spot::Tab(tab);
                    while p.focus != to {
                        p.hear(Press::Down, &mut now, &home);
                    }
                }
                let from = p.focus;
                for _ in 0..p.lines().len() {
                    if let Spot::Row(i) = p.focus {
                        seen.push(i);
                    }
                    p.hear(Press::Down, &mut now, &home);
                }
                assert_eq!(p.focus, from, "round at the end");
                if tab.pages().len() > 1 {
                    p.hear(Press::Right, &mut now, &home);
                }
            }
            p.focus = Spot::Tab(tab);
            p.hear(Press::Right, &mut now, &home);
        }
        assert_eq!(p.tab, Tab::Changed, "round at the end");
        seen.sort_unstable();
        assert_eq!(seen, (0..SETTINGS.len()).collect::<Vec<_>>());
        assert!(changed(&now, &home).is_empty(), "only looked at");
    }

    #[test]
    fn what_was_changed_is_listed_and_goes_back_one_by_one() {
        let home = Values::default();
        let mut now = home;
        let mut p = Panel::default();
        p.arrive(&now, &home);
        assert!(p.rows().is_empty());
        let (recess, h) = (row("recess"), row("h"));
        SETTINGS[h].nudge(&mut now, 2);
        SETTINGS[recess].nudge(&mut now, 2);
        p.keep_list(&now, &home);
        assert_eq!(p.rows(), [recess, h]);
        // Stepped back to its start, the row stays under the focus.
        p.focus = Spot::Row(recess);
        p.hear(Press::Left, &mut now, &home);
        p.hear(Press::Left, &mut now, &home);
        p.keep_list(&now, &home);
        assert_eq!(changed(&now, &home), [h]);
        assert_eq!(p.rows(), [recess, h]);
        // X puts one back, and the focus goes to the next.
        p.hear(Press::Right, &mut now, &home);
        p.hear(Press::NewRide, &mut now, &home);
        assert_eq!(now.cart, home.cart);
        assert_eq!((p.rows(), p.focus), (vec![h], Spot::Row(h)));
        p.choose(Spot::Reset, &mut now, &home);
        assert!(p.rows().is_empty());
        assert_eq!(now.sim, home.sim);
        assert!(p.lines().concat().contains(&Spot::Load));
    }

    #[test]
    fn a_reset_is_for_its_page_and_never_for_easy_or_hard() {
        let home = Values::default();
        let mut now = home;
        let mut p = Panel::default();
        now.sim.roll_mode = minecart_sim::RollMode::Physical;
        SETTINGS[row("h")].nudge(&mut now, 1);
        SETTINGS[row("gravity")].nudge(&mut now, 1);
        p.open_tab(Tab::Ride, &now, &home);
        assert_eq!(p.page(), Some(Page::Balance));
        p.choose(Spot::Reset, &mut now, &home);
        assert_eq!(changed(&now, &home), [row("gravity")]);
        p.open_tab(Tab::Changed, &now, &home);
        p.choose(Spot::Reset, &mut now, &home);
        assert!(changed(&now, &home).is_empty());
        assert_eq!(now.sim.roll_mode, minecart_sim::RollMode::Physical);
    }

    #[test]
    fn a_number_is_typed_over_the_old_one() {
        let home = Values::default();
        let mut now = home;
        let mut p = Panel::default();
        p.open_tab(Tab::Cart, &now, &home);
        let wheel = row("wheel_radius");
        p.choose(Spot::Row(wheel), &mut now, &home);
        assert_eq!(p.typing.as_ref().unwrap().text, "36");
        "4x1".chars().for_each(|c| p.key(c));
        p.erase();
        p.key('0');
        assert_eq!(p.hear(Press::Choose, &mut now, &home), None);
        assert_eq!((now.cart.wheel_radius, &p.typing), (0.2, &None));
        // B leaves the value as it was, and only then closes the window.
        p.choose(Spot::Row(wheel), &mut now, &home);
        p.key('9');
        assert_eq!(p.hear(Press::Back, &mut now, &home), None);
        assert_eq!(now.cart.wheel_radius, 0.2);
        assert_eq!(p.hear(Press::Back, &mut now, &home), Some(Deed::Close));
        // Emptied, or left alone, it changes nothing.
        p.type_in(wheel, &mut now);
        p.erase();
        p.finish_typing(&mut now);
        p.type_in(wheel, &mut now);
        p.finish_typing(&mut now);
        assert_eq!(now.cart.wheel_radius, 0.2);
    }

    #[test]
    fn the_users_own_cart_comes_round_again_after_the_presets() {
        let home = Values::default();
        let mut now = home;
        let mut p = Panel::default();
        p.choose(Spot::Preset, &mut now, &home);
        assert_eq!(now.cart.preset_index(), Some(0), "nothing of their own yet");
        now = home;
        now.cart.recess = 0.055;
        let own = now.cart;
        let mut met = Vec::new();
        for _ in 0..CartStyle::PRESETS.len() {
            p.choose(Spot::Preset, &mut now, &home);
            met.push(now.cart.preset_index());
        }
        assert_eq!(met[0], home.cart.preset_index(), "the game's own first");
        assert!(met.iter().all(Option::is_some));
        p.choose(Spot::Preset, &mut now, &home);
        assert_eq!(now.cart, own);
    }

    #[test]
    fn the_list_follows_the_focus() {
        let home = Values::default();
        let mut now = home;
        now.cart = CartStyle::PRESETS[0].1;
        let mut p = Panel::default();
        p.arrive(&now, &home);
        let rows = p.rows();
        assert!(rows.len() > 20, "{}", rows.len());
        let room = 300.0;
        for i in &rows {
            p.focus = Spot::Row(*i);
            p.seek = true;
            p.show_focus(room);
        }
        let all = OVER_ROWS + rows.len() as f32 * ROW;
        assert_eq!(p.scroll, all + UNDER - room, "the last row at the foot");
        p.focus = Spot::Row(rows[0]);
        p.seek = true;
        p.show_focus(room);
        assert_eq!(p.scroll, 0.0);
    }
}
