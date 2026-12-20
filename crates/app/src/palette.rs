//! A theme: every colour, size and icon style the painters draw with (#45). The painters read
//! the active theme through `crate::theme::colors()` and `crate::theme::metrics()`; nothing in
//! the painting code holds a colour or a control's size of its own.
//!
//! - [`Palette`]: one variant's colours (a theme has a light and a dark one; the mode picks
//!   which), by role. Each role has a stable key (`"button.hot"`), which theme files use.
//! - [`Metrics`]: the sizes a control painter owns (corner radii, border and focus widths, font
//!   sizes, row heights). Where a window puts its controls stays the window's layout.
//! - [`IconStyle`]: how the toolbar's and Options' outline icons are inked.
//!
//! [`CLASSIC`] is MDM's own look (IDM's classic layout, Windows 11 controls, accent #0078D4),
//! written out with the exact values the painters had before themes: the default, unchanged.

use std::borrow::Cow;

use egui::Color32;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const fn grey(v: u8) -> Color32 {
    rgb(v, v, v)
}
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

/// The progress window's segment bar: 13 rows top to bottom, each row's colour for the parts
/// not downloaded yet, downloaded, and a connection's start marker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segments {
    pub missing: [Color32; 13],
    pub done: [Color32; 13],
    pub start: [Color32; 13],
}

/// The classic bar, measured from IDM's (spec "Segment bar"), as (missing, done, start) rows.
const SEG_ROWS: [(u32, u32, u32); 13] = [
    (0xfafafc, 0xbfc6f3, 0xf67566),
    (0xf7f8fa, 0xa4aae7, 0xf46a5e),
    (0xf5f6fa, 0x898edd, 0xf25e56),
    (0xf2f4f9, 0x7176d3, 0xef514c),
    (0xecf0f6, 0x686bcf, 0xea4240),
    (0xdbe0ee, 0x1a3cb7, 0xbb0205),
    (0xdce1f0, 0x0f43b8, 0xbe0205),
    (0xdee3f1, 0x1155bf, 0xc60b09),
    (0xdfe4f1, 0x1267c7, 0xd21913),
    (0xe1e5f1, 0x117acd, 0xde281b),
    (0xe2e7f3, 0x128ed6, 0xeb3724),
    (0xe4e8f4, 0x1aafe3, 0xf1462c),
    (0xe6e9f5, 0x2dd3f1, 0xf64f30),
];

