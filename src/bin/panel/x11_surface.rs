//! Keep presentation traffic off winit's X11 connection. When a graphics
//! driver and winit read the same socket, input can already be queued in
//! userspace while the event loop is still waiting for socket readiness.
//! One connection lives with each surface. No input mask, polling or timer.
use std::{num::NonZeroU32, ptr::NonNull, sync::Arc};
use winit::{
    raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
        RawWindowHandle, WindowHandle, XcbDisplayHandle, XcbWindowHandle,
    },
    window::Window,
};
use x11rb::{connection::Connection, protocol::xproto::ConnectionExt, xcb_ffi::XCBConnection};

struct PresentationWindow {
    connection: XCBConnection,
    screen: i32,
    handle: XcbWindowHandle,
    _owner: Arc<Window>,
}

/// Keep the original winit target available for Wayland, unsupported drivers
/// and X servers that cannot accept another connection.
pub(super) fn create(
    instance: &wgpu::Instance,
    window: &Arc<Window>,
) -> Option<wgpu::Surface<'static>> {
    let RawDisplayHandle::Xlib(display) = window.display_handle().ok()?.as_raw() else {
        return None;
    };
    let RawWindowHandle::Xlib(client) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let xid = NonZeroU32::new(client.window.try_into().ok()?)?;
    let visual = NonZeroU32::new(client.visual_id.try_into().ok()?)?;
    let (connection, screen) = XCBConnection::connect(None).ok()?;
    let root = connection.setup().roots.get(screen)?.root;
    if i32::try_from(screen).ok()? != display.screen {
        return None;
    }

    // Verify the existing client on the new connection before borrowing it.
    // Send both queries together to avoid an extra startup round trip.
    let geometry = connection.get_geometry(xid.get()).ok()?;
    let attributes = connection.get_window_attributes(xid.get()).ok()?;
    if geometry.reply().ok()?.root != root || attributes.reply().ok()?.visual != visual.get() {
        return None;
    }
    let mut handle = XcbWindowHandle::new(xid);
    handle.visual_id = Some(visual);
    instance
        .create_surface(PresentationWindow {
            connection,
            screen: display.screen,
            handle,
            _owner: Arc::clone(window),
        })
        .ok()
}

impl HasDisplayHandle for PresentationWindow {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let connection = NonNull::new(self.connection.get_raw_xcb_connection())
            .ok_or(HandleError::Unavailable)?;
        let display = XcbDisplayHandle::new(Some(connection), self.screen);
        // SAFETY: the returned borrow cannot outlive our owned libxcb connection.
        Ok(unsafe { DisplayHandle::borrow_raw(display.into()) })
    }
}

impl HasWindowHandle for PresentationWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // SAFETY: wgpu retains this owner, including the original winit window,
        // for the surface lifetime. Only its checked XID and visual are borrowed.
        Ok(unsafe { WindowHandle::borrow_raw(self.handle.into()) })
    }
}
