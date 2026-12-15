//! Emails in their own formatting inside a conversation: a web view for each open message
//! that has HTML, as tall as the email, placed where that message's body is in the
//! reader's column and clipped to it (`HtmlView::place`), so the conversation scrolls as
//! one, with every message's header and actions native around the emails.
//!
//! Heights come from the page (`HtmlView::measure`) once it has loaded, and again when its
//! width or zoom changes; they arrive as `Event`s the window's owner hands to `handle`.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui::RenderImage;

use crate::webview::HtmlView;

/// How the emails are shown: a change loads them again.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    /// Remote images allowed.
    pub images: bool,
    pub dark: bool,
    /// Light emails given a dark page (`dark_mail.js`).
    pub darkened: bool,
    /// Non-zero when this slot renders translated HTML; bumped on mode toggle.
    pub translate: u64,
}

/// Where a conversation was scrolled to at the last frame and when that changed, to tell
/// whether its emails are moving with it (`reading::email_frame`).
#[derive(Default)]
pub struct Scrolled {
    offset: gpui::Point<gpui::Pixels>,
    since: Option<std::time::Instant>,
}

impl Scrolled {
    /// How long after its last step a scroll is over: longer than between the steps of a
    /// slow scroll, which handed the email back and forth between its picture and its view
    /// at every step.
    const STILL_AFTER: std::time::Duration = std::time::Duration::from_millis(400);

    /// Notes where the conversation is scrolled to at this frame.
    pub fn note(&mut self, offset: gpui::Point<gpui::Pixels>) {
        if offset != self.offset {
            self.offset = offset;
            self.since = Some(std::time::Instant::now());
        }
    }

    /// Whether its emails are moving with it: only where an email's view reaches the
    /// screen ahead of the app's frame around it (`webview::moves_ahead_while_scrolling`),
    /// which its picture is drawn in step with until the scroll has stopped.
    pub fn moving(&self) -> bool {
        crate::webview::moves_ahead_while_scrolling()
            && self
                .since
                .is_some_and(|since| since.elapsed() < Self::STILL_AFTER)
    }
}

/// Something of the app's own drawn over the emails, which are native views above all the
/// app draws.
#[derive(Clone, Copy, PartialEq)]
pub enum Cover {
    /// A rounded hole (design points) where it sits on top of an email, such as a floating
    /// reply: the email shows around it.
    Hole((f32, f32, f32, f32)),
    /// It floats in from the window's left edge as far as this (design points), as the
    /// hidden sidebar does: the emails are clipped short of it.
    Left(f32),
}

impl Cover {
    /// As the views take it: the hole, and how far from the left the app draws over them,
    /// in window points (`zoom` the interface's, `ui::zoom`). The app measures in design
    /// points, which are window points only at 100%; at any other size the hole would sit
    /// up and left of what it is for, and smaller.
    fn in_window(cover: Option<Self>, zoom: f32) -> (Option<(f32, f32, f32, f32)>, f32) {
        match cover {
            Some(Cover::Hole((x, y, w, h))) => (Some((x * zoom, y * zoom, w * zoom, h * zoom)), 0.),
            Some(Cover::Left(left)) => (None, left * zoom),
            None => (None, 0.),
        }
    }
}

/// A message to show: its key (`message_key`) and its HTML. A message's HTML never
/// changes under its key, so it is only read when the view is made or its look changes.
pub struct Wanted<'a> {
    pub key: String,
    pub html: std::borrow::Cow<'a, str>,
    /// Shown, as its message is open. A folded one is loaded and laid out hidden, at the
    /// column's width, so its message opens straight to its height.
    pub open: bool,
    /// The thread's latest message: there at once at its height, with no opening.
    pub latest: bool,
    /// The account it is in, for the `mailto:` links in it (`None`: the window's).
    pub account: Option<&'a str>,
    /// Its quoted history alone (`quoted.rs`), shown under the message's toggle; the
    /// message's own view leaves it out.
    pub history: bool,
    /// Its remote images load although the look holds them back: its sender is one whose
    /// images always load (`reading::sender_trusted`).
    pub images: bool,
    /// Translation revision for this message (`0` for original).
    pub translate: u64,
}

pub enum Event {
    /// The page of that view has loaded.
    Loaded(u64),
    /// How tall that view's email is, in points.
    Height(u64, f32),
    /// Where in that view's email the first word a search found is, in points.
    Found(u64, f32),
    /// A picture of that view's email, read, at the width and height it was taken at.
    Snapshot(u64, Option<Arc<RenderImage>>, f32, f32),
    /// The process drawing that view's page has gone: it is blank until made again.
    Ended(u64),
    /// The reader asked for that view's email again (`Slot::retry`).
    Retry(u64),
    /// The link under the pointer in that view, or none.
    Link(u64, Option<String>),
}

/// The link under the pointer in an email, for the window to show where it goes, and
/// where it shows. It is drawn by the app, over a hole in the email (`hole`).
#[derive(Default)]
pub struct Peek {
    /// The view it is in, and where it goes.
    link: Option<(u64, String)>,
    /// Where it was last drawn (window pixels), set as it is drawn.
    pub drawn: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// The app heard the pointer move under an email: on the Mac it hears every move,
    /// over the emails too (`pointer_moved`).
    over_email: Rc<Cell<bool>>,
}

/// A picture of an email as drawn, and the size it was drawn at (`Slot::snapshot`).
struct Snapshot {
    image: Arc<RenderImage>,
    width: f32,
    height: f32,
}

/// The record a window's first look is kept in, in the account's store (`Kept`).
pub const KEPT_LOOK: &str = "first-look";

/// How much of the open email the first look keeps, from its top, in points: a screen's
/// worth, whatever is scrolled to.
const FIRST_SCREEN: f32 = 1200.;

/// A picture of the open email's first screen as it was drawn, kept in the account's
/// store (encrypted, as its mail is) when the window is left. At the next launch it is
/// drawn in the email's place until its web view has loaded the same email, at the same
/// width, zoom and look: the window opens with the email in it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Kept {
    key: String,
    width: f32,
    height: f32,
    zoom: f32,
    images: bool,
    dark: bool,
    darkened: bool,
    /// PNG at the screen's pixels, in base64.
    png: String,
}

/// A kept first look, read (`Kept::read`), waiting for its email's view to be made.
pub struct FirstLook {
    key: String,
    width: f32,
    height: f32,
    zoom: f32,
    look: Look,
    image: Arc<RenderImage>,
    /// How much of the email it shows, in points.
    shown: f32,
}