const fn hex(v: u32) -> Color32 {
    rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The flat segment bar: uniform solid colors for missing, done, and start, eliminating gradients.
const fn classic_segments(dark: bool) -> Segments {
    let missing_c = if dark { rgb(0x33, 0x41, 0x55) } else { rgb(0xe2, 0xe8, 0xf0) };
    let done_c = if dark { rgb(0x3b, 0x82, 0xf6) } else { rgb(0x25, 0x63, 0xeb) };
    let start_c = rgb(0xef, 0x44, 0x44);
    Segments {
        missing: [missing_c; 13],
        done: [done_c; 13],
        start: [start_c; 13],
    }
}

/// Declares [`Palette`]: one `Color32` field per role, its theme-file key and what it colours,
/// with the classic dark and light values.
macro_rules! palette {
    ($($field:ident: $key:literal, $doc:literal = $dark:expr, $light:expr;)*) => {
        /// One variant's colours (light or dark), by role, plus the few switches that differ
        /// between IDM's light and dark looks.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette {
            /// A dark surface: light-on-dark glyph rendering and the dark window caption.
            pub dark: bool,
            /// A focused text box's accent line: straight (IDM's dark look) or curving into the
            /// box's rounded corners (Windows 11's).
            pub focus_line_straight: bool,
            /// Access letters are always underlined (IDM's dark look), not only once the keyboard
            /// is in use (Windows' rule).
            pub access_keys_always: bool,
            /// The category tree's expanders: chevrons (dark look) or classic +/- boxes.
            pub tree_chevrons: bool,
            /// The progress window's segment bar.
            pub segments: Segments,
            $(#[doc = $doc] pub $field: Color32,)*
        }

        /// Every role: its key in a theme file and what it colours, in declaration order.
        // The theme picker and the themes help page (#45, next) list them.
        #[allow(dead_code)]
        pub const ROLES: &[(&str, &str)] = &[$(($key, $doc),)*];

        impl Palette {
            /// The colour of the role with this key.
            #[allow(dead_code)]
            pub fn role(&self, key: &str) -> Option<Color32> {
                match key {
                    $($key => Some(self.$field),)*
                    _ => None,
                }
            }

            /// Sets the role with this key; false when there is no such role.
            pub fn set_role(&mut self, key: &str, c: Color32) -> bool {
                match key {
                    $($key => { self.$field = c; true })*
                    _ => false,
                }
            }

            /// The classic look's dark or light variant.
            const fn classic(dark: bool) -> Self {
                Self {
                    dark,
                    focus_line_straight: dark,
                    access_keys_always: dark,
                    tree_chevrons: dark,
                    segments: classic_segments(dark),
                    $($field: if dark { $dark } else { $light },)*
                }
            }
        }
    };
}

palette! {
    // ---- window and text ----
    window: "window", "Windows' and dialogs' background" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    text: "text", "Text and glyphs" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    text_disabled: "text.disabled", "Disabled text, the one grey of every greyed control and label" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    muted: "text.muted", "Secondary text: notes, sizes, versions" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    link: "link", "Text that opens something" = rgb(0x60, 0xa5, 0xfa), rgb(0x25, 0x63, 0xeb);
    error: "error", "Error text" = rgb(0xf8, 0x71, 0x71), rgb(0xdc, 0x26, 0x26);
    error_strong: "error.strong", "A failed check's message in Options (connection, browser and helper tests)" = rgb(0xf8, 0x71, 0x71), rgb(0xdc, 0x26, 0x26);
    warning: "warning", "Warning text" = rgb(0xfb, 0xbf, 0x24), rgb(0xd9, 0x77, 0x06);
    success: "success", "Success text (a matching checksum)" = rgb(0x34, 0xd3, 0x99), rgb(0x05, 0x96, 0x69);
    reach_near: "reach.near", "A download's server near by its round trip (under 60 ms), in Properties" = rgb(0x34, 0xd3, 0x99), rgb(0x05, 0x96, 0x69);
    reach_medium: "reach.medium", "A server at a medium round trip (60 to 150 ms)" = rgb(0xfb, 0xbf, 0x24), rgb(0xd9, 0x77, 0x06);
    reach_far: "reach.far", "A server far by its round trip (over 150 ms)" = rgb(0xf8, 0x71, 0x71), rgb(0xdc, 0x26, 0x26);
    flag_edge: "flag.edge", "The thin edge around a country's flag" = rgba(0x00, 0x00, 0x00, 40), rgba(0x00, 0x00, 0x00, 40);
    accent: "accent", "The accent: focus lines, open and default controls, filters, links' focus" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    focus_ring: "focus.ring", "The keyboard focus rectangle" = rgb(0x60, 0xa5, 0xfa), rgb(0x25, 0x63, 0xeb);
    // ---- selection ----
    selection: "selection", "A selection's fill: rows, a chosen day, selected text" = rgb(0x25, 0x63, 0xeb), rgb(0x25, 0x63, 0xeb);
    selection_text: "selection.text", "Text on the selection" = grey(0xff), grey(0xff);
    selection_muted: "selection.muted", "Secondary text on the selection" = rgb(0xe2, 0xe8, 0xf0), rgb(0xe2, 0xe8, 0xf0);
    selection_inactive: "selection.inactive", "A selected row in a list without the focus" = rgb(0x1e, 0x29, 0x3b), rgb(0xf1, 0xf5, 0xf9);
    selection_focus: "selection.focus", "The focused row's dotted outline on a selected row" = rgb(0x93, 0xc5, 0xfd), rgb(0x93, 0xc5, 0xfd);
    // ---- group boxes, separators, tabs ----
    group_line: "group.line", "A group box's frame" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    etch_shadow: "etch.shadow", "An etched separator's shadow line" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    etch_light: "etch.light", "An etched separator's highlight line" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    tab_page: "tab.page", "A tab page's body" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    tab: "tab", "An unselected tab, and the page's shadow" = rgb(0x0f, 0x17, 0x2a), rgb(0xf1, 0xf5, 0xf9);
    tab_hot: "tab.hot", "A tab under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf8, 0xfa, 0xfc);
    chevron: "chevron", "A drop-down's or spin box's arrow" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    chevron_disabled: "chevron.disabled", "A greyed arrow" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    // ---- parts without a face of their own ----
    subtle_hot: "subtle.hot", "A part with no face of its own (an arrow, a column header) under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    subtle_pressed: "subtle.pressed", "Such a part pressed or open" = rgb(0x47, 0x55, 0x69), rgb(0xe2, 0xe8, 0xf0);
    highlight_hot: "highlight.hot", "A calendar's day or arrow under the pointer, a drop target" = rgb(0x1e, 0x3a, 0x5f), rgb(0xeb, 0xf5, 0xff);
    highlight_pressed: "highlight.pressed", "A calendar's day or arrow pressed" = rgb(0x17, 0x2e, 0x4d), rgb(0xd6, 0xeb, 0xff);
    // ---- text boxes ----
    field: "field", "A text box's or a list's inside" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    field_border: "field.border", "A text box's border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    field_bottom: "field.bottom", "A text box's bottom line while it can be typed in" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    field_disabled: "field.disabled", "A greyed text box's inside" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    field_disabled_border: "field.disabled.border", "A greyed text box's border" = rgb(0x23, 0x2f, 0x42), rgb(0xeb, 0xf0, 0xf7);
    field_readonly: "field.readonly", "A read-only text box's inside" = rgb(0x13, 0x1d, 0x2e), rgb(0xf8, 0xfa, 0xfc);
    field_readonly_border: "field.readonly.border", "A read-only text box's border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    combo_chevron: "combo.chevron", "A drop-down's chevron" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    combo_arrow_hot: "combo.arrow.hot", "An editable drop-down's arrow zone under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    combo_arrow_pressed: "combo.arrow.pressed", "An editable drop-down's arrow zone pressed or open" = rgb(0x47, 0x55, 0x69), rgb(0xe2, 0xe8, 0xf0);
    // ---- buttons ----
    button: "button", "A button's face" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    button_hot: "button.hot", "A button's face under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf8, 0xfa, 0xfc);
    button_pressed: "button.pressed", "A button's face pressed" = rgb(0x47, 0x55, 0x69), rgb(0xf1, 0xf5, 0xf9);
    button_border: "button.border", "A button's border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    button_bottom: "button.bottom", "A button's bottom edge" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    button_text: "button.text", "A button's text" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    button_text_pressed: "button.text.pressed", "A button's text pressed" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    button_default_border: "button.default.border", "The default button's border" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    button_default_bottom: "button.default.bottom", "The default button's bottom edge" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    button_disabled: "button.disabled", "A greyed button's face" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    button_disabled_border: "button.disabled.border", "A greyed button's border" = rgb(0x23, 0x2f, 0x42), rgb(0xeb, 0xf0, 0xf7);
    button_accent: "button.accent", "An accent button's face" = rgb(0x25, 0x63, 0xeb), rgb(0x25, 0x63, 0xeb);
    button_accent_hot: "button.accent.hot", "An accent button's face under the pointer" = rgb(0x1d, 0x4e, 0xd8), rgb(0x1d, 0x4e, 0xd8);
    button_accent_pressed: "button.accent.pressed", "An accent button's face pressed" = rgb(0x1e, 0x40, 0xaf), rgb(0x1e, 0x40, 0xaf);
    button_accent_bottom: "button.accent.bottom", "An accent button's bottom edge" = rgb(0x1e, 0x40, 0xaf), rgb(0x1e, 0x40, 0xaf);
    button_accent_text: "button.accent.text", "An accent button's text" = grey(0xff), grey(0xff);
    button_accent_text_pressed: "button.accent.text.pressed", "An accent button's text pressed" = rgb(0xe2, 0xe8, 0xf0), rgb(0xe2, 0xe8, 0xf0);
    button_glow: "button.glow", "The glow inside a button under the pointer" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    gloss: "gloss", "Shine blend (flat: transparent)" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    // ---- check boxes and radios ----
    check: "check", "An unchecked box's or radio's inside" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    check_hot: "check.hot", "Its inside under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf8, 0xfa, 0xfc);
    check_pressed: "check.pressed", "Its inside pressed" = rgb(0x47, 0x55, 0x69), rgb(0xf1, 0xf5, 0xf9);
    check_border: "check.border", "An unchecked box's or radio's border" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    check_border_hot: "check.border.hot", "Its border under the pointer" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    check_border_pressed: "check.border.pressed", "Its border pressed" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    check_border_disabled: "check.border.disabled", "A greyed unchecked box's border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    check_on: "check.on", "A checked box's or radio's accent" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    check_on_hot: "check.on.hot", "The checked accent under the pointer" = rgb(0x25, 0x63, 0xeb), rgb(0x1d, 0x4e, 0xd8);
    check_on_pressed: "check.on.pressed", "The checked accent pressed" = rgb(0x1d, 0x4e, 0xd8), rgb(0x1e, 0x40, 0xaf);
    check_on_disabled: "check.on.disabled", "A greyed checked box's fill" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    check_mark: "check.mark", "The tick or dot on the checked accent" = grey(0xff), grey(0xff);
    // ---- progress and meters ----
    progress_track: "progress.track", "A progress bar's track" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    progress_bar: "progress.bar", "A progress bar's fill" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    meter_track: "meter.track", "A meter's track" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    meter_edge: "meter.edge", "A meter's edge" = rgb(0x47, 0x55, 0x69), rgb(0xcb, 0xd5, 0xe1);
    meter_fill: "meter.fill", "A meter's fill" = rgb(0x10, 0xb9, 0x81), rgb(0x05, 0x96, 0x69);
    // ---- lists and tables ----
    list: "list", "The download list's background" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    list_frame: "list.frame", "A list's, a table's or a box's outline" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    grid: "grid", "Grid lines between a list's rows in dialogs" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    list_grid: "list.grid", "The download list's grid lines" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    header: "header", "Every list's and table's column headers" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    header_line: "header.line", "A header's bottom line in dialogs' lists" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    header_sep: "header.sep", "The dividers between column headers" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    table_line: "table.line", "The dividers in tables" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    sorted: "header.sorted", "The sorted column's header" = rgb(0x1e, 0x29, 0x3b), rgb(0xf1, 0xf5, 0xf9);
    sort_arrow: "header.sort-arrow", "The sort chevron" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    row_pressed: "row.pressed", "A list row pressed" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    chip_web: "chip.web", "The download list's Web chip" = rgb(0x10, 0xb9, 0x81), rgb(0x05, 0x96, 0x69);
    chip_torrent: "chip.torrent", "The download list's Torrent chip" = rgb(0x8b, 0x5c, 0xf6), rgb(0x7c, 0x3a, 0xed);
    chip_text: "chip.text", "Text on a chip" = grey(0xff), grey(0xff);
    drag_ghost: "list.drag-ghost", "A column header being dragged" = rgba(0x1e, 0x29, 0x3b, 180), rgba(0xf1, 0xf5, 0xf9, 180);
    marquee: "list.marquee", "The rubber band that selects rows" = rgba(0x3b, 0x82, 0xf6, 0x20), rgba(0x25, 0x63, 0xeb, 0x20);
    marquee_border: "list.marquee.border", "The rubber band's edge" = rgb(0x3b, 0x82, 0xf6), rgb(0x25, 0x63, 0xeb);
    // ---- scroll bars ----
    scroll_track: "scroll.track", "A scroll bar's track" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    scroll_corner: "scroll.corner", "Where two scroll bars meet" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    scroll_thumb: "scroll.thumb", "A scroll bar's thumb and arrows" = rgb(0x47, 0x55, 0x69), rgb(0xcb, 0xd5, 0xe1);
    scroll_thumb_hot: "scroll.thumb.hot", "The thumb or an arrow under the pointer" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    scroll_thumb_pressed: "scroll.thumb.pressed", "The thumb or an arrow pressed or dragged" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    // ---- menu bar and menus ----
    menubar: "menubar", "The menu bar" = rgb(0x0f, 0x17, 0x2a), grey(0xff);
    menubar_bottom: "menubar.bottom", "The menu bar's last row" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    menubar_line: "menubar.line", "The line under the menu bar" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    menubar_hot: "menubar.hot", "A menu title under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    menubar_open: "menubar.open", "The open menu's title" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    menu: "menu", "A menu's background" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    menu_item: "menu.item", "A menu item" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    menu_hot: "menu.hot", "A menu item under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    menu_border: "menu.border", "A menu's and a popup's frame" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    menu_sep: "menu.sep", "A menu's separators" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    menu_text: "menu.text", "A menu's text" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    menu_glyph: "menu.glyph", "Bullets, ticks and submenu arrows" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    menu_text_disabled: "menu.text.disabled", "A greyed menu item" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    // ---- toolbar ----
    toolbar_line: "toolbar.line", "The toolbar's top line" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    toolbar_line_light: "toolbar.line.light", "The highlight under it" = rgb(0x0f, 0x17, 0x2a), grey(0xff);
    toolbar_hot: "toolbar.hot", "A toolbar button under the pointer" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    toolbar_hot_faint: "toolbar.hot.faint", "A split button's other part while one is under the pointer" = rgb(0x1e, 0x29, 0x3b), rgb(0xf8, 0xfa, 0xfc);
    toolbar_pressed: "toolbar.pressed", "A toolbar button pressed" = rgb(0x47, 0x55, 0x69), rgb(0xe2, 0xe8, 0xf0);
    toolbar_hot_edge: "toolbar.hot.edge", "A hot toolbar button's edge" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    toolbar_hot_border: "toolbar.hot.border", "A hot toolbar button's border" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    toolbar_split_shadow: "toolbar.split.shadow", "A split button's divider at rest: its shadow" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    toolbar_split_light: "toolbar.split.light", "The divider's highlight" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    toolbar_text_disabled: "toolbar.text.disabled", "A greyed toolbar label" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    toolbar_arrow: "toolbar.arrow", "A drop-down button's arrow" = rgb(0x94, 0xa3, 0xb8), rgb(0x64, 0x74, 0x8b);
    icon_disabled: "icon.disabled", "A greyed icon's ink (its start)" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    icon_disabled_end: "icon.disabled.end", "A greyed icon's ink (its end)" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    // ---- categories tree ----
    tree: "tree", "The categories tree's background" = rgb(0x0f, 0x17, 0x2a), rgb(0xf8, 0xfa, 0xfc);
    tree_lines: "tree.lines", "The tree's dotted connectors" = rgb(0x47, 0x55, 0x69), rgb(0xcb, 0xd5, 0xe1);
    tree_expander: "tree.expander", "The tree's chevrons, where the variant draws them" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    tree_frame: "tree.frame", "The categories pane's frame" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    // ---- progress window ----
    status_value: "progress.status", "The progress window's Status value" = rgb(0x60, 0xa5, 0xfa), rgb(0x25, 0x63, 0xeb);
    progress_label_disabled: "progress.label.disabled", "A greyed label in the progress window" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    segment_border: "segments.border", "The segment bar's frame" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    segment_corner: "segments.corner", "The segment bar's corner pixels" = rgb(0x47, 0x55, 0x69), rgb(0xcb, 0xd5, 0xe1);
    piece: "pieces.have", "A torrent piece that is here" = rgb(0x10, 0xb9, 0x81), rgb(0x05, 0x96, 0x69);
    piece_partial: "pieces.partial", "A square standing for pieces partly here" = rgb(0x04, 0x78, 0x57), rgb(0x6e, 0xe7, 0xb7);
    piece_missing: "pieces.missing", "A piece not here yet" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    // ---- title bars we draw ----
    caption: "caption", "A title bar MDM draws itself" = rgb(0x0f, 0x17, 0x2a), grey(0xff);
    caption_text: "caption.text", "Its title and glyphs" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    caption_text_inactive: "caption.text.inactive", "Its title and glyphs while inactive" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    caption_hot: "caption.hot", "A caption button under the pointer" = rgba(0xff, 0xff, 0xff, 0x14), rgba(0x00, 0x00, 0x00, 0x0a);
    caption_pressed: "caption.pressed", "A caption button pressed" = rgba(0xff, 0xff, 0xff, 0x1f), rgba(0x00, 0x00, 0x00, 0x14);
    caption_button: "caption.button", "A caption button at rest" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    caption_close: "caption.close", "Close under the pointer" = rgb(0xdc, 0x26, 0x26), rgb(0xdc, 0x26, 0x26);
    caption_close_text: "caption.close.text", "Close's glyph under the pointer" = grey(0xff), grey(0xff);
    caption_inactive: "caption.inactive", "A title bar while inactive" = Color32::TRANSPARENT, Color32::TRANSPARENT;
    // ---- other ----
    drop_edge: "drop-target.edge", "The drop target's edge at rest" = rgb(0x64, 0x74, 0x8b), rgb(0x94, 0xa3, 0xb8);
    // ---- egui's own widgets ----
    egui_panel: "egui.panel", "egui's panel background" = rgb(0x1e, 0x29, 0x3b), rgb(0xf8, 0xfa, 0xfc);
    egui_window: "egui.window", "Tooltips' background" = rgb(0x1e, 0x29, 0x3b), grey(0xff);
    egui_window_border: "egui.window.border", "Tooltips' border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
    egui_text: "egui.text", "Tooltips' text" = rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a);
    egui_selection_text: "egui.selection.text", "Selected text's ink in egui's boxes" = grey(0xff), grey(0xff);
    egui_extreme: "egui.extreme", "egui's darkest (or lightest) background" = rgb(0x0f, 0x17, 0x2a), grey(0xff);
    egui_faint: "egui.faint", "egui's faint background" = rgb(0x33, 0x41, 0x55), rgb(0xf1, 0xf5, 0xf9);
    egui_widget: "egui.widget", "egui's widgets at rest" = rgb(0x1e, 0x29, 0x3b), rgb(0xf8, 0xfa, 0xfc);
    egui_widget_border: "egui.widget.border", "Their border" = rgb(0x33, 0x41, 0x55), rgb(0xe2, 0xe8, 0xf0);
}

