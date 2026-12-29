use super::dashboard;
use super::icons::Icon;
use crate::app::{App, Entry, SelectionMode};
use crate::disc::is_iso;
use crate::i18n::{Msg, t};
use crate::queue::is_video_file;
use crate::utils::format_file_size;
use ratatui::{
    Frame,
    style::{Modifier, Style},
    text::Line,
    widgets::ListItem,
};

pub fn render_explorer(f: &mut Frame, app: &mut App) {
    let palette = app.palette;
    let lang = app.config.language;
    let title = match app.selection_mode {
        SelectionMode::File => Msg::SelectVideoFile,
        SelectionMode::FolderRecursive => Msg::SelectFolderRecursive,
        SelectionMode::Folder | SelectionMode::SettingFolder => Msg::SelectFolder,
        SelectionMode::DiscFolder => Msg::DiscSelectFolder,
    };
    let area = dashboard::page(f, app, title, &explorer_keys(app), 8);

    // The end of the path names the open folder, so shorten it from the start.
    let label = t(lang, Msg::CurrentDirectory);
    let room = usize::from(area.width).saturating_sub(Line::raw(label).width() + 6);
    let path = truncate_path_start(&app.current_dir.to_string_lossy(), room);
    let mut panel = palette.block(true).title(format!(" {label}: {path} "));
    if app.selection_mode == SelectionMode::File && !app.selected_files.is_empty() {
        let count =
            t(lang, Msg::SelectedCount).replace("{n}", &app.selected_files.len().to_string());
        panel = panel.title_bottom(Line::styled(
            format!(" {} {count} ", palette.icon(Icon::Success)),
            palette.heading(),
        ));
    }
    if let Some((text, _)) = &app.explorer_search {
        let text = truncate_path_start(text, usize::from(area.width / 2));
        panel = panel.title_bottom(Line::styled(format!(" /{text}| "), palette.key_hint()));
    }
    let mut state = app.explorer_list_state;
    dashboard::rows(
        f,
        area,
        panel,
        palette.selected(),
        &mut state,
        app.dir_entries.len(),
        |i, width| create_entry_item(app, &app.dir_entries[i], i == app.explorer_index, width),
    );
    app.explorer_list_state = state;
}

/// The actions the current mode and highlighted entry accept.
pub(super) fn explorer_keys(app: &App) -> Vec<(&'static str, Msg)> {
    if app.folder_scan_active() {
        return vec![("Esc", Msg::Cancel), ("q", Msg::Quit)];
    }
    if app.explorer_search.is_some() {
        return vec![
            ("↑↓", Msg::Navigate),
            ("Enter", Msg::Confirm),
            ("Esc", Msg::Cancel),
        ];
    }
    let entry = app.dir_entries.get(app.explorer_index);
    let (enter, space) = match app.selection_mode {
        SelectionMode::File if entry.is_some_and(|entry| !entry.is_dir) => {
            (Msg::Proceed, Some(Msg::Toggle))
        }
        SelectionMode::File => (Msg::OpenFolderAction, None),
        SelectionMode::DiscFolder if entry.is_some_and(|entry| is_iso(&entry.path)) => {
            (Msg::DiscScanThisImage, Some(Msg::DiscScanThisImage))
        }
        SelectionMode::DiscFolder => (Msg::OpenFolderAction, Some(Msg::DiscScanThisFolder)),
        _ if entry.is_some_and(|entry| entry.is_dir && !entry.is_parent()) => {
            (Msg::OpenFolderAction, Some(Msg::SelectThisFolder))
        }
        _ => (Msg::OpenFolderAction, Some(Msg::SelectCurrentFolder)),
    };
    let mut keys = vec![("↑↓", Msg::Navigate), ("Enter", enter)];
    keys.extend(space.map(|space| ("Space", space)));
    keys.extend([("/", Msg::Search), ("Esc", Msg::Back), ("q", Msg::Quit)]);
    keys
}

/// Fit a path to terminal-cell width, preserving its trailing component.
pub(crate) fn truncate_path_start(path: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if Line::raw(path).width() <= max_width {
        return path.to_string();
    }

    let mut start = path.len();
    for (index, _) in path.char_indices().rev() {
        if Line::raw(&path[index..]).width() + 1 > max_width {
            break;
        }
        start = index;
    }
    format!("…{}", &path[start..])
}

fn create_entry_item(app: &App, entry: &Entry, cursor: bool, width: u16) -> ListItem<'static> {
    let palette = app.palette;
    let is_video = !entry.is_dir && is_video_file(&entry.path);
    let (icon, color) = if entry.is_parent() {
        (palette.icon(Icon::ParentFolder), palette.warning)
    } else if entry.is_dir {
        (palette.icon(Icon::Folder), palette.info)
    } else if app.selected_files.contains(&entry.path) {
        (palette.icon(Icon::Success), palette.accent)
    } else if is_video {
        (palette.icon(Icon::Video), palette.success)
    } else if is_iso(&entry.path) {
        (palette.icon(Icon::Disc), palette.accent)
    } else {
        (" ", palette.text)
    };
    let name = if entry.is_parent() {
        "..".to_string()
    } else {
        entry.name()
    };
    let size = entry
        .size
        .filter(|_| is_video)
        .map_or_default(|size| format!(" {}", format_file_size(size)));

    // Files cannot be chosen while picking a folder.
    let mut style = Style::new().fg(color);
    if is_video && app.selection_mode != SelectionMode::File {
        style = style.add_modifier(Modifier::DIM);
    }
    let prefix = format!("{} {icon} ", if cursor { ">" } else { " " });
    ListItem::new(dashboard::file_row(&prefix, &name, &size, width)).style(style)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_truncation_uses_terminal_cell_width() {
        let value = truncate_path_start("/資料/movie", 8);
        assert!(Line::raw(&value).width() <= 8);
        assert_eq!(value, "…/movie");
        assert_eq!(truncate_path_start("/movie", 0), "");
    }
}