impl Kept {
    /// Its picture, read into what GPUI draws. Blocking: off the main thread.
    pub fn read(self) -> Option<FirstLook> {
        use base64::Engine as _;
        let png = base64::engine::general_purpose::STANDARD
            .decode(&self.png)
            .ok()?;
        let read = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?;
        let shown = self.width * read.height() as f32 / read.width().max(1) as f32;
        let mut pixels = read.into_rgba8();
        // GPUI draws BGRA.
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Some(FirstLook {
            key: self.key,
            width: self.width,
            height: self.height,
            zoom: self.zoom,
            look: Look {
                images: self.images,
                dark: self.dark,
                darkened: self.darkened,
                translate: 0,
            },
            image: Arc::new(RenderImage::new([image::Frame::new(pixels)])),
            shown,
        })
    }
}

/// One message's web view, as the column places it while it is drawn.
pub struct Slot {
    id: u64,
    pub view: Rc<HtmlView>,
    /// The email's height in points; 0 until it has been measured.
    height: Rc<Cell<f32>>,
    /// When it first got its height, and from what: it opens to it (`shown_height`).
    opening: Cell<Option<(std::time::Instant, f32)>>,
    width: Cell<f32>,
    /// Whether it has been placed in a column (`HtmlView::place`) at least once.
    placed: Cell<bool>,
    /// The latest message's: it does not open to its height, it is there.
    latest: Cell<bool>,
    /// When it was made, for how long it may keep the reader waiting (`waiting`).
    made: std::time::Instant,
    /// When its height was last asked for while it has none (`measure_waiting`).
    asked: Cell<Option<std::time::Instant>>,
    /// The zoom its height was measured at.
    zoom: Cell<f32>,
    /// Shown as its message is open (`Wanted::open`).
    open: Cell<bool>,
    /// Its page has loaded, images and all.
    loaded: Cell<bool>,
    /// When its height last changed: a picture is taken once it holds still.
    steady_since: Cell<std::time::Instant>,
    /// A picture of it is on its way.
    snapping: Cell<bool>,
    /// The picture the app draws in its place while things move (`take_snapshots`).
    snapshot: std::cell::RefCell<Option<Snapshot>>,
    /// Last time's picture of it, drawn in its place until it has loaded (`FirstLook`):
    /// the picture, the width it was taken at and how much of the email it shows.
    first_look: std::cell::RefCell<Option<(Arc<RenderImage>, f32, f32)>>,
    /// Once it has loaded, until when last time's picture stays under it: a web view
    /// shown is clear until its first paint, which comes a frame or two later.
    first_under: Cell<Option<std::time::Instant>>,
    /// Its view is clear, last time's picture showing in its place (`hold_view`).
    held: Cell<bool>,
    /// How many frames in a row its picture has been drawn in its place (`stand_in`).
    standing: Cell<u32>,
    /// When to ask for its height once more after its width changed (`measure_again`).
    again: Cell<Option<std::time::Instant>>,
    /// Pictures let go, shared by the window's views: GPUI keeps each one drawn until it
    /// is told to drop it (`MailViews::sync`).
    dropped: Rc<std::cell::RefCell<Vec<Arc<RenderImage>>>>,
    /// The column's width as last placed, shared by the window's views.
    column: Rc<Cell<f32>>,
    page: Cell<Option<Look>>,
    /// Its email has quoted history to leave out.
    has_history: Cell<bool>,
    /// Its page's process went too often (`RESTARTS`): it is not made again by itself.
    gave_up: Cell<bool>,
    /// Where the first word a search found is in it, in points (`Event::Found`).
    found: Cell<Option<f32>>,
    tell: UnboundedSender<Event>,
}

/// How long an email may take to get its height before the reader stops waiting for it
/// and offers to try again (`Slot::failed`).
const LONGEST: std::time::Duration = std::time::Duration::from_secs(10);

/// How many times in a row an email's view is made again by itself after its page's
/// process went, before it is left for the reader to try again: a mail that brings the
/// process down each time does not do so forever.
const RESTARTS: u32 = 2;

/// How long a view lives before its page's process going is no longer counted against
/// its mail (`RESTARTS`).
const STEADY_LIFE: std::time::Duration = std::time::Duration::from_secs(60);

/// How long an email takes to open to its height.
const OPENING: std::time::Duration = std::time::Duration::from_millis(200);

impl Slot {
    /// Tells it from the window's other views (for element ids).
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Its email has quoted history to leave out (`quoted.rs`).
    pub fn has_history(&self) -> bool {
        self.has_history.get()
    }

    /// The email's height in points; 0 until it has been measured.
    /// Where the first word a search found is in its email, in points.
    pub fn found(&self) -> Option<f32> {
        self.found.get()
    }

    pub fn height(&self) -> f32 {
        self.height.get()
    }

    /// Lets its picture go.
    fn drop_snapshot(&self) {
        if let Some(old) = self.snapshot.borrow_mut().take() {
            self.dropped.borrow_mut().push(old.image);
        }
    }

    /// Last time's picture of the email, while it stands in for it (`FirstLook`), and how
    /// much of the email it shows, in points.
    pub fn first_look(&self) -> Option<(Arc<RenderImage>, f32)> {
        if self.first_under.get().is_some() {
            return None;
        }
        let first = self.first_look.borrow();
        let (image, width, shown) = first.as_ref()?;
        let now = self.width.get();
        (now <= 0. || (now - width).abs() <= 0.5).then(|| (image.clone(), *shown))
    }

    /// Last time's picture, kept under the email just shown until it has painted, and
    /// how much of the email it shows. Let go once that is past.
    pub fn first_under(&self) -> Option<(Arc<RenderImage>, f32)> {
        const FIRST_PAINT: std::time::Duration = std::time::Duration::from_millis(1000);
        let since = self.first_under.get()?;
        if since.elapsed() >= FIRST_PAINT {
            self.first_under.set(None);
            self.drop_first_look();
            return None;
        }
        let first = self.first_look.borrow();
        first
            .as_ref()
            .map(|(image, _, shown)| (image.clone(), *shown))
    }

