// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::ops::Range;
#[derive(Default, Clone)]
pub struct Edit {
    pub text: String,
    pub secret: bool,
    pub limit: Option<usize>,
    pub hint: Option<&'static str>,
    pub multiline: Option<(Point<Pixels>, f32)>,
    pub focus: Option<FocusHandle>,
    selection: Range<usize>,
    marked: Option<Range<usize>>,
}
impl Edit {
    pub fn init(&mut self, cx: &App, value: String) {
        let end = value.encode_utf16().count();
        *self = Self {
            text: value,
            secret: false,
            limit: None,
            hint: None,
            multiline: None,
            focus: Some(cx.focus_handle()),
            selection: end..end,
            marked: None,
        }
    }
    fn bytes(&self, range: Range<usize>) -> Range<usize> {
        let pos = |target| {
            let mut u = 0;
            for (i, c) in self.text.char_indices() {
                if u >= target {
                    return i;
                }
                u += c.len_utf16()
            }
            self.text.len()
        };
        let start = pos(range.start);
        start..pos(range.end).max(start)
    }
    fn clipboard_selection(&mut self, cut: bool) -> Option<String> {
        if self.secret || self.selection.is_empty() || self.marked.is_some() {
            return None;
        }
        let bytes = self.bytes(self.selection.clone());
        if bytes.is_empty() {
            return None;
        }
        let text = self.text[bytes].to_owned();
        if cut {
            self.replace(None, "");
        }
        Some(text)
    }
    fn mark_text(&mut self, r: Option<Range<usize>>, v: &str, selection: Option<Range<usize>>) {
        let mark = self.replace(r, v);
        if let Some(sel) = selection {
            // A Windows IME may report a UTF-16 cursor between surrogate halves.
            let offset = |n| mark.start.saturating_add(n).min(mark.end);
            let span = self.bytes(offset(sel.start)..offset(sel.end));
            let units = |i| self.text[..i].encode_utf16().count();
            self.selection = units(span.start)..units(span.end);
        }
        self.marked = (!mark.is_empty()).then_some(mark);
    }
    fn replace(&mut self, range: Option<Range<usize>>, value: &str) -> Range<usize> {
        let r = range
            .or(self.marked.take())
            .unwrap_or(self.selection.clone());
        let b = self.bytes(r);
        let first = self.text[..b.start].encode_utf16().count();
        let mut clean = if self.multiline.is_some() {
            value.replace("\r\n","\n").replace('\r',"\n")
        } else {
            value.replace(['\n', '\r'], "")
        };
        if let Some(limit) = self.limit {
            let retained = self.text.chars().count() - self.text[b.clone()].chars().count();
            clean = clean.chars().take(limit.saturating_sub(retained)).collect();
        }
        let end = first + clean.encode_utf16().count();
        self.text.replace_range(b, &clean);
        self.selection = end..end;
        first..end
    }
}
impl Ui {
    pub fn field(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        hint: &'static str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let focus = self.edit.focus.clone().unwrap();
        let input = cx.entity();
        let on = self.edit.selection.start != self.edit.selection.end;
        let value = if self.edit.text.is_empty() {
            hint.to_owned()
        } else {
            self.edit.text.clone()
        };
        let placeholder = self.edit.text.is_empty();
        let f = focus.clone();
        panel(x, y, w, h, 7., if self.page == History { BG } else { CARD })
            .border_color(rgb(0xcecece))
            .id("edit")
            .track_focus(&focus)
            .cursor_text()
            .focus(|s| s.border_color(rgb(TEAL)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, _, win, cx| {
                    win.focus(&f);
                    let end = s.edit.text.encode_utf16().count();
                    s.edit.selection = 0..end;
                    cx.notify()
                }),
            )
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, win, cx| {
                let edit = &mut s.edit;
                let key = e.keystroke.key.as_str();
                let end = edit.text.encode_utf16().count();
                let selected = edit.bytes(edit.selection.clone());
                match (e.keystroke.modifiers.control, key) {
                    (true, "a") => edit.selection = 0..end,
                    (true, "v") => {
                        if let Some(v) = cx.read_from_clipboard().and_then(|c| c.text()) {
                            edit.replace(None, &v);
                        }
                    }
                    (true, "c" | "x") => {
                        if let Some(value) = edit.clipboard_selection(key == "x") {
                            cx.write_to_clipboard(ClipboardItem::new_string(value));
                        }
                    }
                    (_, "escape" | "enter") => {
                        win.blur();
                    }
                    (_, "backspace" | "delete") => {
                        if selected.is_empty() {
                            if key == "delete" {
                                edit.selection.end = (edit.selection.end + 1).min(end)
                            } else if let Some(c) = edit.text[..selected.start].chars().next_back()
                            {
                                edit.selection.start -= c.len_utf16()
                            }
                        }
                        edit.replace(None, "");
                    }
                    (_, "left" | "right" | "home" | "end") => {
                        let p = match key {
                            "home" => 0,
                            "end" => end,
                            "left" => edit.selection.start.saturating_sub(
                                edit.text[..selected.start]
                                    .chars()
                                    .next_back()
                                    .map_or(0, char::len_utf16),
                            ),
                            _ => {
                                edit.selection.end
                                    + edit.text[selected.end..]
                                        .chars()
                                        .next()
                                        .map_or(0, char::len_utf16)
                            }
                        };
                        edit.selection = p..p;
                    }
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                at(12., 0., w - 22., h - 2.)
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        label(
                            value,
                            if self.page == History { 12. } else { 13. },
                            if placeholder { SUB } else { INK },
                        )
                        .when(on, |s| s.bg(rgb(TINT))),
                    ),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, win, cx| {
                        win.handle_input(&focus, ElementInputHandler::new(bounds, input), cx)
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}
impl EntityInputHandler for Ui {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let b = self.edit.bytes(r);
        let v = &self.edit.text;
        *actual = Some(v[..b.start].encode_utf16().count()..v[..b.end].encode_utf16().count());
        Some(v[b].to_owned())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.edit.selection.clone(),
            reversed: false,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.edit.marked.clone()
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.edit.marked = None
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        v: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit.replace(r, v);
        cx.notify()
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        v: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit.mark_text(r, v, selection);
        cx.notify()
    }
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        b: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(b)
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.edit.selection.end)
    }
}

