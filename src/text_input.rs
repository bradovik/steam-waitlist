use gpui::{
    canvas, fill, point, prelude::*, px, rgb, rgba, size, Bounds, ClipboardItem, FocusHandle,
    KeyDownEvent, MouseDownEvent, MouseMoveEvent, Pixels, Point, ShapedLine, SharedString,
    TextRun, Window,
};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

/// Strips newlines, tabs, and control characters so any pasted or typed text stays single-line.
pub fn sanitize_single_line(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c == '\r' || c == '\n' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !c.is_control())
        .take(128)
        .collect()
}

/// Full-featured single-line GPUI text input state with:
/// - Pixel-accurate mouse click caret placement
/// - Click-and-drag range selection
/// - Double-click word selection & triple-click select all
/// - Shift+Arrows / Shift+Home / Shift+End selection
/// - Cmd/Ctrl + A / C / X / V on exact selected ranges
pub struct TextInputState {
    pub value: String,
    pub selected_range: Range<usize>,
    pub selection_reversed: bool,
    pub is_selecting: bool,
    pub focus: FocusHandle,
    layout_cache: Rc<RefCell<Option<(ShapedLine, Bounds<Pixels>)>>>,
}

impl TextInputState {
    pub fn new(initial: String, focus: FocusHandle) -> Self {
        let len = initial.len();
        Self {
            value: initial,
            selected_range: len..len,
            selection_reversed: false,
            is_selecting: false,
            focus,
            layout_cache: Rc::new(RefCell::new(None)),
        }
    }

    pub fn set_value(&mut self, val: String) {
        let clean = sanitize_single_line(&val);
        let len = clean.len();
        self.value = clean;
        self.selected_range = len..len;
        self.selection_reversed = false;
        self.is_selecting = false;
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.is_selecting = false;
    }

    pub fn has_selection(&self) -> bool {
        !self.selected_range.is_empty()
    }

    pub fn clear_selection(&mut self) {
        let pos = self.cursor_offset();
        self.selected_range = pos..pos;
        self.selection_reversed = false;
    }

    fn clamp_boundary(&self, mut idx: usize) -> usize {
        if idx > self.value.len() {
            idx = self.value.len();
        }
        while idx > 0 && !self.value.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    }