    /// Keeps the view clear while last time's picture stands in for it, and for a moment
    /// once it has loaded: it paints its page's background a frame before the page.
    /// Whether it is clear now.
    pub fn hold_view(&self) -> bool {
        const FIRST_PAINT: std::time::Duration = std::time::Duration::from_millis(150);
        let hold = self.first_look.borrow().is_some()
            && self
                .first_under
                .get()
                .is_none_or(|since| since.elapsed() < FIRST_PAINT);
        if self.held.replace(hold) != hold {
            self.view.set_opaque(!hold);
        }
        hold
    }

    /// Notes a frame drawn with (`drawing`) or without its picture in its place, and says
    /// whether its view is to step aside. Not in the first frames: the view leaves the
    /// screen at once, while the frame with the picture shows a frame or two later
    /// (`SHOWN_AFTER`), and between them the email was blank. Until then the view stays,
    /// where the picture will be.
    pub fn stand_in(&self, drawing: bool) -> bool {
        /// The frames the app's drawing takes to reach the screen, at most.
        const SHOWN_AFTER: u32 = 2;
        let frames = if drawing {
            self.standing.get().saturating_add(1)
        } else {
            0
        };
        self.standing.set(frames);
        frames > SHOWN_AFTER
    }

    /// Asks for its height once more a moment after its width changed (`place`), and says
    /// whether that is still to come, for the frame to be asked for. The view takes its new
    /// width a little after it is placed (on Linux, GTK lays it out later), so the height
    /// asked for at once can be the old width's: a window moved to a monitor with another
    /// scale, its width changing twice, cut the email's last line off.
    pub fn measure_again(&self) -> bool {
        match self.again.get() {
            Some(at) if std::time::Instant::now() >= at => {
                self.again.set(None);
                self.measure();
                false
            }
            Some(_) => true,
            None => false,
        }
    }

    /// Pictures are waiting to be let go, at the window's next frame (`MailViews::sync`).
    pub fn letting_go(&self) -> bool {
        !self.dropped.borrow().is_empty()
    }

    /// Lets last time's picture go: the email shows itself.
    fn drop_first_look(&self) {
        if let Some((image, _, _)) = self.first_look.borrow_mut().take() {
            self.dropped.borrow_mut().push(image);
        }
        if self.held.replace(false) {
            self.view.set_opaque(true);
        }
    }

    /// The picture of the email as it is drawn now (its size unchanged since), if any.
    pub fn snapshot(&self) -> Option<Arc<RenderImage>> {
        let snapshot = self.snapshot.borrow();
        let snapshot = snapshot.as_ref()?;
        ((snapshot.width - self.width.get()).abs() <= 0.5
            && (snapshot.height - self.height.get()).abs() <= 0.5)
            .then(|| snapshot.image.clone())
    }

    /// Its page is still loading or being measured, for a while at most: one that never
    /// answers does not keep the reader waiting.
    pub fn waiting(&self) -> bool {
        !self.gave_up.get() && self.height.get() <= 0. && self.made.elapsed() < LONGEST
    }

    /// Its email could not be shown: its page never answered in time, or its process
    /// kept going. The reader offers to try again (`retry`).
    pub fn failed(&self) -> bool {
        self.gave_up.get() || (self.height.get() <= 0. && self.made.elapsed() >= LONGEST)
    }

    /// Makes its view again, from nothing, at the owner's next frame.
    pub fn retry(&self) {
        let _ = self.tell.unbounded_send(Event::Retry(self.id));
    }

    /// How much of the email shows now, and whether that is still growing: a message opens
    /// to its email's height (ease-out), rather than the email appearing all at once and
    /// pushing what is under it down. Later changes of height (a wider window) are at once.
    pub fn shown_height(&self) -> (f32, bool) {
        let height = self.height.get();
        let Some((start, from)) = self.opening.get() else {
            return (height, false);
        };
        let t = start.elapsed().as_secs_f32() / OPENING.as_secs_f32();
        if t >= 1. {
            self.opening.set(None);
            return (height, false);
        }
        let eased = 1. - (1. - t).powi(3);
        (from + (height - from) * eased, true)
    }

    /// Puts the email at `full` (window points), shown inside `clip`. A new width asks for
    /// its height again.
    pub fn place(&self, full: (f32, f32, f32, f32), clip: (f32, f32, f32, f32)) {
        self.view.place(full, clip);
        self.placed.set(true);
        self.column.set(full.2);
        if (self.width.replace(full.2) - full.2).abs() > 0.5 {
            self.measure();
            self.again
                .set(Some(std::time::Instant::now() + MEASURE_AGAIN_AFTER));
        }
        // Laid out at another width than last time's picture of it.
        let other_width = self
            .first_look
            .borrow()
            .as_ref()
            .is_some_and(|(_, width, _)| (width - full.2).abs() > 0.5);
        if other_width {
            self.first_under.set(None);
            self.drop_first_look();
        }
    }

    /// Its height asked for early, before its page has finished loading (its images): the
    /// text is laid out long before, so it shows then, and grows when the images come.
    /// Too small an answer is the page not there yet, and is not taken.
    fn measure_early(&self) {
        const SOME_TEXT: f32 = 40.;
        let (id, tell) = (self.id, self.tell.clone());
        self.view.measure(move |height, found| {
            if height >= SOME_TEXT {
                let _ = tell.unbounded_send(Event::Height(id, height));
                if let Some(found) = found {
                    let _ = tell.unbounded_send(Event::Found(id, found));
                }
            }
        });
    }

    fn measure(&self) {
        let (id, tell) = (self.id, self.tell.clone());
        self.view.measure(move |height, found| {
            let _ = tell.unbounded_send(Event::Height(id, height));
            if let Some(found) = found {
                let _ = tell.unbounded_send(Event::Found(id, found));
            }
        });
    }
}

/// How long after an email's width changed its height is asked for once more
/// (`Slot::measure_again`).
const MEASURE_AGAIN_AFTER: std::time::Duration = std::time::Duration::from_millis(200);

/// How many emails no longer wanted stay loaded, hidden, so that going back to them is
/// instant. Each is a page of its own in the emails' web process (on a Mac, some 16 MB
/// for a newsletter), so only one: of the conversation left last, its open message (the
/// latest message when that was open), or its latest when none was.
const KEEP_LEFT: usize = 1;

