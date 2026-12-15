//! The Today's care widget, the shortcuts and the Quick Settings tile (handover §6.1), drawn by plenty-shell from
//! Plants' layouts with what these say.
//!
//! - **Today's care** (`CareWidget`, layout `pl_widget_care`): "Today's care", the home ("Home · 3 to do"), then a
//!   row per task: the plant, the task and lateness, and a done button (logs it, moves the schedule on, syncs soon).
//!   Tap a row: that plant. Tap the title: Today. Empty: "All done for today" and "Next: Basil, Thursday". Snoozed
//!   and rain-skipped tasks don't show. It follows the home on Today, the app's colours and Widget style.
//! - **Shortcuts**: Identify, Diagnose, Today's care (`identify`, `diagnose`, `today`).
//! - **The tile**: "Identify a plant", opening Identify.

use plants::library::Library;
use plants::model::Task;
use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{WidgetRow, WidgetView};

use crate::keep::{Kept, Problem};
use crate::phone::Phone;
use crate::views;

/// The widget's class (new in 0.21.0).
pub const CLASS: &str = "org.plentysoftware.plants.CareWidget";
/// The tile's class.
pub const TILE: &str = "org.plentysoftware.plants.IdentifyTile";
/// Identify (shortcut, tile).
pub const IDENTIFY: &str = "identify";
/// Diagnose (shortcut).
pub const DIAGNOSE: &str = "diagnose";
/// Today (shortcut, the widget's title, the reminder).
pub const TODAY: &str = "today";
/// A plant opened from a row: `plant:<id>`.
pub const PLANT: &str = "plant:";
/// A done button: `done:<plant id>:<task>`.
pub const DONE: &str = "done:";

fn argb(c: u32) -> u32 {
    0xFF00_0000 | (c & 0xFF_FFFF)
}

/// The widget now.
pub fn widget(k: &Kept, phone: &dyn Phone, lib: &Library) -> WidgetView {
    let c = &k.state.shared.choices;
    let bar = c.bar.unwrap_or(crate::BAR);
    let accent = c.accent.unwrap_or(crate::ACCENT);
    let (back, head, ink, quiet) = match c.widget_style {
        1 => (
            argb(0xFFFFFF),
            argb(0xFFFFFF),
            argb(0x1C1B1F),
            argb(0x5F5B66),
        ),
        2 => (
            argb(0x1E1E1E),
            argb(0x1E1E1E),
            argb(0xFFFFFF),
            argb(0xB8B8B8),
        ),
        _ => (argb(0x141414), argb(bar), argb(0xFFFFFF), argb(0xB8B8B8)),
    };
    let head_ink = if c.widget_style == 1 {
        argb(0x1C1B1F)
    } else {
        argb(0xFFFFFF)
    };
    let v = WidgetView::new("pl_widget_care")
        .background("w_root", back)
        .background("w_head", head)
        .text("w_title", "Today's care")
        .text_colour("w_title", head_ink)
        .text_colour("w_line", head_ink)
        .open("w_head", TODAY);
    if !k.state.welcomed && k.plants.is_empty() {
        return v
            .text("w_line", "Open Plants to start")
            .text("w_empty", "")
            .empty("w_list", "w_empty")
            .rows("w_list", "pl_widget_row", Vec::new());
    }
    let today = views::today_view(k, phone, lib, "");
    let home = views::shown_home(k).map_or_else(|| "All homes".to_string(), |h| h.name.clone());
    let n = today.cards.len();
    let line = if n == 0 {
        home
    } else {
        format!("{home} · {n} to do")
    };
    let rows: Vec<WidgetRow> = today
        .cards
        .iter()
        .map(|t| {
            let task_line = t
                .line
                .split(" · ")
                .filter(|p| *p == t.task.name() || p.ends_with("late"))
                .collect::<Vec<_>>()
                .join(" · ");
            WidgetRow::new()
                .text("row_title", &t.title)
                .text_colour("row_title", ink)
                .text("row_line", &task_line)
                .text_colour("row_line", if t.late { argb(accent) } else { quiet })
                .image("row_done", "pl_widget_done")
                .tint("row_done", argb(accent))
                .spoken("row_done", &format!("Done: {} {}", t.task.name(), t.title))
                .tap("row_done", &format!("{DONE}{}:{}", t.plant, t.task.key()))
                .open("row_words", &format!("{PLANT}{}", t.plant))
        })
        .collect();
    let empty = if today.next.is_empty() {
        "All done for today".to_string()
    } else {
        format!("All done for today\n{}", today.next)
    };
    v.text("w_line", &line)
        .text("w_empty", &empty)
        .text_colour("w_empty", quiet)
        .empty("w_list", "w_empty")
        .rows("w_list", "pl_widget_row", rows)
}

/// A key tapped on the widget (`done:<plant>:<task>`): done, as Today's tick. Whether anything changed.
pub fn tapped(k: &mut Kept, phone: &dyn Phone, key: &str, by: &str) -> Result<bool, Problem> {
    let Some(rest) = key.strip_prefix(DONE) else {
        return Ok(false);
    };
    let Some((plant, task)) = rest.rsplit_once(':') else {
        return Ok(false);
    };
    let Some(t) = Task::of(task) else {
        return Ok(false);
    };
    crate::act::done(k, phone, plant, t, by)
}

/// The icon's shortcuts: Identify, Diagnose, Today's care.
pub fn shortcuts() -> Vec<Shortcut> {
    [
        (IDENTIFY, "Identify"),
        (DIAGNOSE, "Diagnose"),
        (TODAY, "Today's care"),
    ]
    .iter()
    .map(|(id, words)| {
        Shortcut::new(id, words, id).icon(ShortcutIcon::Drawable(format!("pl_sc_{id}")))
    })
    .collect()
}

/// Draws the widget again and sets the shortcuts.
pub fn changed(phone: &dyn Phone) {
    phone.widgets_changed();
    phone.set_shortcuts(&shortcuts());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::act;
    use crate::fake::Fake;

    #[test]
    fn rows_with_done_buttons() {
        let t = tempfile::tempdir().unwrap();
        let f = Fake::new(t.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        let lib = Library::built_in();
        let enc = widget(&k, &f, &lib).encode().join("\n");
        assert!(enc.contains("Open Plants to start"));
        let h = act::add_home(&mut k, &f, "Home").unwrap();
        let p = act::add_plant(
            &mut k,
            &f,
            &lib,
            act::NewPlant {
                name: "Basil".into(),
                home: h,
                ..Default::default()
            },
            "",
        )
        .unwrap();
        act::set_every(&mut k, &f, &p, Task::Water, 2).unwrap();
        let mut pl = k.plant(&p).unwrap().clone();
        pl.created = f.now() - 3 * 86_400_000;
        k.save_plant(pl, f.now()).unwrap();
        let enc = widget(&k, &f, &lib).encode().join("\n");
        assert!(enc.contains("Home · 1 to do"));
        assert!(enc.contains(&format!("done:{p}:water")));
        assert!(tapped(&mut k, &f, &format!("done:{p}:water"), "").unwrap());
        let enc = widget(&k, &f, &lib).encode().join("\n");
        assert!(enc.contains("All done for today"));
        assert_eq!(shortcuts().len(), 3);
    }
}