impl Edit {
    pub fn make(cx: &mut App, value: String, secret: bool) -> Entity<Edit> {
        cx.new(|cx| {
            let mut edit = Self::default();
            edit.init(cx, value);
            edit.secret = secret;
            edit
        })
    }
    pub fn reset(&mut self, value: String) {
        self.selection = 0..self.text.encode_utf16().count();
        self.marked = None;
        self.replace(None, &value);
    }
}

// Wrapping is opt-in. Keep byte ranges for display; the Windows IME and selection
// use UTF-16 offsets. The same layout is used for editing and hit testing.
impl Edit {
    fn wrapped_rows(&self, cx: &App, width: f32) -> Vec<Range<usize>> {
        let mut rows = Vec::new();
        let mut start = 0;
        let mut x = 0.;
        for (i, ch) in self.text.char_indices() {
            if ch == '\n' {
                rows.push(start..i);
                start = i+1;
                x = 0.;
                continue;
            }
            let w = pages::measure_text(cx, &self.text[i..i+ch.len_utf8()], 13., FontWeight::NORMAL);
            if x+w > width && i>start {
                rows.push(start..i);
                start = i;
                x = 0.;
            }
            x += w;
        }
        rows.push(start..self.text.len());
        rows
    }

    fn row_hit(&self, row: &Range<usize>, x: f32, cx: &App) -> usize {
        let mut pos = row.start;
        let mut width = 0.;
        for ch in self.text[row.clone()].chars() {
            let next = pos+ch.len_utf8();
            let advance = pages::measure_text(cx, &self.text[pos..next],13.,FontWeight::NORMAL);
            if width+advance/2. > x { break; }
            pos = next;
            width += advance;
        }
        self.text[..pos].encode_utf16().count()
    }
}