/// The web views of the conversation a window shows.
pub struct MailViews {
    /// The words a search found, marked in the emails (`lit_html`).
    lit: Vec<String>,
    slots: HashMap<String, Rc<Slot>>,
    /// The slots not wanted now, kept for a return (`KEEP_LEFT`), most recently left first.
    left: std::collections::VecDeque<String>,
    next: u64,
    tell: UnboundedSender<Event>,
    zoom: f32,
    shown: bool,
    /// The column's width as last placed (`Slot::column`).
    column: Rc<Cell<f32>>,
    /// How many times in a row each email's view was made again after its page's
    /// process went (`RESTARTS`), by key.
    restarts: HashMap<String, u32>,
    /// Pictures let go (`Slot::dropped`).
    dropped: Rc<std::cell::RefCell<Vec<Arc<RenderImage>>>>,
    /// Last time's first look, until the open email's view is made (`FirstLook`).
    first_look: Option<FirstLook>,
    /// How many of the window's first frames were drawn with the first look alone, its
    /// view not made yet (`defer_first`).
    first_deferred: u8,
    /// What the first look kept now is of (`keep_first_look`): not taken again until the
    /// open email or how it shows changes.
    kept: Option<(String, f32, f32, f32, Look)>,
    /// Hidden emails not made yet, waiting for an open one to load (`sync`).
    deferred: bool,
    pub peek: Peek,
    /// Where the app's notices sit over the emails (design points), cut out of every open
    /// one (`set_notches`).
    notches: Vec<(f32, f32, f32, f32)>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.drop_snapshot();
        self.drop_first_look();
    }
}

/// A picture as the web view answers it, read into what GPUI draws, off the main thread.
/// Kept at one pixel per point of `width` (the email's), not the screen's two: it only
/// stands in while the conversation moves, and a picture the width of the pane at full
/// resolution takes tens of megabytes.
fn picture(bytes: &[u8], width: f32) -> Option<Arc<RenderImage>> {
    let read = image::load_from_memory_with_format(bytes, crate::webview::SNAPSHOT_FORMAT).ok()?;
    let wanted = width.round().max(1.) as u32;
    let read = if read.width() > wanted {
        let height = (read.height() as f32 * wanted as f32 / read.width() as f32)
            .round()
            .max(1.) as u32;
        // In whole pixels, with no buffer of floats the size of the picture beside it.
        read.thumbnail_exact(wanted, height)
    } else {
        read
    };
    let mut pixels = read.into_rgba8();
    // GPUI draws BGRA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new([image::Frame::new(pixels)])))
}

impl MailViews {
    /// The views, and where their events arrive (for the owner to `handle`).
    pub fn new() -> (Self, UnboundedReceiver<Event>) {
        let (tell, events) = unbounded();
        (
            MailViews {
                slots: HashMap::new(),
                left: std::collections::VecDeque::new(),
                next: 0,
                tell,
                zoom: 1.,
                shown: false,
                column: Rc::new(Cell::new(0.)),
                restarts: HashMap::new(),
                dropped: Rc::default(),
                first_look: None,
                first_deferred: 0,
                kept: None,
                deferred: false,
                lit: Vec::new(),
                peek: Peek::default(),
                notches: Vec::new(),
            },
            events,
        )
    }

    /// The app's notices drawn in the window over the emails, in design points, cut out of
    /// the open ones at the next `sync` (`menus::NOTICES_IN_WINDOW`).
    pub fn set_notches(&mut self, notches: Vec<(f32, f32, f32, f32)>) {
        self.notches = notches;
    }

    /// Marks `words` in the emails (a search's), loading those shown again when they change.
    pub fn set_lit(&mut self, words: &[String]) {
        if self.lit != words {
            self.lit = words.to_vec();
            for slot in self.slots.values() {
                slot.page.set(None);
            }
        }
    }

