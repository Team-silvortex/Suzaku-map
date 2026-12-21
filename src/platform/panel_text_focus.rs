//! Window ordering and explicit text focus for the non-activating companion.
//! Showing native candidates never acquires or restores keyboard focus.
use winit::window::Window;

/// Keep the popup just above the focused application's frame. The WM does
/// not maintain stacking for an override-redirect window. Placement is best
/// effort: an application that went away must not interrupt input.
pub fn place_candidates(window: &Window) {
    #[cfg(target_os = "linux")]
    let _ = x11::place_companion(window, None);
    #[cfg(not(target_os = "linux"))]
    let _ = window;
}

#[derive(Default)]
pub struct PanelTextFocus {
    #[cfg(target_os = "linux")]
    lease: Option<x11::FocusLease>,
    #[cfg(target_os = "linux")]
    auxiliary: Option<winit::window::WindowId>,
    #[cfg(target_os = "linux")]
    overlap: Option<Box<x11::Overlap>>,
}

impl PanelTextFocus {
    /// Move only our own companion. A focused assistant, settings window or
    /// report must remain clickable, including when a WM enforces its own stack.
    pub fn sync_auxiliary(&mut self, panel: &Window, peer: Option<&Window>, moved: bool) {
        #[cfg(target_os = "linux")]
        {
            let id = peer.map(Window::id);
            let changed = self.auxiliary != id;
            if changed {
                // Drop the previous mask before inspecting another window.
                self.overlap = None;
                self.auxiliary = id;
                if let Some(peer) = peer {
                    self.overlap = x11::place_companion(panel, Some(peer)).ok().flatten();
                }
            }
            if (changed || moved)
                && let (Some(clip), Some(peer)) = (&mut self.overlap, peer)
                && clip.update(panel, peer).is_err()
            {
                self.overlap = None;
            }
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (panel, peer, moved);
    }

    pub fn request(&mut self, window: &Window, non_focusing: bool) -> Result<(), String> {
        self.request_focus(window, non_focusing, None)
    }

    /// F6 must still originate from this exact auxiliary window.
    pub fn request_from_auxiliary(
        &mut self,
        panel: &Window,
        source: &Window,
        non_focusing: bool,
    ) -> Result<(), String> {
        self.request_focus(panel, non_focusing, Some(source))
    }

    fn request_focus(
        &mut self,
        panel: &Window,
        non_focusing: bool,
        source: Option<&Window>,
    ) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        if non_focusing {
            // WMs ignore _NET_ACTIVE_WINDOW for override-redirect companions.
            // Repeated clicks inside the editor must keep the original owner.
            if source.is_some() || self.lease.is_none() {
                self.lease =
                    Some(x11::FocusLease::acquire(panel, source).map_err(|e| e.to_string())?);
            }
            return Ok(());
        }
        let _ = (source, non_focusing);
        panel.focus_window();
        Ok(())
    }

    /// A WM may consider the assistant active throughout the handoff to
    /// an override-redirect panel and ignore another _NET_ACTIVE_WINDOW.
    pub fn focus_auxiliary(&mut self, target: &Window) {
        #[cfg(target_os = "linux")]
        if let Some(lease) = &self.lease
            && lease.returns_to(target)
        {
            if lease.restore(false).is_ok() {
                self.lease = None;
            }
            return;
        }
        target.focus_window();
    }

    /// Restore only while we still own focus. A user's later app switch wins.
    pub fn release(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(lease) = self.lease.take() {
            let _ = lease.restore(true);
        }
    }

    pub fn forget(&mut self) {
        #[cfg(target_os = "linux")]
        {
            self.lease = None;
        }
    }
}

#[cfg(target_os = "linux")]
mod x11 {
    use super::*;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::{
        protocol::{
            shape::{ConnectionExt as _, SK, SO},
            xproto::{
                ClipOrdering, ConfigureWindowAux, ConnectionExt, InputFocus, MapState, Rectangle,
                StackMode,
            },
        },
        rust_connection::RustConnection,
    };

    type XResult<T> = Result<T, Box<dyn std::error::Error>>;

    pub(super) struct FocusLease {
        connection: RustConnection,
        panel: u32,
        previous: u32,
    }