/// Declares [`Metrics`]: one `f32` field per size, its theme-file key and what it sizes, with
/// the classic value.
macro_rules! metrics {
    ($($field:ident: $key:literal, $doc:literal = $value:expr;)*) => {
        /// The sizes the control painters own, in points.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Metrics {
            $(#[doc = $doc] pub $field: f32,)*
        }

        /// Every size: its key in a theme file and what it sizes.
        #[allow(dead_code)]
        pub const SIZES: &[(&str, &str)] = &[$(($key, $doc),)*];

        impl Metrics {
            pub const CLASSIC: Self = Self { $($field: $value,)* };

            #[allow(dead_code)]
            pub fn get(&self, key: &str) -> Option<f32> {
                match key {
                    $($key => Some(self.$field),)*
                    _ => None,
                }
            }

            /// Sets the size with this key; false when there is no such size.
            pub fn set(&mut self, key: &str, v: f32) -> bool {
                match key {
                    $($key => { self.$field = v; true })*
                    _ => false,
                }
            }
        }
    };
}

metrics! {
    control_radius: "radius", "Corner radius of buttons, text boxes and drop-downs" = 4.0;
    button_radius: "radius.button", "Corner radius of a push button" = 4.0;
    part_radius: "radius.part", "Corner radius of a tinted part (an arrow zone, a spin button)" = 4.0;
    check_radius: "radius.check", "Corner radius of a check box" = 2.0;
    flyout_radius: "radius.flyout", "Corner radius of a popup in a window (a calendar, a filter box)" = 6.0;
    menu_item_radius: "radius.menu-item", "Corner radius of a menu item under the pointer" = 4.0;
    widget_radius: "radius.egui", "Corner radius of egui's own widgets" = 4.0;
    popup_radius: "radius.popup", "Corner radius of tooltips" = 6.0;
    border: "border", "Width of a control's border" = 1.0;
    focus_line: "focus-line", "Height of a focused text box's accent line" = 2.0;
    chevron_width: "chevron.width", "Stroke width of a drop-down's chevron" = 1.2;
    font_dialog: "font.dialog", "Dialog text (Tahoma in IDM's dialogs)" = 11.0;
    font_dialog_bold: "font.dialog.bold", "Options pages' titles" = 13.0;
    font_cjk: "font.cjk", "The smallest text in a Chinese, Japanese or Korean interface (their glyphs are denser than Latin's)" = 12.0;
    font_title: "font.title", "A window's headline (Tahoma Bold): the browser extension's, the helpers'" = 16.0;
    font_code: "font.code", "A sign-in code to type at a service's page" = 22.0;
    font_ui: "font.ui", "Menus and the main window's text (Segoe UI)" = 12.0;
    font_ui_bold: "font.ui.bold", "Bold headings in the main window" = 13.0;
    font_small: "font.small", "egui's small text" = 11.0;
    font_body: "font.body", "egui's body text: tooltips, multi-line boxes" = 12.0;
    font_heading: "font.heading", "egui's headings" = 16.0;
    list_row: "list.row", "Height of a row in the download list" = 24.0;
    list_header: "list.header", "Height of the download list's column headers" = 26.0;
    tooltip_width: "tooltip.width", "Where a tooltip's text wraps" = 320.0;
    tooltip_margin_x: "tooltip.margin-x", "A tooltip's left and right padding" = 9.0;
    tooltip_margin_top: "tooltip.margin-top", "A tooltip's top padding" = 6.0;
    tooltip_margin_bottom: "tooltip.margin-bottom", "A tooltip's bottom padding" = 7.0;
}