    /// Makes the views match `wanted`: new ones are made and loaded; the others are
    /// hidden, the last `KEEP_LEFT` of them kept loaded for a return. While `shown` is
    /// false they are all hidden but kept, so they need not load again. False when there
    /// is no web view on this system.
    #[allow(clippy::too_many_arguments)]
    pub fn sync(
        &mut self,
        wanted: Vec<Wanted<'_>>,
        look: Look,
        account: &str,
        zoom: f32,
        shown: bool,
        cover: Option<Cover>,
        window: &mut gpui::Window,
    ) -> bool {
        for image in self.dropped.borrow_mut().drain(..) {
            let _ = window.drop_image(image);
        }
        // Nothing else of the app's over the emails: a hole where the link shows.
        let cover = cover.or_else(|| self.peek_hole());
        // Left now: hidden, and kept if among the last `KEEP_LEFT` left; older ones go.
        // Of those left together, an open message goes in last (the latest message before
        // other open ones; the latest when none was open), so it is the one kept.
        let mut gone: Vec<String> = self
            .slots
            .keys()
            .filter(|key| !wanted.iter().any(|w| w.key == **key) && !self.left.contains(key))
            .cloned()
            .collect();
        gone.sort_by_cached_key(|key| {
            let slot = &self.slots[key];
            (slot.open.get(), slot.latest.get(), key.clone())
        });
        for key in gone {
            if let Some(slot) = self.slots.get(&key) {
                slot.view.set_visible(false);
                // Pictures are for the conversation on screen only (they are large).
                slot.drop_snapshot();
            }
            self.left.push_front(key);
        }
        self.left
            .retain(|key| !wanted.iter().any(|w| w.key == *key));
        while self.left.len() > KEEP_LEFT {
            if let Some(oldest) = self.left.pop_back() {
                self.slots.remove(&oldest);
                crate::memory::settle();
            }
        }
        self.zoom = zoom;
        self.shown = shown;
        // While an open email is still loading, the hidden ones (loaded ahead, for a fold
        // to open at once) wait: they share its web process and would hold it up.
        let open_loading = wanted
            .iter()
            .any(|w| w.open && !self.slots.get(&w.key).is_some_and(|slot| slot.loaded.get()))
            // Nor while last time's picture is still under the open one (its first paint).
            || self.slots.values().any(|slot| slot.first_look.borrow().is_some());
        for Wanted {
            key,
            html,
            open,
            latest,
            account: own,
            history,
            images,
            translate,
        } in wanted
        {
            // This message's own look: the thread's, with its images let in when its sender
            // is trusted, and its translation revision when translated.
            let look = Look {
                images: look.images || images,
                translate,
                ..look
            };
            let slot = match self.slots.get(&key) {
                Some(slot) => slot.clone(),
                None if !open && open_loading => {
                    self.deferred = true;
                    continue;
                }
                None => {
                    let id = self.next;
                    self.next += 1;
                    let tell = self.tell.clone();
                    let (loaded, ended, hovered) = (tell.clone(), tell.clone(), tell.clone());
                    let Some(view) = HtmlView::with_events(
                        window,
                        move || {
                            let _ = loaded.unbounded_send(Event::Loaded(id));
                        },
                        move || {
                            let _ = ended.unbounded_send(Event::Ended(id));
                        },
                        move |link| {
                            let _ = hovered.unbounded_send(Event::Link(id, link));
                        },
                    ) else {
                        return false;
                    };
                    let slot = Rc::new(Slot {
                        id,
                        view: Rc::new(view),
                        height: Rc::new(Cell::new(0.)),
                        opening: Cell::new(None),
                        width: Cell::new(0.),
                        placed: Cell::new(false),
                        latest: Cell::new(latest),
                        made: std::time::Instant::now(),
                        asked: Cell::new(None),
                        zoom: Cell::new(zoom),
                        open: Cell::new(open),
                        loaded: Cell::new(false),
                        steady_since: Cell::new(std::time::Instant::now()),
                        snapping: Cell::new(false),
                        snapshot: std::cell::RefCell::new(None),
                        first_look: std::cell::RefCell::new(None),
                        first_under: Cell::new(None),
                        held: Cell::new(false),
                        standing: Cell::new(0),
                        again: Cell::new(None),
                        dropped: self.dropped.clone(),
                        column: self.column.clone(),
                        page: Cell::new(None),
                        has_history: Cell::new(false),
                        gave_up: Cell::new(false),
                        found: Cell::new(None),
                        tell,
                    });
                    // The open email's view, made at launch: last time's picture of it, as
                    // tall as it was, until it has loaded (once: any other lets it go).
                    if open
                        && latest
                        && let Some(first) = self.first_look.take().filter(|first| {
                            first.key == key
                                && first.look == look
                                && (first.zoom - zoom).abs() <= f32::EPSILON
                        })
                    {
                        slot.height.set(first.height);
                        *slot.first_look.borrow_mut() =
                            Some((first.image, first.width, first.shown));
                    }
                    self.slots.insert(key, slot.clone());
                    slot
                }
            };
            slot.open.set(open);
            // Left blank (`RESTARTS`): nothing is loaded or shown until it is tried again.
            if slot.gave_up.get() {
                slot.view.set_visible(false);
                continue;
            }
            if slot.page.get() != Some(look) {
                // Another page: its picture is of the old one.
                slot.loaded.set(false);
                slot.drop_snapshot();
                slot.view.set_dark(look.dark, look.darkened);
                let html = html.as_ref();
                let parts = crate::quoted::split(html);
                slot.has_history.set(!history && parts.is_some());
                let page = parts.map(|(own, old)| if history { old } else { own });
                slot.view.show(
                    &lit_html(page.as_deref().unwrap_or(html), &self.lit),
                    look.images,
                    Some(own.unwrap_or(account)),
                );
                slot.page.set(Some(look));
            }
            slot.view.set_zoom(zoom);
            // Measured at another zoom (or kept while the zoom changed): measured again.
            if (slot.zoom.replace(zoom) - zoom).abs() > f32::EPSILON {
                slot.measure();
            }
            if open {
                let (hole, left) = Cover::in_window(cover, crate::ui::zoom());
                slot.view.set_hole(hole);
                slot.view.set_left(left);
                let zoom = crate::ui::zoom();
                let notches: Vec<_> = self
                    .notches
                    .iter()
                    .map(|&(x, y, w, h)| (x * zoom, y * zoom, w * zoom, h * zoom))
                    .collect();
                slot.view.set_notches(&notches);
                // One that never answered stays out of the way of the reader's offer to try
                // again; a late answer still gives it its height, and it shows then.
                slot.view.set_visible(shown && !slot.failed());
                continue;
            }
            slot.view.set_visible(false);
            // Laid out where it will show, so its height is known before it opens. (Once
            // placed, it keeps the frame its column gave it.)
            let column = self.column.get();
            if !slot.placed.get() && column > 0. && (slot.width.get() - column).abs() > 0.5 {
                slot.view.set_bounds(0., 0., column, 1.);
                slot.width.set(column);
                slot.measure();
            }
        }
        true
    }

    /// The key of the view `id`, while there is one.
    fn key_of(&self, id: u64) -> Option<String> {
        self.slots
            .iter()
            .find(|(_, slot)| slot.id == id)
            .map(|(key, _)| key.clone())
    }

    /// Drops a view, so the next `sync` that wants it makes a new one.
    fn forget(&mut self, key: &str) {
        if let Some(slot) = self.slots.remove(key) {
            slot.view.set_visible(false);
            crate::memory::settle();
        }
        self.left.retain(|left| left != key);
    }

    /// The view of a message, while it is wanted.
    pub fn slot(&self, key: &str) -> Option<Rc<Slot>> {
        self.slots.get(key).cloned()
    }

    /// The link under the pointer in an email on screen.
    pub fn link(&self) -> Option<&str> {
        let (id, link) = self.peek.link.as_ref()?;
        let open = self
            .slots
            .values()
            .any(|slot| slot.id == *id && slot.open.get());
        (self.shown && open).then_some(link.as_str())
    }

    /// Where the link shows, as a hole in the emails (design points).
    fn peek_hole(&self) -> Option<Cover> {
        let bounds = self.peek.drawn.get().filter(|_| self.link().is_some())?;
        // A little wider than the pill all round: the hole's soft edge would otherwise
        // fall on the pill's border and hide it.
        const MARGIN: f32 = 2.;
        let (x, y) = (bounds.origin.x, bounds.origin.y);
        let (w, h) = (bounds.size.width, bounds.size.height);
        Some(Cover::Hole((
            crate::ui::from_screen(x) - MARGIN,
            crate::ui::from_screen(y) - MARGIN,
            crate::ui::from_screen(w) + 2. * MARGIN,
            crate::ui::from_screen(h) + 2. * MARGIN,
        )))
    }

    /// The app's place for an email (`frame`), told when the pointer moves over it, and
    /// with the hand over a link in it, which the app's cursor would otherwise replace.
    pub fn under_emails(&self, frame: gpui::Div) -> gpui::Div {
        use gpui::prelude::*;
        let over = self.peek.over_email.clone();
        frame
            .on_mouse_move(move |_, _, _| over.set(true))
            .when(self.link().is_some(), |d| d.cursor_pointer())
    }

