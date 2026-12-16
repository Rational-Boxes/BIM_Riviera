// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! The suggestions banner (`SUGGESTIONS_UI.md`): a strip under the views that shows what the
//! model has to review — a fit to accept, a copy overrunning its space — without interrupting
//! modelling. One item shows as a line with Review and Dismiss; several as a row of compact
//! items, most severe on the left, each with its own Review and dismiss, those that do not fit
//! folded into "+N more". Every item is coloured by severity and also says its severity in words.
//! Review selects the elements affected and offers the remedies with their predicted effects;
//! applying one is one undo step. Dismissing hides the item until it has something new to say
//! (`suggestions.dismiss`). The banner follows the model: it is rebuilt when the model changes.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};
use wxdragon::prelude::*;

use super::{Gui, error, with};

/// Items shown side by side at most; the rest are under "+N more".
const SLOTS: usize = 6;
/// Width an item needs in the row (pixels), to decide how many fit.
const SLOT_WIDTH: i32 = 280;

struct Slot {
    panel: Panel,
    text: StaticText,
    review: Button,
    dismiss: Button,
}

pub(crate) struct Bar {
    panel: Panel,
    slots: Vec<Slot>,
    more: Button,
    /// The items now, as `suggestions.list` gave them.
    items: Vec<Value>,
    /// The model version the items are for.
    seen: Option<(u64, riviera_core::ModelVersion)>,
    /// The window width they were laid out for.
    width: i32,
    /// The count last shown in the status bar.
    counted: usize,
}

/// The background for a severity, and whether its text should be light.
fn colour(severity: &str) -> (Colour, bool) {
    match severity {
        "model_error" => (Colour::new(176, 32, 32, 255), true),
        "code_violation" => (Colour::new(204, 85, 0, 255), true),
        "underflow" => (Colour::new(110, 60, 160, 255), true),
        "fit_warning" => (Colour::new(240, 190, 40, 255), false),
        _ => (Colour::new(60, 120, 190, 255), true),
    }
}

fn severity_label(severity: &str) -> &'static str {
    match severity {
        "model_error" => "Model error",
        "code_violation" => "Code violation",
        "underflow" => "Underflow",
        "fit_warning" => "Fit warning",
        _ => "Advisory",
    }
}

fn severity_mark(severity: &str) -> &'static str {
    match severity {
        "model_error" => "⛔",
        "code_violation" => "⚠",
        "underflow" => "▼",
        "fit_warning" => "↔",
        _ => "ℹ",
    }
}

impl Gui {
    /// Builds the banner (hidden until there is something to review) as a pane under the views.
    pub(crate) fn build_suggestions_bar(gui: &Rc<RefCell<Gui>>) {
        let (frame, aui) = {
            let g = gui.borrow();
            (g.frame, g.aui)
        };
        let panel = Panel::builder(&frame).build();
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let mut slots = Vec::new();
        for k in 0..SLOTS {
            let p = Panel::builder(&panel).build();
            let text = StaticText::builder(&p).with_label("").build();
            // Each item takes an equal share of the row; its title is shortened to fit.
            text.set_min_size(Size::new(20, -1));
            let review = Button::builder(&p).with_label("Review").build();
            review.set_tooltip("See the evidence and the remedies, the elements affected selected");
            let dismiss = Button::builder(&p).with_label("Dismiss").build();
            dismiss.set_tooltip("Hide this until it has something new to say");
            let s = BoxSizer::builder(Orientation::Horizontal).build();
            s.add(&text, 1, SizerFlag::AlignCenterVertical | SizerFlag::Left | SizerFlag::Right, 6);
            s.add(&review, 0, SizerFlag::AlignCenterVertical | SizerFlag::All, 2);
            s.add(&dismiss, 0, SizerFlag::AlignCenterVertical | SizerFlag::All, 2);
            p.set_sizer(s, true);
            row.add(&p, 1, SizerFlag::Expand | SizerFlag::All, 2);
            {
                let g = gui.clone();
                review.on_click(move |_| with(&g, |g| g.review_suggestion(k)));
            }
            {
                let g = gui.clone();
                dismiss.on_click(move |_| with(&g, |g| g.dismiss_suggestion(k)));
            }
            p.show(false);
            slots.push(Slot { panel: p, text, review, dismiss });
        }
        let more = Button::builder(&panel).with_label("+0 more").build();
        more.set_tooltip("Every suggestion to review, most severe first");
        more.show(false);
        row.add(&more, 0, SizerFlag::AlignCenterVertical | SizerFlag::All, 2);
        {
            let g = gui.clone();
            more.on_click(move |_| with(&g, Gui::suggestions_list_all));
        }
        panel.set_sizer(row, true);
        aui.add_pane_with_info(
            &panel,
            AuiPaneInfo::new()
                .with_name("suggestions")
                .bottom()
                .layer(0)
                .caption_visible(false)
                .pane_border(false)
                .floatable(false)
                .dockable(false)
                .movable(false)
                .resizable(false)
                .min_size(-1, 34)
                .best_size(-1, 34),
        );
        aui.set_pane_shown("suggestions", false);
        aui.update();
        gui.borrow_mut().suggestions = Some(Bar { panel, slots, more, items: Vec::new(), seen: None, width: 0, counted: 0 });
    }