    fn xid(window: &Window) -> Result<u32, String> {
        match window.window_handle().map_err(|e| e.to_string())?.as_raw() {
            RawWindowHandle::Xlib(handle) => Ok(handle.window as u32),
            RawWindowHandle::Xcb(handle) => Ok(handle.window.get()),
            _ => Err("This companion does not have an X11 window".into()),
        }
    }

    pub(super) fn place_companion(
        window: &Window,
        auxiliary: Option<&Window>,
    ) -> XResult<Option<Box<Overlap>>> {
        let panel = xid(window)?;
        let (connection, _) = x11rb::connect(None)?;
        let (peer, mode) = match auxiliary {
            Some(aux) => (xid(aux)?, StackMode::BELOW),
            None => (
                connection.get_input_focus()?.reply()?.focus,
                StackMode::ABOVE,
            ),
        };
        if peer > 1
            && peer != panel
            && connection
                .get_window_attributes(panel)?
                .reply()?
                .override_redirect
        {
            stack_with_peer(&connection, panel, peer, mode)?;
            if auxiliary.is_some()
                && connection.query_extension(b"XWAYLAND")?.reply()?.present
                && !connection
                    .shape_query_extents(panel)?
                    .reply()?
                    .bounding_shaped
            {
                return Ok(Some(Box::new(Overlap {
                    connection,
                    panel,
                    peer,
                    clipped: false,
                })));
            }
        }
        Ok(None)
    }

    // Mutter can put override-redirect surfaces back above every managed
    // window after a successful ConfigureWindow. Limit our own bounding shape
    // to the exposed part. This leaves drawing and pointer routing in sync.
    pub(super) struct Overlap {
        connection: RustConnection,
        panel: u32,
        peer: u32,
        clipped: bool,
    }

    impl Overlap {
        pub(super) fn update(&mut self, panel: &Window, peer: &Window) -> XResult<()> {
            let p = panel.inner_position()?;
            let a = peer.outer_position()?;
            let size = panel.inner_size();
            let aux = peer.outer_size();
            let regions = visible_strips(
                [size.width.try_into()?, size.height.try_into()?],
                [a.x.saturating_sub(p.x), a.y.saturating_sub(p.y)],
                [aux.width.try_into()?, aux.height.try_into()?],
            );
            if self.connection.get_input_focus()?.reply()?.focus != self.peer {
                return Err("The auxiliary window lost focus".into());
            }
            let Some(regions) = regions else {
                return self.restore();
            };
            self.connection
                .shape_rectangles(
                    SO::SET,
                    SK::BOUNDING,
                    ClipOrdering::UNSORTED,
                    self.panel,
                    0,
                    0,
                    &regions,
                )?
                .check()?;
            self.clipped = true;
            Ok(())
        }

        fn restore(&mut self) -> XResult<()> {
            if self.clipped {
                // Use the default shape so future resizes remain unrestricted.
                self.connection
                    .shape_mask(SO::SET, SK::BOUNDING, self.panel, 0, 0, x11rb::NONE)?
                    .check()?;
                self.clipped = false;
            }
            Ok(())
        }
    }

    impl Drop for Overlap {
        fn drop(&mut self) {
            let _ = self.restore();
        }
    }

    // None means no overlap. An empty region means the entire panel is behind
    // the auxiliary. One SET replaces the previous cutout without flashing it.
    fn visible_strips(
        [w, h]: [i16; 2],
        [x, y]: [i32; 2],
        [aw, ah]: [i32; 2],
    ) -> Option<Vec<Rectangle>> {
        let cut = |start: i32, length: i32, limit: i16| {
            let edge = |v: i32| v.clamp(0, i32::from(limit)) as i16;
            (edge(start), edge(start.saturating_add(length)))
        };
        let (l, r) = cut(x, aw, w);
        let (t, b) = cut(y, ah, h);
        if l >= r || t >= b {
            return None;
        }
        let mut strips = Vec::with_capacity(4);
        for (x, y, width, height) in [
            (0, 0, w, t),
            (0, t, l, b - t),
            (r, t, w - r, b - t),
            (0, b, w, h - b),
        ] {
            if width > 0 && height > 0 {
                strips.push(Rectangle {
                    x,
                    y,
                    width: width as u16,
                    height: height as u16,
                });
            }
        }
        Some(strips)
    }