    /// The pointer moved over the app's window, after the emails' places heard it: off
    /// every email (not every view says when it leaves), the link goes, unless the
    /// pointer is on it. True when it went.
    pub fn pointer_moved(&mut self, at: gpui::Point<gpui::Pixels>) -> bool {
        let on_it = self
            .peek
            .drawn
            .get()
            .is_some_and(|drawn| drawn.contains(&at));
        let over_email = self.peek.over_email.replace(false);
        !on_it && !over_email && self.peek.link.take().is_some()
    }

    /// Takes an event in; true when a height changed, so the column is laid out again.
    pub fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Loaded(id) => {
                if let Some(slot) = self.slots.values().find(|s| s.id == id) {
                    slot.loaded.set(true);
                    slot.measure();
                }
                // The hidden ones that waited for it are made at the next frame (`sync`).
                std::mem::take(&mut self.deferred)
            }
            Event::Ended(id) => {
                let Some(key) = self.key_of(id) else {
                    return false;
                };
                // One that lived a while went with the others (sleep, memory pressure),
                // not because of its mail: the count starts again.
                if self
                    .slots
                    .get(&key)
                    .is_some_and(|s| s.made.elapsed() >= STEADY_LIFE)
                {
                    self.restarts.remove(&key);
                }
                let restarts = self.restarts.entry(key.clone()).or_default();
                *restarts += 1;
                if *restarts > RESTARTS {
                    if let Some(slot) = self.slots.get(&key) {
                        slot.gave_up.set(true);
                        slot.view.set_visible(false);
                    }
                } else {
                    // Made again, from nothing, at the next frame (`sync`).
                    self.forget(&key);
                }
                true
            }
            Event::Retry(id) => {
                let Some(key) = self.key_of(id) else {
                    return false;
                };
                self.restarts.remove(&key);
                self.forget(&key);
                true
            }
            Event::Snapshot(id, picture, width, height) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                slot.snapping.set(false);
                let Some(picture) = picture else {
                    return false;
                };
                slot.drop_snapshot();
                *slot.snapshot.borrow_mut() = Some(Snapshot {
                    image: picture,
                    width,
                    height,
                });
                true
            }
            Event::Link(id, link) => {
                // Only its own view takes it away: the next one may have said first.
                let ours = self.peek.link.as_ref().is_none_or(|(at, _)| *at == id);
                let next = link.map(|link| (id, link));
                let changed = (next.is_some() || ours) && self.peek.link != next;
                if changed {
                    self.peek.link = next;
                }
                changed
            }
            Event::Found(id, found) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                slot.found.replace(Some(found)) != Some(found)
            }
            Event::Height(id, height) => {
                let Some(slot) = self.slots.values().find(|s| s.id == id) else {
                    return false;
                };
                // Until it has loaded, its page is not all there: last time's picture of it
                // stays, at last time's height.
                if slot.first_look.borrow().is_some() && slot.first_under.get().is_none() {
                    if !slot.loaded.get() {
                        return false;
                    }
                    slot.first_under.set(Some(std::time::Instant::now()));
                    slot.height.set(height);
                    slot.steady_since.set(std::time::Instant::now());
                    return true;
                }
                let old = slot.height.replace(height);
                if (old - height).abs() > 0.5 {
                    slot.steady_since.set(std::time::Instant::now());
                }
                // Its first height: a message opened opens to it (unless motion is reduced);
                // the latest, which the conversation opens on, is there at once.
                if old <= 0.
                    && !slot.latest.get()
                    && !crate::integration::display_options().reduce_motion
                {
                    slot.opening.set(Some((std::time::Instant::now(), 0.)));
                }
                (old - height).abs() > 0.5
            }
        }
    }

    /// Asks the shown emails that have no height yet for one, every so often (each frame
    /// asks; this keeps it to `EVERY`), so they show as soon as their text is laid out.
    pub fn measure_waiting(&self) {
        const EVERY: std::time::Duration = std::time::Duration::from_millis(50);
        if !self.shown {
            return;
        }
        for slot in self.slots.values() {
            if slot.height.get() > 0.
                || !slot.placed.get()
                || slot.asked.get().is_some_and(|at| at.elapsed() < EVERY)
            {
                continue;
            }
            slot.asked.set(Some(std::time::Instant::now()));
            slot.measure_early();
        }
    }

    /// Takes a picture of each open email that has loaded and holds still, unless it has
    /// one of it as it is: the app draws it in the email's place while things move
    /// (`reading::email_frame`). Not while they move, nor of very tall emails (memory);
    /// at one pixel per point (`picture`).
    pub fn take_snapshots(&self, moving: bool) {
        const STEADY: std::time::Duration = std::time::Duration::from_millis(250);
        const TALLEST: f32 = 1500.;
        if moving || !self.shown {
            return;
        }
        for slot in self.slots.values() {
            let height = slot.height.get();
            if !slot.open.get()
                || !slot.placed.get()
                || !slot.loaded.get()
                || slot.snapping.get()
                || height <= 0.
                || height > TALLEST
                || slot.steady_since.get().elapsed() < STEADY
                || slot.snapshot().is_some()
            {
                continue;
            }
            slot.snapping.set(true);
            let (id, tell, width) = (slot.id, slot.tell.clone(), slot.width.get());
            slot.view.snapshot(move |bytes| {
                let tell = tell.clone();
                std::thread::spawn(move || {
                    let image = bytes.as_deref().and_then(|bytes| picture(bytes, width));
                    // The full-size picture it was read from is let go: tens of megabytes.
                    drop(bytes);
                    crate::memory::settle();
                    let _ = tell.unbounded_send(Event::Snapshot(id, image, width, height));
                });
            });
        }
    }

    /// Last time's first look, for the open email's view when it is made (`FirstLook`).
    pub fn set_first_look(&mut self, first: FirstLook) {
        self.kept = Some((
            first.key.clone(),
            first.width,
            first.height,
            first.zoom,
            first.look,
        ));
        self.first_look = Some(first);
    }

    /// Whether to leave the views unmade for this frame: one of the window's first two
    /// (the one drawn as it opens and the first shown), with last time's picture of the
    /// open email to draw (`first_look_for`), so the window shows without waiting for a
    /// web view to be made. A picture of another look or zoom is let go.
    pub fn defer_first(&mut self, look: Look, zoom: f32) -> bool {
        if self
            .first_look
            .as_ref()
            .is_some_and(|first| first.look != look || (first.zoom - zoom).abs() > f32::EPSILON)
        {
            self.first_look = None;
        }
        const FIRST_FRAMES: u8 = 2;
        if self.first_look.is_none() || self.first_deferred >= FIRST_FRAMES {
            return false;
        }
        self.first_deferred += 1;
        true
    }

    /// Last time's picture of the email `key`, before its view is made: the picture, how
    /// much of the email it shows and the email's height, in points.
    pub fn first_look_for(&self, key: &str) -> Option<(Arc<RenderImage>, f32, f32)> {
        self.first_look
            .as_ref()
            .filter(|first| first.key == key)
            .map(|first| (first.image.clone(), first.shown, first.height))
    }

    /// Takes a picture of the open email's first screen, for the next launch (`Kept`),
    /// and hands it to `keep` off the main thread. Only when it is loaded and shown, and
    /// is not what was kept last.
    pub fn keep_first_look(&mut self, keep: impl FnOnce(Kept) + Send + 'static) {
        if !self.shown {
            return;
        }
        let Some((key, slot)) = self.slots.iter().find(|(_, slot)| {
            slot.open.get()
                && slot.latest.get()
                && slot.loaded.get()
                && slot.placed.get()
                && slot.height.get() > 0.
                && slot.first_look.borrow().is_none()
        }) else {
            return;
        };
        let Some(look) = slot.page.get() else {
            return;
        };
        let (width, height, zoom) = (slot.width.get(), slot.height.get(), slot.zoom.get());
        let now = (key.clone(), width, height, zoom, look);
        if self.kept.as_ref() == Some(&now) {
            return;
        }
        self.kept = Some(now);
        let key = key.clone();
        let keep = std::sync::Mutex::new(Some(keep));
        slot.view
            .snapshot_top(height.min(FIRST_SCREEN), move |bytes| {
                let Some(keep) = keep.lock().ok().and_then(|mut keep| keep.take()) else {
                    return;
                };
                let key = key.clone();
                std::thread::spawn(move || {
                    use base64::Engine as _;
                    let Some(read) = bytes.and_then(|bytes| {
                        image::load_from_memory_with_format(&bytes, crate::webview::SNAPSHOT_FORMAT)
                            .ok()
                    }) else {
                        return;
                    };
                    // Quick to make (it is read once, at the next launch) over small.
                    let mut png = Vec::new();
                    let encoder = image::codecs::png::PngEncoder::new_with_quality(
                        &mut png,
                        image::codecs::png::CompressionType::Fast,
                        image::codecs::png::FilterType::Adaptive,
                    );
                    if read.write_with_encoder(encoder).is_err() {
                        return;
                    }
                    drop(read);
                    keep(Kept {
                        key,
                        width,
                        height,
                        zoom,
                        images: look.images,
                        dark: look.dark,
                        darkened: look.darkened,
                        png: base64::engine::general_purpose::STANDARD.encode(&png),
                    });
                    crate::memory::settle();
                });
            });
    }

    pub fn hide(&mut self) {
        self.shown = false;
        for slot in self.slots.values() {
            slot.view.set_visible(false);
        }
    }

    pub fn clear(&mut self) {
        if !self.slots.is_empty() {
            crate::memory::settle();
        }
        self.slots.clear();
        self.left.clear();
        self.restarts.clear();
    }

    /// Takes the keyboard from the email that has it, for the app's own view.
    pub fn release_keyboard(&self) {
        for slot in self.slots.values().filter(|slot| slot.view.focused()) {
            slot.view.blur();
        }
    }

    /// ⌘C in the email the keyboard is in. False when it is in none.
    pub fn copy(&self) -> bool {
        self.slots
            .values()
            .find(|slot| slot.view.focused())
            .is_some_and(|slot| slot.view.copy())
    }
}