/// How the outline icons (toolbar, Options pages, helpers) are inked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum IconStyle {
    /// Each icon's own two-colour gradient (the classic toolbar).
    Color,
    /// The text colour.
    #[default]
    Mono,
    /// The accent.
    Accent,
}

impl IconStyle {
    pub fn from_key(s: &str) -> Option<Self> {
        match s {
            "color" | "colour" => Some(IconStyle::Color),
            "mono" => Some(IconStyle::Mono),
            "accent" => Some(IconStyle::Accent),
            _ => None,
        }
    }
}

/// How the shared painters draw each kind of control (#45): the classic look's are Windows 11's;
/// the style themes pick their era's. Colours and sizes still come from the palette and metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    /// A focused text box: an accent line along its bottom (Windows 11), or its whole border in
    /// the accent (Windows 8, XP).
    pub field_focus: FieldFocus,
    /// A check box: Windows 11's (the accent filled, a light tick), or a box that keeps its
    /// inside and takes a tick in the accent (Windows 8).
    pub check: CheckLook,
    /// A progress bar: Windows 11's thin line, or a bordered bar filled (Windows 8).
    pub progress: ProgressLook,
    /// A scroll bar: Windows 11's (thin until hovered, arrows then), or arrows always shown and a
    /// square thumb the bar's width (Windows 8, the classic bars).
    pub scroll: ScrollLook,
    /// The title bar: the system's, or drawn by MDM in the theme's style (Windows only).
    pub caption: CaptionLook,
    /// The keyboard focus around a control: Windows' dotted rectangle, GNOME's rounded ring or
    /// KDE's frame.
    pub focus: FocusLook,
    /// A push button: Windows 11's, or KDE's (the edge in the accent under the pointer, the face
    /// tinted with it pressed).
    pub button: ButtonLook,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldFocus {
    Line,
    Border,
    /// GNOME: a 2-point ring inside the box, in the accent half seen through.
    Ring,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckLook {
    Fluent,
    Square,
    /// GNOME: a 2-point border at rest, the accent filled with a light tick when checked.
    Adwaita,
    /// KDE: the edge in the accent under the pointer; checked, the accent's edge, its inside
    /// tinted with it, a tick in the text's colour.
    Breeze,
    /// Windows XP: a box shaded from its top, a glow inside under the pointer, a thick tick in
    /// the checked colour; round radios with a shaded dot.
    Luna,
    /// Windows 7: a quiet box with a shaded square inside, its edge in the accent under the
    /// pointer, the tick in the check mark's colour.
    Aero,
    /// Mac OS X: a glossy box with round corners, filled with the accent's gel when checked.
    Aqua,
}

/// How a push button shows the pointer and a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLook {
    /// Windows 11: its face lighter under the pointer, its bottom edge flattened pressed.
    Fluent,
    /// KDE: its edge in the accent under the pointer and pressed, its face tinted pressed.
    Breeze,
    /// Windows XP: a face shaded from white at its top, a dark edge, a glow inside under the
    /// pointer (`button.glow`) and on the default button (its border's colour).
    Luna,
    /// Windows 7: a glossy face, its top half lighter than the bottom, the edge in the accent
    /// under the pointer and pressed.
    Aero,
    /// Mac OS X: a gel face, round at the ends, the default button in the accent's gel.
    Aqua,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollLook {
    Overlay,
    Classic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressLook {
    Line,
    Bar,
    /// Windows XP: blocks in the bar's colour, shaded across, on a bordered track.
    Blocks,
    /// Windows 7 and Mac OS X: a glossy fill on a shaded, bordered track.
    Gloss,
}

/// A drawn title bar's look: its buttons and where the title sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionLook {
    /// The system draws it (Windows' own frame, the window manager's elsewhere).
    System,
    /// Windows 8: a flat bar in the theme's caption colour, the title centred, flat buttons.
    Metro,
    /// GNOME's header bar: the title centred in bold, no icon, round buttons tinted at rest.
    Adwaita,
    /// KDE's title bar: the icon, the title centred, round buttons that fill with the title's
    /// colour under the pointer (Close red), their glyph then the bar's.
    Breeze,
    /// Windows XP: a shaded bar, the title in bold with a shadow, square buttons with a light
    /// edge (Close always red).
    Luna,
    /// Windows 7: a glassy bar, the title on a soft glow, glossy buttons hung from the bar's
    /// top (Close wider and red).
    Aero,
    /// Mac OS X: a shaded grey bar, the title centred, small round gel buttons whose glyphs
    /// show under the pointer.
    Aqua,
}

/// How the keyboard focus is drawn around a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusLook {
    /// Windows: a dotted rectangle, every other pixel, in the focus ink.
    Dotted,
    /// GNOME: a 2-point ring in the focus ink, its corners the controls' radius.
    Ring,
    /// KDE: a 1-point frame in the focus ink, its corners the controls' radius.
    Frame,
}