    #[test]
    fn only_the_part_behind_the_auxiliary_is_removed() {
        let size = [8, 6];
        assert!(visible_strips(size, [8, 0], [30, 20]).is_none());
        assert!(visible_strips(size, [-9, -9], [8, 8]).is_none());
        assert!(visible_strips(size, [-2, -1], [10, 7]).unwrap().is_empty());
        for left in -3..=9 {
            for top in -2..=7 {
                let strips = visible_strips(size, [left, top], [3, 2]);
                for y in 0..6 {
                    for x in 0..8 {
                        let visible = strips.as_ref().map_or(1, |rects| {
                            rects
                                .iter()
                                .filter(|r| {
                                    (0..i32::from(r.width)).contains(&(x - i32::from(r.x)))
                                        && (0..i32::from(r.height)).contains(&(y - i32::from(r.y)))
                                })
                                .count()
                        });
                        let covered = (left..left + 3).contains(&x) && (top..top + 2).contains(&y);
                        assert_eq!(visible, usize::from(!covered), "{x},{y} at {left},{top}");
                    }
                }
            }
        }
    }

    // X11 stacking requires siblings. Walk through any WM decorations to the
    // peer's root child. Configure only our own companion, never a peer.
    fn stack_with_peer(
        connection: &RustConnection,
        panel: u32,
        peer: u32,
        mode: StackMode,
    ) -> XResult<()> {
        let mut sibling = peer;
        for _ in 0..8 {
            let tree = connection.query_tree(sibling)?.reply()?;
            if tree.parent == tree.root {
                if connection.get_input_focus()?.reply()?.focus != peer {
                    return Err("The source window no longer owns focus".into());
                }
                let request = ConfigureWindowAux::new().sibling(sibling).stack_mode(mode);
                connection.configure_window(panel, &request)?.check()?;
                return Ok(());
            }
            sibling = tree.parent;
        }
        Err("Could not locate the window frame".into())
    }

    impl FocusLease {
        pub(super) fn acquire(window: &Window, source: Option<&Window>) -> XResult<Self> {
            let panel = xid(window)?;
            let (connection, _) = x11rb::connect(None)?;
            let previous = connection.get_input_focus()?.reply()?.focus;
            if let Some(source) = source
                && xid(source)? != previous
            {
                return Err("The source window no longer owns focus".into());
            }
            if previous > 1 && previous != panel {
                // A click on the exposed edge of the field and F6 can both
                // come from the same assistant. Keep the field visible in both.
                let placement = stack_with_peer(&connection, panel, previous, StackMode::ABOVE);
                if source.is_some() {
                    placement?;
                }
                if connection.get_input_focus()?.reply()?.focus != previous {
                    return Err("The source window no longer owns focus".into());
                }
            }
            connection
                .set_input_focus(InputFocus::PARENT, panel, x11rb::CURRENT_TIME)?
                .check()?;
            Ok(Self {
                connection,
                panel,
                previous,
            })
        }

        pub(super) fn returns_to(&self, target: &Window) -> bool {
            xid(target).ok() == Some(self.previous)
        }

        pub(super) fn restore(&self, allow_pointer_root: bool) -> XResult<()> {
            if self.previous == self.panel {
                return Ok(());
            }
            // A destroyed/hidden target must never leave the user with no
            // keyboard focus. Let the server revert to its pointer root instead.
            let previous = if self.previous > 1
                && self
                    .connection
                    .get_window_attributes(self.previous)?
                    .reply()
                    .is_ok_and(|attributes| attributes.map_state == MapState::VIEWABLE)
            {
                self.previous
            } else if allow_pointer_root {
                u32::from(InputFocus::POINTER_ROOT)
            } else {
                // An explicit F6 to an unavailable assistant has no fallback.
                return Err("The assistant is no longer visible".into());
            };
            if self.connection.get_input_focus()?.reply()?.focus != self.panel {
                return Ok(());
            }
            self.connection
                .set_input_focus(InputFocus::POINTER_ROOT, previous, x11rb::CURRENT_TIME)?
                .check()?;
            Ok(())
        }
    }
}