/// How many of a thread's folded messages (the latest of them) have their emails loaded
/// ahead, hidden, so they open at once to their height.
const AHEAD: usize = 4;

/// The messages of `mail` with HTML to have as emails: the open ones, shown, and the
/// latest folded ones, hidden (`all`: every message open, as a message window shows them;
/// `history`: the keys of the messages
/// whose quoted history is shown, which have a view for it too, `history_key`). `trusted`
/// says by a message's header whether its remote images load whatever the look says
/// (`reading::sender_trusted`).
pub fn wanted<'a>(
    mail: &'a crate::data::Mail,
    thread: &str,
    all: bool,
    history: &std::collections::HashSet<String>,
    trusted: impl Fn(&crate::data::Header) -> bool,
) -> Vec<Wanted<'a>> {
    let latest = mail
        .html
        .as_deref()
        .map(|html| (0, &mail.header, html, true));
    // Newest first, so the ones loaded ahead are the latest.
    let earlier = mail.earlier.iter().enumerate().filter_map(|(k, e)| {
        let open = all || e.expanded;
        let html = e.html.as_deref().filter(|_| open || k < AHEAD)?;
        Some((k + 1, &e.header, html, open))
    });
    latest
        .into_iter()
        .chain(earlier)
        .flat_map(|(index, header, html, open)| {
            let key = message_key(thread, &header.message_id, index);
            let images = trusted(header);
            let old = history.contains(&key).then(|| (history_key(&key), true));
            std::iter::once((key, false))
                .chain(old)
                .map(move |(key, history)| Wanted {
                    history,
                    key,
                    html: std::borrow::Cow::Borrowed(html),
                    open,
                    // In a window of its own every message is open at once: none grows into place.
                    latest: index == 0 || all,
                    account: None,
                    images,
                    translate: 0,
                })
        })
        .collect()
}