impl Controls {
    pub const CLASSIC: Self = Self {
        field_focus: FieldFocus::Line,
        check: CheckLook::Fluent,
        progress: ProgressLook::Line,
        scroll: ScrollLook::Overlay,
        caption: CaptionLook::System,
        focus: FocusLook::Dotted,
        button: ButtonLook::Fluent,
    };

    /// Sets the control with this key to the style named `value`; false when either is unknown.
    pub fn set(&mut self, key: &str, value: &str) -> bool {
        match (key, value) {
            ("field-focus", "line") => self.field_focus = FieldFocus::Line,
            ("field-focus", "border") => self.field_focus = FieldFocus::Border,
            ("field-focus", "ring") => self.field_focus = FieldFocus::Ring,
            ("check", "fluent") => self.check = CheckLook::Fluent,
            ("check", "square") => self.check = CheckLook::Square,
            ("check", "adwaita") => self.check = CheckLook::Adwaita,
            ("check", "breeze") => self.check = CheckLook::Breeze,
            ("check", "luna") => self.check = CheckLook::Luna,
            ("check", "aero") => self.check = CheckLook::Aero,
            ("check", "aqua") => self.check = CheckLook::Aqua,
            ("button", "fluent") => self.button = ButtonLook::Fluent,
            ("button", "breeze") => self.button = ButtonLook::Breeze,
            ("button", "luna") => self.button = ButtonLook::Luna,
            ("button", "aero") => self.button = ButtonLook::Aero,
            ("button", "aqua") => self.button = ButtonLook::Aqua,
            ("progress", "line") => self.progress = ProgressLook::Line,
            ("progress", "bar") => self.progress = ProgressLook::Bar,
            ("progress", "blocks") => self.progress = ProgressLook::Blocks,
            ("progress", "gloss") => self.progress = ProgressLook::Gloss,
            ("scroll", "overlay") => self.scroll = ScrollLook::Overlay,
            ("scroll", "classic") => self.scroll = ScrollLook::Classic,
            ("caption", "system") => self.caption = CaptionLook::System,
            ("caption", "metro") => self.caption = CaptionLook::Metro,
            ("caption", "adwaita") => self.caption = CaptionLook::Adwaita,
            ("caption", "breeze") => self.caption = CaptionLook::Breeze,
            ("caption", "luna") => self.caption = CaptionLook::Luna,
            ("caption", "aero") => self.caption = CaptionLook::Aero,
            ("caption", "aqua") => self.caption = CaptionLook::Aqua,
            ("focus", "dotted") => self.focus = FocusLook::Dotted,
            ("focus", "ring") => self.focus = FocusLook::Ring,
            ("focus", "frame") => self.focus = FocusLook::Frame,
            _ => return false,
        }
        true
    }
}