impl Render for Edit {
    fn render(&mut self, win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.focus.clone().unwrap();
        let active = focus.is_focused(win);
        let input = cx.entity();
        let display = if self.secret {
            "●".repeat(self.text.chars().count())
        } else {
            self.text.clone()
        };
        let f = focus.clone();
        let selection = self.bytes(self.selection.clone());
        let offset = |i| {
            if self.secret {
                self.text[..i].chars().count() * "●".len()
            } else {
                i
            }
        };
        let (left, right) = (offset(selection.start), offset(selection.end));
        let rows = self.multiline.map(|(_, width)| self.wrapped_rows(cx,width));
        let caret = rows.as_ref().and_then(|r|r.iter().rposition(|line|line.start<=right)).unwrap_or(0);
        let first = caret.saturating_sub(5);
        let hit = rows.clone();
        let base = div()
            .font_family(ui_face())
            .id("entry")
            .size_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .px(px(12.))
            .border_1()
            .border_color(rgb(if active { TEAL } else { 0xcecece }))
            .bg(rgb(BG))
            .shape(Part::Input, 7.)
            .track_focus(&focus)
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &MouseDownEvent, w, cx| {
                    w.focus(&f);
                    if let (Some((origin,_)), Some(lines)) = (s.multiline, &hit) {
                        let y = f32::from(e.position.y-origin.y)-7.;
                        let i = (first+(y.max(0.)/18.) as usize).min(lines.len()-1);
                        let byte_offset = s.row_hit(&lines[i], f32::from(e.position.x-origin.x)-12.,cx);
                        s.selection = byte_offset..byte_offset;
                    } else if !active {
                        s.selection = 0..s.text.encode_utf16().count()
                    }
                    cx.notify()
                }),
            )
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _win, cx| {
                let edit = s;
                let key = e.keystroke.key.as_str();
                // During IME composition these keys belong to the input method.
                // Editing here would also mutate the marked text before the
                // platform sends its replacement or commit.
                if edit.marked.is_some()
                    && matches!(key, "backspace" | "delete" | "left" | "right" | "home" | "end" | "enter" | "escape")
                {
                    return;
                }
                let end = edit.text.encode_utf16().count();
                let selected = edit.bytes(edit.selection.clone());
                match (e.keystroke.modifiers.control, key) {
                    (_, "enter") if edit.multiline.is_some() => { edit.replace(None, "\n"); }
                    (_, "up" | "down") if edit.multiline.is_some() && edit.marked.is_none() => {
                        let lines = edit.wrapped_rows(cx,edit.multiline.unwrap().1);
                        let i = lines.iter().rposition(|line|line.start<=selected.end).unwrap_or(0);
                        let j = if key=="up" { i.saturating_sub(1) } else { (i+1).min(lines.len()-1) };
                        let x = pages::measure_text(cx,&edit.text[lines[i].start..selected.end],13.,FontWeight::NORMAL);
                        let p = edit.row_hit(&lines[j],x,cx);
                        edit.selection = p..p;
                    }
                    (true, "a") => edit.selection = 0..end,
                    (true, "v") => {
                        if let Some(v) = cx.read_from_clipboard().and_then(|c| c.text()) {
                            edit.replace(None, &v);
                        }
                    }
                    (true, "c" | "x") => {
                        if let Some(value) = edit.clipboard_selection(key == "x") {
                            cx.write_to_clipboard(ClipboardItem::new_string(value));
                        }
                    }
                    (_, "backspace" | "delete") => {
                        if selected.is_empty() {
                            if key == "delete" {
                                edit.selection.end = (edit.selection.end + 1).min(end)
                            } else if let Some(c) = edit.text[..selected.start].chars().next_back()
                            {
                                edit.selection.start -= c.len_utf16()
                            }
                        }
                        edit.replace(None, "");
                    }
                    (_, "left" | "right" | "home" | "end") => {
                        let p = match key {
                            "home" => 0,
                            "end" => end,
                            "left" => edit.selection.start.saturating_sub(
                                edit.text[..selected.start]
                                    .chars()
                                    .next_back()
                                    .map_or(0, char::len_utf16),
                            ),
                            _ => {
                                edit.selection.end
                                    + edit.text[selected.end..]
                                        .chars()
                                        .next()
                                        .map_or(0, char::len_utf16)
                            }
                        };
                        edit.selection = p..p;
                    }
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }))
            ;
        let result = if let Some(lines) = rows {
            let mut block = div().relative().size_full();
            for (i,line) in lines.iter().enumerate().skip(first).take(6) {
                let a = left.clamp(line.start,line.end);
                let b = right.clamp(line.start,line.end);
                let mut row = at(0.,7.+18.*(i-first) as f32,456.,18.).flex().items_center();
                if line.start<a {row = row.child(label(display[line.start..a].to_owned(),13.,INK));}
                if a<b {row=row.child(label(display[a..b].to_owned(),13.,INK).when(active,|d|d.bg(rgb(TINT))));}
                if active && left==right && i==caret {row=row.child(div().w(px(1.)).h(px(16.)).bg(rgb(INK)));}
                if b<line.end {row=row.child(label(display[b..line.end].to_owned(),13.,INK));}
                if display.is_empty() {row=row.child(label(self.hint.unwrap_or(""),13.,SUB));}
                block=block.child(row);
            }
            base.child(block)
        } else {
            base.when(display.is_empty() && self.hint.is_some() && !active, |d|d.child(label(self.hint.unwrap_or(""),13.,SUB)))
            .child(label(display[..left].to_owned(), 13., INK).flex_none())
            .when(left != right, |d| {
                d.child(
                    label(display[left..right].to_owned(), 13., INK)
                        .when(active, |s| s.bg(rgb(TINT))),
                )
            })
            .when(active && left == right, |d| {
                d.child(div().flex_none().w(px(1.)).h(px(17.)).bg(rgb(INK)))
            })
            .child(label(display[right..].to_owned(), 13., INK).flex_none())
        };
        result
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, win, cx| {
                        win.handle_input(&focus, ElementInputHandler::new(bounds, input), cx)
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}
impl EntityInputHandler for Edit {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let b = self.bytes(r);
        let v = &self.text;
        *actual = Some(v[..b.start].encode_utf16().count()..v[..b.end].encode_utf16().count());
        if self.secret {
            None
        } else {
            Some(v[b].to_owned())
        }
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.selection.clone(),
            reversed: false,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone()
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        v: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(r, v);
        cx.notify()
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        v: &str,
        selection: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mark_text(r, v, selection);
        cx.notify()
    }
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        b: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(b)
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.selection.end)
    }
}