/// `html` with `words` (lower case) marked where they start a word, as the reader lights
/// them: in its text only, never in a tag or a script, style or title.
pub fn lit_html<'a>(html: &'a str, words: &[String]) -> std::borrow::Cow<'a, str> {
    if words.is_empty() {
        return html.into();
    }
    // The same bytes, so its positions are the html's.
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() + 256);
    let mut marked = false;
    let mut at = 0;
    while let Some(lt) = html[at..]
        .find('<')
        .map(|i| at + i)
        .or((at < html.len()).then_some(html.len()))
    {
        let text = &html[at..lt];
        let mut done = 0;
        for range in crate::app::finder_ranges(text, words) {
            out.push_str(&text[done..range.start]);
            let first = if marked { "" } else { " id=\"nimbra-found\"" };
            marked = true;
            out.push_str(&format!(
                "<mark{first} style=\"background:#f5b84a80;color:inherit\">"
            ));
            out.push_str(&text[range.clone()]);
            out.push_str("</mark>");
            done = range.end;
        }
        out.push_str(&text[done..]);
        if lt >= html.len() {
            break;
        }
        let mut end = html[lt..].find('>').map_or(html.len(), |i| lt + i + 1);
        // What is never text: up to its own end tag.
        for name in ["script", "style", "title", "textarea"] {
            let open = &lower[lt + 1..];
            if open.starts_with(name)
                && !open[name.len()..].starts_with(|c: char| c.is_alphanumeric())
            {
                end = lower[end..]
                    .find(&format!("</{name}"))
                    .map_or(html.len(), |i| end + i);
            }
        }
        out.push_str(&html[lt..end]);
        at = end;
    }
    out.into()
}

/// The key of the view of a message's quoted history, by the message's own key.
pub fn history_key(key: &str) -> String {
    format!("{key} history")
}

/// A message's key among the views: its thread's, and its own Message-ID, or else its
/// place in the thread (sample mail has no ids).
pub fn message_key(thread: &str, message_id: &str, index: usize) -> String {
    if message_id.is_empty() {
        format!("{thread}#{index}")
    } else {
        format!("{thread}<{message_id}>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found_words_are_marked_in_an_emails_text_only() {
        let words = vec!["wed".to_string()];
        let html = "<title>Wed</title><style>.wed{}</style><p class=wed>Our <b>Wedding</b>, a bywedding</p>";
        assert_eq!(
            lit_html(html, &words),
            "<title>Wed</title><style>.wed{}</style><p class=wed>Our <b><mark id=\"nimbra-found\" style=\"background:#f5b84a80;color:inherit\">Wed</mark>ding</b>, a bywedding</p>"
        );
        assert_eq!(lit_html(html, &[]), html);
    }

    #[test]
    fn covers_reach_the_views_in_window_points_at_any_interface_size() {
        let hole = Some(Cover::Hole((100., 200., 300., 40.)));
        assert_eq!(
            Cover::in_window(hole, 1.),
            (Some((100., 200., 300., 40.)), 0.)
        );
        // At 125% the pill or reply is drawn 1.25 times as far and as large.
        assert_eq!(
            Cover::in_window(hole, 1.25),
            (Some((125., 250., 375., 50.)), 0.)
        );
        assert_eq!(Cover::in_window(Some(Cover::Left(240.)), 0.9), (None, 216.));
        assert_eq!(Cover::in_window(None, 1.25), (None, 0.));
    }

    #[test]
    fn a_kept_first_look_reads_back_at_its_size() {
        use base64::Engine as _;
        // A picture 4 by 2 pixels of an email 2 points wide: 1 point of it shown.
        let picture = image::RgbaImage::from_pixel(4, 2, image::Rgba([10, 20, 30, 255]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(picture)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let kept = Kept {
            key: "a:t1<<m@x>>".into(),
            width: 2.,
            height: 40.,
            zoom: 1.,
            images: true,
            dark: false,
            darkened: false,
            png: base64::engine::general_purpose::STANDARD.encode(&png),
        };
        let kept: Kept = serde_json::from_slice(&serde_json::to_vec(&kept).unwrap()).unwrap();
        let first = kept.read().unwrap();
        assert_eq!(first.key, "a:t1<<m@x>>");
        assert_eq!(first.height, 40.);
        assert_eq!(first.shown, 1.);
        assert!(first.look.images && !first.look.dark);
        // Drawn as GPUI draws, blue first.
        assert_eq!(&first.image.as_bytes(0).unwrap()[..4], &[30, 20, 10, 255]);
    }

    #[test]
    fn a_first_look_that_is_not_a_png_is_not_shown() {
        let kept = Kept {
            key: "k".into(),
            width: 2.,
            height: 4.,
            zoom: 1.,
            images: false,
            dark: false,
            darkened: false,
            png: "bm90IGEgcGljdHVyZQ==".into(),
        };
        assert!(kept.read().is_none());
    }

    #[test]
    fn a_message_is_known_by_its_id_else_its_place() {
        assert_eq!(message_key("a:t1", "<m@x>", 2), "a:t1<<m@x>>");
        assert_eq!(message_key("a:t1", "", 2), "a:t1#2");
        assert_ne!(message_key("a:t1", "", 1), message_key("a:t2", "", 1));
    }

    #[test]
    fn the_open_messages_with_html_are_shown_as_emails() {
        let mut m = crate::data::inbox().remove(0);
        let keys = |m: &crate::data::Mail, all: bool| -> Vec<String> {
            wanted(m, "t", all, &Default::default(), |_| false)
                .into_iter()
                .map(|w| w.key)
                .collect()
        };
        let open = |m: &crate::data::Mail, all: bool| -> Vec<String> {
            wanted(m, "t", all, &Default::default(), |_| false)
                .into_iter()
                .filter(|w| w.open)
                .map(|w| w.key)
                .collect()
        };
        // The latest is always open; the earlier ones once opened, and loaded ahead till then.
        assert_eq!(keys(&m, false), ["t#0", "t#1", "t#2"]);
        assert_eq!(open(&m, false), ["t#0"]);
        m.earlier[1].expanded = true;
        assert_eq!(open(&m, false), ["t#0", "t#2"]);
        // A message window shows every message.
        assert_eq!(keys(&m, true), ["t#0", "t#1", "t#2"]);
        // One without HTML is drawn by the reader instead.
        m.earlier[0].html = None;
        assert_eq!(keys(&m, true), ["t#0", "t#2"]);
        assert!(
            wanted(&m, "t", false, &Default::default(), |_| false)[1]
                .html
                .contains("first pass")
        );
    }

    #[test]
    fn each_message_says_whether_its_own_images_load() {
        let mut m = crate::data::inbox().remove(0);
        m.earlier[0].header.from.address = "news@shop.com".into();
        let images: Vec<bool> = wanted(&m, "t", true, &Default::default(), |h| {
            h.from.address == "news@shop.com"
        })
        .into_iter()
        .map(|w| w.images)
        .collect();
        assert_eq!(images, [false, true, false]);
    }
}