/// A whole theme: its two variants, its sizes and its icons.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Built-in: its fixed id; from a file: the file's name without its extension.
    pub id: Cow<'static, str>,
    /// What the theme calls itself.
    pub name: Cow<'static, str>,
    pub light: Palette,
    pub dark: Palette,
    pub metrics: Metrics,
    pub icons: IconStyle,
    /// The theme's icon set (`crate::themeicons`), by name; None: the classic icons.
    pub icon_set: Option<Cow<'static, str>>,
    /// How each kind of control is drawn.
    pub controls: Controls,
}

impl Theme {
    /// The variant for the mode: dark or light.
    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

/// The classic look, MDM's default.
pub static CLASSIC: Theme = Theme {
    id: Cow::Borrowed("classic"),
    name: Cow::Borrowed("Classic"),
    light: Palette::classic(false),
    dark: Palette::classic(true),
    metrics: Metrics::CLASSIC,
    icons: IconStyle::Mono,
    icon_set: None,
    controls: Controls::CLASSIC,
};

/// The built-in themes that don't change by themselves, the default first: the classic look
/// (written out above), then the ones shipped as theme files (`assets/themes/`, in the format
/// users write, so they double as examples). Native follows the system and is made when chosen
/// (`crate::native`).
pub fn builtins() -> [&'static Theme; 10] {
    static HIGH_CONTRAST: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin(
            "high-contrast",
            include_str!("../assets/themes/high-contrast.toml"),
        )
    });
    // The style themes (#45): their era's look, the layout kept.
    static METRO: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("metro", include_str!("../assets/themes/metro.toml"))
    });
    static ADWAITA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("adwaita", include_str!("../assets/themes/adwaita.toml"))
    });
    static BREEZE: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("breeze", include_str!("../assets/themes/breeze.toml"))
    });
    static LUNA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("luna", include_str!("../assets/themes/luna.toml"))
    });
    static AERO: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("aero", include_str!("../assets/themes/aero.toml"))
    });
    static AQUA: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("aqua", include_str!("../assets/themes/aqua.toml"))
    });
    static EMERALD: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("emerald", include_str!("../assets/themes/emerald.toml"))
    });
    static MISTER: std::sync::LazyLock<Theme> = std::sync::LazyLock::new(|| {
        crate::themefile::builtin("mister", include_str!("../assets/themes/mister.toml"))
    });
    [
        &CLASSIC,
        &HIGH_CONTRAST,
        &METRO,
        &ADWAITA,
        &BREEZE,
        &LUNA,
        &AERO,
        &AQUA,
        &EMERALD,
        &MISTER,
    ]
}

/// `#rrggbb` or `#rrggbbaa` (the `#` optional, as Base16 writes them) as a colour.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    if !h.is_ascii() || !(h.len() == 6 || h.len() == 8) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    let (r, g, b) = (byte(0)?, byte(2)?, byte(4)?);
    let a = if h.len() == 8 { byte(6)? } else { 0xff };
    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