    fn cursor_offset(&self) -> usize {
        let raw = if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        };
        self.clamp_boundary(raw)
    }

    fn prev_char_boundary(&self, offset: usize) -> usize {
        let safe = self.clamp_boundary(offset);
        self.value[..safe]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_char_boundary(&self, offset: usize) -> usize {
        let safe = self.clamp_boundary(offset);
        self.value[safe..]
            .chars()
            .next()
            .map(|c| safe + c.len_utf8())
            .unwrap_or(self.value.len())
    }

    fn move_to(&mut self, offset: usize) {
        let pos = self.clamp_boundary(offset);
        self.selected_range = pos..pos;
        self.selection_reversed = false;
    }

    fn select_to(&mut self, offset: usize) {
        let pos = self.clamp_boundary(offset);
        if self.selection_reversed {
            self.selected_range.start = pos;
        } else {
            self.selected_range.end = pos;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
    }

    fn select_all(&mut self) {
        self.selected_range = 0..self.value.len();
        self.selection_reversed = false;
    }

    fn select_word_at(&mut self, offset: usize) {
        if self.value.is_empty() {
            self.selected_range = 0..0;
            return;
        }
        let pos = self.clamp_boundary(offset);
        let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';

        let mut start = pos;
        for (i, ch) in self.value[..pos].char_indices().rev() {
            if is_word(ch) {
                start = i;
            } else {
                break;
            }
        }

        let mut end = pos;
        for (rel, ch) in self.value[pos..].char_indices() {
            if is_word(ch) {
                end = pos + rel + ch.len_utf8();
            } else {
                break;
            }
        }

        if start == end {
            // Clicked on punctuation/space: select that single character
            end = self.next_char_boundary(start);
        }
        self.selected_range = start..end;
        self.selection_reversed = false;
    }

    fn replace_selection(&mut self, text: &str) {
        let start = self.clamp_boundary(self.selected_range.start);
        let end = self.clamp_boundary(self.selected_range.end);

        // Enforce max 128 chars
        let current_chars = self.value.chars().count();
        let removed_chars = self.value[start..end].chars().count();
        let allowed = 128usize.saturating_sub(current_chars.saturating_sub(removed_chars));
        let clean: String = sanitize_single_line(text).chars().take(allowed).collect();

        self.value.replace_range(start..end, &clean);
        let new_pos = start + clean.len();
        self.selected_range = new_pos..new_pos;
        self.selection_reversed = false;
    }

    fn delete_backward(&mut self) -> bool {
        if !self.selected_range.is_empty() {
            self.replace_selection("");
            return true;
        }
        let cursor = self.cursor_offset();
        if cursor == 0 {
            return false;
        }
        let prev = self.prev_char_boundary(cursor);
        self.selected_range = prev..cursor;
        self.replace_selection("");
        true
    }

    fn delete_forward(&mut self) -> bool {
        if !self.selected_range.is_empty() {
            self.replace_selection("");
            return true;
        }
        let cursor = self.cursor_offset();
        if cursor >= self.value.len() {
            return false;
        }
        let next = self.next_char_boundary(cursor);
        self.selected_range = cursor..next;
        self.replace_selection("");
        true
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.value.is_empty() {
            return 0;
        }
        let cache = self.layout_cache.borrow();
        let Some((ref shaped, bounds)) = *cache else {
            return self.value.len();
        };
        let local_x = (position.x - bounds.left()).max(px(0.0));
        self.clamp_boundary(shaped.closest_index_for_x(local_x))
    }

    pub fn handle_mouse_down(&mut self, event: &MouseDownEvent) {
        self.is_selecting = true;
        let idx = self.index_for_mouse_position(event.position);
        if event.click_count >= 3 {
            self.select_all();
        } else if event.click_count == 2 {
            self.select_word_at(idx);
        } else if event.modifiers.shift {
            self.select_to(idx);
        } else {
            self.move_to(idx);
        }
    }

    pub fn handle_mouse_move(&mut self, event: &MouseMoveEvent) -> bool {
        if !self.is_selecting {
            return false;
        }
        let idx = self.index_for_mouse_position(event.position);
        self.select_to(idx);
        true
    }

    pub fn handle_mouse_up(&mut self) {
        self.is_selecting = false;
    }

    pub fn paste_from_clipboard(&mut self, cx: &mut gpui::App) -> bool {
        let Some(item) = cx.read_from_clipboard() else {
            return false;
        };
        let Some(text) = item.text() else {
            return false;
        };
        let cleaned = sanitize_single_line(&text);
        if cleaned.is_empty() {
            return false;
        }
        self.replace_selection(&cleaned);
        true
    }

    /// Handles keyboard navigation, selection, copy/cut/paste, and typing.
    /// Returns `(text_changed, event_handled)`.
    pub fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut gpui::App) -> (bool, bool) {
        let ks = &event.keystroke;
        let cmd_or_ctrl = ks.modifiers.platform || ks.modifiers.control;
        let shift = ks.modifiers.shift;

        if cmd_or_ctrl {
            match ks.key.as_str() {
                "a" => {
                    self.select_all();
                    return (false, true);
                }
                "c" => {
                    let start = self.clamp_boundary(self.selected_range.start);
                    let end = self.clamp_boundary(self.selected_range.end);
                    let slice = if start < end {
                        &self.value[start..end]
                    } else {
                        &self.value
                    };
                    if !slice.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(slice.to_string()));
                    }
                    return (false, true);
                }
                "x" => {
                    let start = self.clamp_boundary(self.selected_range.start);
                    let end = self.clamp_boundary(self.selected_range.end);
                    if start < end {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.value[start..end].to_string(),
                        ));
                        self.replace_selection("");
                        return (true, true);
                    } else if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.clear();
                        return (true, true);
                    }
                    return (false, true);
                }
                "v" => {
                    let changed = self.paste_from_clipboard(cx);
                    return (changed, true);
                }
                "backspace" => {
                    let changed = !self.value.is_empty();
                    self.clear();
                    return (changed, true);
                }
                "left" => {
                    if shift {
                        self.select_to(0);
                    } else {
                        self.move_to(0);
                    }
                    return (false, true);
                }
                "right" => {
                    let end = self.value.len();
                    if shift {
                        self.select_to(end);
                    } else {
                        self.move_to(end);
                    }
                    return (false, true);
                }
                _ => return (false, false),
            }
        }

        match ks.key.as_str() {
            "backspace" => (self.delete_backward(), true),
            "delete" => (self.delete_forward(), true),
            "left" => {
                if shift {
                    let prev = self.prev_char_boundary(self.cursor_offset());
                    self.select_to(prev);
                } else if !self.selected_range.is_empty() {
                    let start = self.selected_range.start;
                    self.move_to(start);
                } else {
                    let prev = self.prev_char_boundary(self.cursor_offset());
                    self.move_to(prev);
                }
                (false, true)
            }
            "right" => {
                if shift {
                    let next = self.next_char_boundary(self.cursor_offset());
                    self.select_to(next);
                } else if !self.selected_range.is_empty() {
                    let end = self.selected_range.end;
                    self.move_to(end);
                } else {
                    let next = self.next_char_boundary(self.cursor_offset());
                    self.move_to(next);
                }
                (false, true)
            }
            "home" => {
                if shift {
                    self.select_to(0);
                } else {
                    self.move_to(0);
                }
                (false, true)
            }
            "end" => {
                let end = self.value.len();
                if shift {
                    self.select_to(end);
                } else {
                    self.move_to(end);
                }
                (false, true)
            }
            _ => {
                if let Some(ch) = &ks.key_char {
                    let sanitized = sanitize_single_line(ch);
                    if !sanitized.is_empty() {
                        self.replace_selection(&sanitized);
                        return (true, true);
                    }
                }
                (false, false)
            }
        }
    }

    /// Renders the shaped text line, blue selection highlight, and crisp vertical caret
    /// inside a GPU-accelerated `canvas` element that caches glyph positions for mouse hit-testing.
    pub fn render_canvas(&self, placeholder: &'static str, is_focused: bool) -> impl IntoElement {
        let value = self.value.clone();
        let is_empty = value.is_empty();
        let display_text: SharedString = if is_empty {
            placeholder.into()
        } else {
            value.clone().into()
        };
        let sel_start = self.clamp_boundary(self.selected_range.start);
        let sel_end = self.clamp_boundary(self.selected_range.end);
        let cursor = self.cursor_offset();
        let layout_cache = self.layout_cache.clone();

        canvas(
            move |bounds, window: &mut Window, _cx| {
                let style = window.text_style();
                let font_size = px(13.5);
                let color = if is_empty {
                    rgb(0x8f98a0).into()
                } else {
                    rgb(0xffffff).into()
                };
                let run = TextRun {
                    len: display_text.len(),
                    font: style.font(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = window
                    .text_system()
                    .shape_line(display_text.clone(), font_size, &[run], None);
                *layout_cache.borrow_mut() = Some((shaped.clone(), bounds));
                shaped
            },
            move |bounds, shaped, window: &mut Window, cx| {
                let line_height = px(18.0);
                let y_offset = ((bounds.size.height - line_height) / 2.0).max(px(0.0));
                let origin = point(bounds.left(), bounds.top() + y_offset);

                // 1. Paint exact selection rectangle when text is selected
                if !is_empty && sel_start < sel_end {
                    let x1 = shaped.x_for_index(sel_start);
                    let x2 = shaped.x_for_index(sel_end);
                    let sel_bounds = Bounds::from_corners(
                        point(bounds.left() + x1, bounds.top() + y_offset),
                        point(bounds.left() + x2, bounds.top() + y_offset + line_height),
                    );
                    window.paint_quad(fill(sel_bounds, rgba(0x66c0f459)));
                }

                // 2. Paint shaped text line
                let _ = shaped.paint(origin, line_height, window, cx);

                // 3. Paint crisp vertical caret at exact glyph X when focused and no selection
                if is_focused && sel_start == sel_end {
                    let caret_x = if is_empty {
                        px(0.0)
                    } else {
                        shaped.x_for_index(cursor)
                    };
                    let caret_bounds = Bounds::new(
                        point(bounds.left() + caret_x, bounds.top() + y_offset),
                        size(px(1.5), line_height),
                    );
                    window.paint_quad(fill(caret_bounds, rgb(0x66c0f4)));
                }
            },
        )
        .flex_1()
        .h_full()
        .min_w_0()
        .overflow_hidden()
    }
}