    /// Rebuilds the banner when the active model has changed (from the idle handler).
    pub(crate) fn suggestions_idle(&mut self) {
        let now = self.doc.and_then(|d| self.app.document(d).map(|x| (d, x.doc.version())));
        let Some(bar) = &self.suggestions else { return };
        if bar.seen == now {
            // Laid out again when the window is resized (titles are shortened to fit).
            let width = bar.panel.get_client_size().width;
            if bar.width != width && !bar.items.is_empty() {
                self.layout_suggestions();
            }
            return;
        }
        let items: Vec<Value> = if now.is_some() {
            self.app.execute("suggestions.list", Value::Null, &super::user()).ok().and_then(|o| o.result.as_array().cloned()).unwrap_or_default()
        } else {
            Vec::new()
        };
        let bar = self.suggestions.as_mut().expect("built");
        bar.seen = now;
        bar.items = items;
        self.layout_suggestions();
    }

    fn layout_suggestions(&mut self) {
        let aui = self.aui;
        let Some(bar) = &self.suggestions else { return };
        let n = bar.items.len();
        // The banner spans the views, not the whole window; before it is first shown, the views'
        // width is near the window's less the side panes.
        let raw = bar.panel.get_client_size().width;
        let width = if raw > 50 { raw } else { self.frame.get_client_size().width * 3 / 5 }.max(SLOT_WIDTH);
        let fits = ((width / SLOT_WIDTH) as usize).clamp(1, SLOTS);
        let shown = if n <= fits { n } else { fits.saturating_sub(1).max(1) };
        // About 7 px a character, less the buttons (Review and Dismiss, or ×).
        let buttons = if n == 1 { 175 } else { 120 };
        let share = (width - if n > shown { 90 } else { 0 }) / shown.max(1) as i32;
        let chars = ((share - buttons) / 7).max(12) as usize;
        for (k, slot) in bar.slots.iter().enumerate() {
            let Some(item) = bar.items.get(k).filter(|_| k < shown) else {
                slot.panel.show(false);
                continue;
            };
            let severity = item["severity"].as_str().unwrap_or("");
            let (bg, light) = colour(severity);
            slot.panel.set_background_color(bg);
            slot.text.set_foreground_color(if light { Colour::new(255, 255, 255, 255) } else { Colour::new(20, 20, 20, 255) });
            let title = item["title"].as_str().unwrap_or("");
            let text = format!("{} {}: {}", severity_mark(severity), severity_label(severity), title);
            let text = if text.chars().count() > chars { format!("{}…", text.chars().take(chars - 1).collect::<String>()) } else { text };
            slot.text.set_label(&text);
            slot.text.set_tooltip(&format!("{}: {}\n\n{}", severity_label(severity), title, item["detail"].as_str().unwrap_or("")));
            slot.dismiss.set_label(if n == 1 { "Dismiss" } else { "×" });
            slot.dismiss.set_min_size(Size::new(if n == 1 { 80 } else { 46 }, -1));
            slot.review.set_label("Review");
            slot.panel.show(true);
        }
        let rest = n - shown;
        bar.more.set_label(&format!("+{rest} more"));
        bar.more.show(rest > 0);
        let bar = self.suggestions.as_mut().expect("built");
        bar.width = raw;
        let bar = self.suggestions.as_ref().expect("built");
        bar.panel.layout();
        let visible = n > 0;
        if aui.is_pane_shown("suggestions") != visible {
            aui.set_pane_shown("suggestions", visible);
            aui.update();
        }
        // The count goes to the status bar when it changes, not on every layout (a tool's own
        // message is left alone).
        let counted = self.suggestions.as_ref().map_or(0, |b| b.counted);
        if visible && n != counted {
            let count = if n == 1 { "1 suggestion".to_owned() } else { format!("{n} suggestions") };
            self.frame.set_status_text(&format!("{count} to review"), 0);
        }
        if let Some(b) = self.suggestions.as_mut() {
            b.counted = n;
        }
    }