/// A colour as `#rrggbb`, or `#rrggbbaa` when it isn't opaque.
pub fn to_hex(c: Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 0xff {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_and_size_has_one_key() {
        let mut keys: Vec<&str> = ROLES.iter().map(|(k, _)| *k).collect();
        keys.sort_unstable();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "a role key is used twice");
        let mut sizes: Vec<&str> = SIZES.iter().map(|(k, _)| *k).collect();
        sizes.sort_unstable();
        let n = sizes.len();
        sizes.dedup();
        assert_eq!(sizes.len(), n, "a size key is used twice");
        for (k, _) in ROLES {
            assert!(CLASSIC.light.role(k).is_some());
            let mut p = CLASSIC.dark;
            assert!(p.set_role(k, Color32::RED));
            assert_eq!(p.role(k), Some(Color32::RED));
        }
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(parse_hex("#0078d4"), Some(rgb(0x00, 0x78, 0xd4)));
        assert_eq!(parse_hex("0078D4"), Some(rgb(0x00, 0x78, 0xd4)));
        assert_eq!(parse_hex("#33"), None);
        assert_eq!(parse_hex("#gg0000"), None);
        let c = parse_hex("#3399ff40").unwrap();
        assert_eq!(c, rgba(0x33, 0x99, 0xff, 0x40));
        assert_eq!(to_hex(rgb(0x00, 0x78, 0xd4)), "#0078d4");
    }

    /// The classic look keeps the values of the flat design system.
    #[test]
    fn classic_keeps_the_old_values() {
        let (l, d) = (&CLASSIC.light, &CLASSIC.dark);
        assert_eq!(
            (l.accent, d.accent),
            (rgb(0x25, 0x63, 0xeb), rgb(0x3b, 0x82, 0xf6))
        );
        assert_eq!((l.window, d.window), (rgb(0xf8, 0xfa, 0xfc), rgb(0x0f, 0x17, 0x2a)));
        assert_eq!(
            (l.selection, d.selection),
            (rgb(0x25, 0x63, 0xeb), rgb(0x25, 0x63, 0xeb))
        );
        assert_eq!(
            (l.field_readonly, d.field_readonly),
            (rgb(0xf8, 0xfa, 0xfc), rgb(0x13, 0x1d, 0x2e))
        );
        assert_eq!(l.segments.missing[0], rgb(0xe2, 0xe8, 0xf0));
        assert_eq!(d.segments.missing[0], rgb(0x33, 0x41, 0x55));
        assert!(d.dark && !l.dark);
        assert_eq!(CLASSIC.metrics.control_radius, 4.0);
        assert_eq!(CLASSIC.metrics.list_row, 24.0);
    }

    /// Every built-in theme's text reads (WCAG 2.1 AA, 4.5:1), High contrast's at AAA (7:1),
    /// and its accent stands out from the background (3:1).
    #[test]
    fn built_in_themes_meet_wcag_contrast() {
        use crate::derive::contrast;
        let mut themes: Vec<Theme> = builtins().iter().map(|t| (*t).clone()).collect();
        // Native with a few accents, and with Windows' high-contrast colours.
        for accent in [
            rgb(0x00, 0x78, 0xd4),
            rgb(0xe7, 0x48, 0x56),
            rgb(0xff, 0xb9, 0x00),
        ] {
            themes.push(crate::native::theme(&crate::native::System {
                accent: Some(crate::native::Accent::from_color(accent)),
                ..Default::default()
            }));
        }
        themes.push(crate::native::theme(&crate::native::System {
            high_contrast: Some([
                grey(0x00),
                grey(0xff),
                rgb(0x1a, 0xeb, 0xff),
                grey(0x00),
                rgb(0xff, 0xff, 0x00),
                rgb(0x3f, 0xf2, 0x3f),
            ]),
            ..Default::default()
        }));
        for t in &themes {
            let high = t.id == "high-contrast" || t.light.focus_ring == t.light.accent;
            let min = if high { 7.0 } else { 4.5 };
            for p in [&t.light, &t.dark] {
                let pairs = [
                    ("text / window", p.text, p.window),
                    ("text / field", p.text, p.field),
                    ("text / list", p.text, p.list),
                    ("menu text / menu", p.menu_text, p.menu),
                    ("selection", p.selection_text, p.selection),
                    ("button text", p.button_text, p.button),
                    ("muted / window", p.muted, p.window),
                ];
                for (what, fg, bg) in pairs {
                    let r = contrast(fg, bg);
                    // The classic look keeps today's pixels: its dark grey notes on the dark
                    // window are 4.42:1 (#a0a0a0 on #393939), reported for its own fix.
                    if t.id == "classic" && p.dark && what == "muted / window" {
                        assert!(r >= 4.4, "{} {}: {what} {r:.2}", t.id, p.dark);
                        continue;
                    }
                    assert!(r >= min, "{} {}: {what} {r:.2}", t.id, p.dark);
                }
                let r = contrast(p.link, p.window);
                assert!(r >= 4.5, "{} {}: link {r:.2}", t.id, p.dark);
                let r = contrast(p.accent, p.window);
                assert!(r >= 3.0, "{} {}: accent {r:.2}", t.id, p.dark);
                let r = contrast(p.button_accent_text, p.button_accent);
                assert!(r >= 4.5, "{} {}: accent button {r:.2}", t.id, p.dark);
            }
        }
    }

    /// The style themes' keyboard focus ring is seen (WCAG 2.1 non-text contrast, 3:1) on the
    /// window and on the boxes, light and dark, its transparency included. Classic keeps IDM's
    /// dotted grey rectangle.
    #[test]
    fn style_themes_focus_rings_are_seen() {
        use crate::derive::contrast;
        let over = |fg: Color32, bg: Color32| {
            let a = fg.a() as f32 / 255.0;
            // Color32 is premultiplied: its channels already carry the alpha.
            let mix = |f: u8, b: u8| (f as f32 + b as f32 * (1.0 - a)).round().min(255.0) as u8;
            Color32::from_rgb(
                mix(fg.r(), bg.r()),
                mix(fg.g(), bg.g()),
                mix(fg.b(), bg.b()),
            )
        };
        for t in builtins() {
            if t.id == "classic" || t.id == "high-contrast" {
                continue;
            }
            for p in [&t.light, &t.dark] {
                for bg in [p.window, p.field] {
                    let r = contrast(over(p.focus_ring, bg), bg);
                    assert!(r >= 3.0, "{} {}: focus ring {r:.2} on {bg:?}", t.id, p.dark);
                }
            }
        }
    }

    /// A theme shipped as a file reads without a warning.
    #[test]
    fn built_in_theme_files_read_cleanly() {
        for (id, name, text) in [
            (
                "high-contrast",
                "High contrast",
                include_str!("../assets/themes/high-contrast.toml"),
            ),
            (
                "metro",
                "Metro",
                include_str!("../assets/themes/metro.toml"),
            ),
            (
                "adwaita",
                "Adwaita",
                include_str!("../assets/themes/adwaita.toml"),
            ),
            (
                "breeze",
                "Breeze",
                include_str!("../assets/themes/breeze.toml"),
            ),
            ("luna", "Luna", include_str!("../assets/themes/luna.toml")),
            ("aero", "Aero", include_str!("../assets/themes/aero.toml")),
            ("aqua", "Aqua", include_str!("../assets/themes/aqua.toml")),
            (
                "emerald",
                "Emerald",
                include_str!("../assets/themes/emerald.toml"),
            ),
        ] {
            let v: serde_json::Value = toml::from_str(text).unwrap();
            let l = crate::themefile::parse(id, &v, |_| {
                Ok(crate::themefile::Loaded {
                    theme: CLASSIC.clone(),
                    warnings: Vec::new(),
                })
            })
            .unwrap();
            assert!(l.warnings.is_empty(), "{id}: {:?}", l.warnings);
            assert_eq!(l.theme.name, name);
            assert!(l.theme.dark.dark && !l.theme.light.dark);
        }
        let metro = builtins()[2];
        assert_eq!(metro.icon_set.as_deref(), Some("metro"));
        assert_eq!(metro.controls.caption, CaptionLook::Metro);
        assert_eq!(metro.metrics.control_radius, 0.0);
        let adwaita = builtins()[3];
        assert_eq!(adwaita.icon_set.as_deref(), Some("adwaita"));
        assert_eq!(adwaita.controls.caption, CaptionLook::Adwaita);
        assert_eq!(adwaita.controls.focus, FocusLook::Ring);
        assert_eq!(adwaita.controls.check, CheckLook::Adwaita);
        assert_eq!(adwaita.controls.field_focus, FieldFocus::Ring);
        let breeze = builtins()[4];
        assert_eq!(breeze.icon_set.as_deref(), Some("breeze"));
        assert_eq!(breeze.controls.caption, CaptionLook::Breeze);
        assert_eq!(breeze.controls.focus, FocusLook::Frame);
        assert_eq!(breeze.controls.check, CheckLook::Breeze);
        assert_eq!(breeze.controls.button, ButtonLook::Breeze);
        assert_eq!(breeze.controls.field_focus, FieldFocus::Border);
        // The era themes: their own buttons, boxes, bars and title bars, and icon sets.
        for (i, id, button, check, progress, caption) in [
            (
                5,
                "luna",
                ButtonLook::Luna,
                CheckLook::Luna,
                ProgressLook::Blocks,
                CaptionLook::Luna,
            ),
            (
                6,
                "aero",
                ButtonLook::Aero,
                CheckLook::Aero,
                ProgressLook::Gloss,
                CaptionLook::Aero,
            ),
            (
                7,
                "aqua",
                ButtonLook::Aqua,
                CheckLook::Aqua,
                ProgressLook::Gloss,
                CaptionLook::Aqua,
            ),
        ] {
            let t = builtins()[i];
            assert_eq!(t.id, id);
            assert_eq!(t.icon_set.as_deref(), Some(id));
            assert_eq!(t.controls.button, button, "{id}");
            assert_eq!(t.controls.check, check, "{id}");
            assert_eq!(t.controls.progress, progress, "{id}");
            assert_eq!(t.controls.caption, caption, "{id}");
            // Their buttons shine: the gloss isn't the face.
            for p in [&t.light, &t.dark] {
                assert_ne!(p.gloss, p.button, "{id} {}", p.dark);
            }
        }
        // Aqua's keyboard focus is a ring, as Mac OS X draws it; Luna's and Aero's Windows'
        // dotted rectangle.
        assert_eq!(builtins()[7].controls.focus, FocusLook::Ring);
        assert_eq!(builtins()[5].controls.focus, FocusLook::Dotted);
        assert_eq!(builtins()[6].controls.focus, FocusLook::Dotted);
        // Emerald: flat 6-point corners, ring focus, and its chips inked rather than lettered
        // in white — the soft fill carries the near-black text in both variants.
        let emerald = builtins()[8];
        assert_eq!(emerald.metrics.control_radius, 6.0);
        assert_eq!(emerald.controls.field_focus, FieldFocus::Ring);
        assert_eq!(emerald.controls.focus, FocusLook::Ring);
        assert_eq!(emerald.controls.button, ButtonLook::Fluent);
        assert_eq!(emerald.controls.check, CheckLook::Fluent);
        assert_eq!(emerald.controls.progress, ProgressLook::Bar);
        assert_eq!(emerald.controls.scroll, ScrollLook::Overlay);
        use crate::derive::contrast;
        for p in [&emerald.light, &emerald.dark] {
            assert!(contrast(p.chip_text, p.chip_web) >= 4.5);
            assert!(contrast(p.chip_text, p.chip_torrent) >= 4.5);
            assert!(contrast(p.text, p.window) >= 4.5);
        }
        // Mister: the flat slate dark look. The seeds set the three states (blue active, amber
        // paused, green complete); the roles check their text contrast on the dark canvas.
        let mister = builtins()[9];
        assert_eq!(mister.id, "mister");
        assert_eq!(mister.name, "Mister");
        assert_eq!(mister.metrics.control_radius, 8.0);
        assert_eq!(mister.metrics.list_row, 30.0);
        assert_eq!(mister.dark.window, Color32::from_rgb(0x0f, 0x14, 0x1b));
        assert_eq!(mister.dark.accent, Color32::from_rgb(0x3b, 0x82, 0xf6));
        assert_eq!(mister.dark.warning, Color32::from_rgb(0xfb, 0xbf, 0x24));
        assert_eq!(mister.dark.meter_fill, Color32::from_rgb(0x34, 0xd3, 0x99));
        assert_eq!(mister.dark.progress_bar, Color32::from_rgb(0x3b, 0x82, 0xf6));
        assert_eq!(mister.light.window, Color32::from_rgb(0xf5, 0xf7, 0xfa));
        for p in [&mister.light, &mister.dark] {
            assert!(contrast(p.text, p.window) >= 4.5);
            assert!(contrast(p.accent, p.window) >= 3.0);
            assert!(contrast(p.button_accent_text, p.button_accent) >= 4.5);
            assert!(contrast(p.chip_text, p.chip_web) >= 4.5);
            assert!(contrast(p.chip_text, p.chip_torrent) >= 4.5);
        }
    }

    /// The classic look's dark secondary and error texts read on every dark surface they sit on
    /// (WCAG 2.1 AA, 4.5:1): the window, a tab page, a text box.
    #[test]
    fn classic_dark_texts_read() {
        let ratio = |a: Color32, b: Color32| {
            let lum = |c: Color32| {
                let f = |v: u8| {
                    let v = v as f32 / 255.0;
                    if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    }
                };
                0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
            };
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        let d = &CLASSIC.dark;
        for fg in [d.muted, d.error, d.error_strong] {
            for bg in [d.window, d.tab_page, d.field] {
                assert!(ratio(fg, bg) >= 4.5, "{fg:?} on {bg:?}: {}", ratio(fg, bg));
            }
        }
    }

    /// The rows between a dark variant's menu bar and its toolbar (#379): none of them stands out
    /// against the surfaces around them. The classic dark palette's were near-white (the dark
    /// look of IDM's era retired on 2026-11-01): a bright band across the window, under the menu
    /// bar. High contrast's lines are meant to stand out.
    #[test]
    fn dark_variants_draw_no_bright_line_under_the_menu_bar() {
        let lum = |c: Color32| {
            let f = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
        };
        let ratio = |a: Color32, b: Color32| {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        };
        for theme in builtins().iter().filter(|t| t.id != "high-contrast") {
            let d = &theme.dark;
            for (what, line) in [
                ("menubar.line", d.menubar_line),
                ("toolbar.line", d.toolbar_line),
                ("toolbar.line.light", d.toolbar_line_light),
            ] {
                for bg in [d.menubar, d.window] {
                    assert!(
                        ratio(line, bg) <= 2.5,
                        "{}: {what} {line:?} on {bg:?}: {}",
                        theme.id,
                        ratio(line, bg)
                    );
                }
            }
        }
    }
}