#[cfg(test)]
mod editing_tests {
    use super::Edit;

    #[test]
    fn cut_unicode_selection_preserves_unselected_text_and_clipboard_privacy() {
        let mut edit = Edit::default();
        edit.reset("前🐱后".into());
        assert_eq!(edit.clipboard_selection(false), None);
        edit.selection = 1..3;
        edit.secret = true;
        assert_eq!(edit.clipboard_selection(true), None);
        assert_eq!(edit.clipboard_selection(false), None);
        assert_eq!(edit.text, "前🐱后");
        edit.secret = false;
        assert_eq!(edit.clipboard_selection(true).as_deref(), Some("🐱"));
        assert_eq!(edit.text, "前后");
        assert_eq!(edit.selection, 1..1);
    }

    #[test]
    fn composition_cursor_cannot_split_a_surrogate_pair() {
        let mut edit = Edit::default();
        edit.mark_text(None, "🐱", Some(1..1));
        assert_eq!(edit.selection, 2..2);
        edit.mark_text(None, "猫", Some(usize::MAX..usize::MAX));
        assert_eq!(edit.selection, 1..1);
        assert_eq!(edit.text, "猫");
    }
}

#[cfg(test)]
mod feedback_text_tests {
    use super::Edit;
    use gpui::{point, px};
    #[test]
    fn only_multiline_preserves_breaks_and_counts_unicode_characters() {
        let mut single = Edit::default();
        single.reset("a\r\nb".into());
        assert_eq!(single.text, "ab");
        let mut desc = Edit::default();
        desc.multiline = Some((point(px(20.),px(80.)),452.));
        desc.limit = Some(200);
        desc.reset(format!("试\r\n{}", "🐱".repeat(220)));
        assert!(desc.text.starts_with("试\n"));
        assert_eq!(desc.text.chars().count(),200);
        desc.replace(Some(0..2), "好");
        assert_eq!(desc.text.chars().count(),199);
    }
}