    /// Review: the evidence, the elements selected, and a remedy to apply (or Later).
    fn review_suggestion(&mut self, k: usize) {
        let Some(item) = self.suggestions.as_ref().and_then(|b| b.items.get(k).cloned()) else { return };
        self.review_item(&item);
    }

    fn review_item(&mut self, item: &Value) {
        let frame = self.frame;
        let ids: Vec<Value> = item["element_ids"].as_array().cloned().unwrap_or_default();
        if !ids.is_empty() {
            let _ = self.run("selection.set", json!({ "ids": ids }));
            self.selection_changed();
        }
        let remedies: Vec<Value> = item["remedies"].as_array().cloned().unwrap_or_default();
        let severity = item["severity"].as_str().unwrap_or("");
        let message = format!("{} {}: {}\n\n{}", severity_mark(severity), severity_label(severity), item["title"].as_str().unwrap_or(""), item["detail"].as_str().unwrap_or(""));
        if remedies.is_empty() {
            MessageDialog::builder(&frame, &message, "Review").with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation).build().show_modal();
            return;
        }
        let labels: Vec<String> = remedies.iter().map(|r| format!("{} — {}", r["label"].as_str().unwrap_or(""), r["effect"].as_str().unwrap_or(""))).collect();
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let dialog = SingleChoiceDialog::builder(&frame, &format!("{message}\n\nApply (Cancel leaves it for later):"), "Review", &refs).build();
        if dialog.show_modal() != ID_OK {
            return;
        }
        let Some(r) = usize::try_from(dialog.get_selection()).ok().and_then(|i| remedies.get(i)) else { return };
        match self.run("suggestions.apply", json!({ "id": item["id"], "remedy": r["id"] })) {
            Ok(v) => {
                self.properties_stale = true;
                self.refresh_scene(&frame);
                frame.set_status_text(&format!("Applied: {}", v["done"].as_str().unwrap_or("")), 0);
            }
            Err(e) => error(&frame, &format!("The suggestion was not applied:\n{e}")),
        }
        self.suggestions_idle();
    }

    fn dismiss_suggestion(&mut self, k: usize) {
        let Some(id) = self.suggestions.as_ref().and_then(|b| b.items.get(k)).map(|i| i["id"].clone()) else { return };
        if let Err(e) = self.run("suggestions.dismiss", json!({ "id": id })) {
            error(&self.frame, &format!("The suggestion was not dismissed:\n{e}"));
        }
        self.suggestions_idle();
    }

    /// "+N more", and View › Suggestions: every item, most severe first, to review.
    pub(crate) fn suggestions_list_all(&mut self) {
        let frame = self.frame;
        let items = self.app.execute("suggestions.list", json!({ "include_dismissed": true }), &super::user()).ok().and_then(|o| o.result.as_array().cloned()).unwrap_or_default();
        if items.is_empty() {
            frame.set_status_text("Nothing to review", 0);
            return;
        }
        let labels: Vec<String> = items
            .iter()
            .map(|i| {
                let s = i["severity"].as_str().unwrap_or("");
                format!("{} {}: {}{}", severity_mark(s), severity_label(s), i["title"].as_str().unwrap_or(""), if i["dismissed"] == true { " (dismissed)" } else { "" })
            })
            .collect();
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        let dialog = SingleChoiceDialog::builder(&frame, "Suggestions to review, most severe first:", "Suggestions", &refs).build();
        if dialog.show_modal() != ID_OK {
            return;
        }
        if let Some(item) = usize::try_from(dialog.get_selection()).ok().and_then(|i| items.get(i)).cloned() {
            self.review_item(&item);
        }
    }
}
