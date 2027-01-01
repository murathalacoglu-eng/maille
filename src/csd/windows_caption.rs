//! Windows 10 has no per-window caption colour attribute. Draw the same strip in
//! the client area and delegate dragging and caption actions to GPUI's Win32 hit tests.
use super::*;
use gpui::{WindowControlArea as Area, rgb};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongW, GetWindowTextW, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
};

pub(super) const HEIGHT: f32 = 30.;
static ICON: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../../assets/app-icon-36.png")));

pub(super) fn handle(window: &Window) -> Option<HWND> {
    if !super::client_caption() || window.is_fullscreen() {
        return None;
    }
    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
    else {
        return None;
    };
    Some(HWND(handle.hwnd.get() as *mut _))
}

pub(super) fn bar(hwnd: HWND, window: &Window) -> Div {
    let mut text = [0u16; 512];
    // SAFETY: hwnd belongs to this live GPUI window. GetWindowTextW is bounded
    // by the supplied buffer and excludes the terminator from its count.
    let (len, style) = unsafe {
        (
            GetWindowTextW(hwnd, &mut text),
            GetWindowLongW(hwnd, GWL_STYLE) as u32,
        )
    };
    let title = String::from_utf16_lossy(&text[..len.max(0) as usize]);
    let forced = crate::integration::display_options().forced_colors;
    let (bg, fg) = forced
        .map(|p| (p.window, p.text))
        .unwrap_or((super::CAPTION_RGB, 0x1e293b));
    let button = |area: Area, glyph: &'static str, label: SharedString| {
        let (hover, ink) =
            forced
                .map(|p| (p.highlight, p.highlight_text))
                .unwrap_or(if area == Area::Close {
                    (0xc42b1c, 0xffffff)
                } else {
                    (0xc5cfe9, fg)
                });
        div()
            .id(match area {
                Area::Min => "window-minimize",
                Area::Max => "window-maximize",
                Area::Close => "window-close",
                Area::Drag => unreachable!(),
            })
            .window_control_area(area)
            .flex_none()
            .w(px(46.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .role(gpui::Role::Button)
            .aria_label(label)
            .font_family("Segoe MDL2 Assets")
            .text_size(px(10.))
            .hover(move |s| s.bg(rgb(hover)).text_color(rgb(ink)))
            .child(glyph)
    };
    div()
        .flex_none()
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .items_center()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .child(
            div()
                .window_control_area(Area::Drag)
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .pl(px(8.))
                .gap(px(4.))
                .child(gpui::img(ICON.clone()).size(px(16.)).flex_none())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family("Segoe UI")
                        .text_size(px(12.))
                        .child(title),
                ),
        )
        .when(style & WS_MINIMIZEBOX.0 != 0, |bar| {
            bar.child(button(
                Area::Min,
                "\u{e921}",
                t!("menu-window-button-minimize"),
            ))
        })
        .when(style & WS_MAXIMIZEBOX.0 != 0, |bar| {
            bar.child(if window.is_maximized() {
                button(Area::Max, "\u{e923}", t!("menu-window-button-restore"))
            } else {
                button(Area::Max, "\u{e922}", t!("menu-window-button-maximize"))
            })
        })
        .child(button(
            Area::Close,
            "\u{e8bb}",
            t!("menu-window-close-window"),
        ))
}
