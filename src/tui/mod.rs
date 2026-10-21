#![allow(unused)]

use std::borrow::Cow;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{domain::FileEntry, git_controller::exec_porcelain, tui::Focus::StagedFiles};

const DOT_ON: &str = "●";
const DOT_OFF: &str = "○";

pub const BG: Color = Color::Rgb(13, 13, 13);
pub const FG: Color = Color::Rgb(232, 230, 225);
pub const ACCENT: Color = Color::Rgb(217, 119, 87);
pub const LABEL: Color = Color::Rgb(138, 138, 134);
pub const MUTED: Color = Color::Rgb(107, 107, 104);
pub const BODY: Color = Color::Rgb(181, 179, 174);
pub const BORDER: Color = Color::Rgb(35, 35, 34);
pub const SELECTED_BG: Color = Color::Rgb(23, 49, 42);
pub const ADD: Color = Color::Rgb(127, 217, 155);
pub const DEL: Color = Color::Rgb(217, 117, 117);
pub const ADD_DIM: Color = Color::Rgb(74, 122, 86);
pub const INACTIVE: Color = Color::Rgb(74, 74, 71);

#[derive(Clone, Copy, PartialEq, Eq)]
/** Each Focus enum represents a Main Section in the TUI */
enum Focus {
    StagedFiles,
    UnstagedFiles,
    CommitMessage,
}

impl Focus {
    fn prev(self) -> Self {
        match self {
            Focus::StagedFiles => Focus::CommitMessage,
            Focus::UnstagedFiles => Focus::StagedFiles,
            Focus::CommitMessage => Focus::UnstagedFiles,
        }
    }

    fn next(self) -> Self {
        match self {
            Focus::StagedFiles => Focus::UnstagedFiles,
            Focus::UnstagedFiles => Focus::CommitMessage,
            Focus::CommitMessage => Focus::StagedFiles,
        }
    }

    fn _debug_focus_section_name(self) -> Self {
        unimplemented!()
    }
}

pub struct AppState {
    has_focus_on: Focus,
    staged_files: Vec<FileEntry>,
    staged_files_state: ListState,
    unstaged_files: Vec<FileEntry>,
    unstaged_files_state: ListState,
    commit_message: Option<String>,
    commit_message_scroll: u16,
    should_quit: bool,
}

impl AppState {
    pub fn main() -> std::io::Result<()> {
        // ratatui::run sets up raw mode + alternate screen, runs our closure,
        // and restores the terminal afterwards (even if we return an error).

        let files = exec_porcelain().expect("failed to execute command");
        ratatui::run(|terminal| Self::init(files).run(terminal))
    }
    /** Initialize files and their statuses from Git */
    pub fn init(staged_files: Vec<FileEntry>) -> Self {
        Self {
            has_focus_on: StagedFiles,
            staged_files: staged_files,
            staged_files_state: ListState::default().with_selected(Some(0)),
            unstaged_files: Vec::new(),
            unstaged_files_state: ListState::default().with_selected(Some(0)),
            commit_message_scroll: 0,
            commit_message: None,
            should_quit: false,
        }
    }

    /** the flow will be: start_loop -> handle_keys -> update -> end */
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.should_quit {
            // draw the widgets, etc... via the render method
            terminal.draw(|frame| self.render(frame))?;

            // handle keys only IF the event is Pressed since the keypress has
            // release events also
            if let Event::Key(key_event) = event::read()? {
                match key_event.kind {
                    KeyEventKind::Press => {
                        self.handle_keys(key_event);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    /** handles key presses such as q, j, k, h, l, c space, enter and arrow keys */
    fn handle_keys(&mut self, on_key_event: KeyEvent) {
        // Global keys — work no matter what section is focused -> Focus.
        // These keys are mainly used on section level and app level
        match on_key_event.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.should_quit = true;
                return;
            }
            KeyCode::Char('j') | KeyCode::Down | KeyCode::Tab => {
                self.has_focus_on = self.has_focus_on.next();
            }
            KeyCode::Char('k') | KeyCode::Up | KeyCode::BackTab => {
                self.has_focus_on = self.has_focus_on.prev();
            }
            _ => {}
        }

        // Contextual keys — same key, different meaning depending on focus.
        // These will work within a section based on which section has focus
        match self.has_focus_on {
            Focus::StagedFiles => match on_key_event.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    transition_selection(
                        &mut self.staged_files_state,
                        self.staged_files.len(),
                        true,
                    );
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    transition_selection(
                        &mut self.staged_files_state,
                        self.staged_files.len(),
                        false,
                    );
                }
                KeyCode::Char(' ') => {
                    // mark or unmark a selection
                    unimplemented!()
                }
                _ => {}
            },
            Focus::UnstagedFiles => match on_key_event.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    transition_selection(
                        &mut self.unstaged_files_state,
                        self.unstaged_files.len(),
                        true,
                    );
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    transition_selection(
                        &mut self.unstaged_files_state,
                        self.unstaged_files.len(),
                        false,
                    );
                }
                KeyCode::Char(' ') => {
                    // mark or unmark a selection
                    unimplemented!()
                }
                _ => {}
            },
            Focus::CommitMessage => match on_key_event.code {
                KeyCode::Enter => {
                    // TODO: Generate the commit message
                    unimplemented!()
                }
                KeyCode::Char('c') => {
                    // TODO: copy the generated message
                    unimplemented!()
                }
                _ => {}
            },
            _ => {}
        }
    }

    /** main renderer function which handles all the child render methods */
    fn render(&mut self, frame: &mut Frame) {
        let [main_section, status_section] =
            // frame.area() here is the entire terminal area
            Layout::vertical([Constraint::Min(10), Constraint::Length(1)]).areas(frame.area());

        let [staged_section, unstaged_section, message_section] = Layout::vertical([
            Constraint::Percentage(30),
            Constraint::Percentage(30),
            Constraint::Percentage(40),
        ])
        .areas(main_section);

        self.render_status_section(frame, status_section);
        self.render_staged_files(frame, staged_section);
        self.render_unstaged_files(frame, unstaged_section);
        self.render_message_section(frame, message_section);
    }

    fn panel(&self, title: &'static str, focus: Focus) -> Block<'static> {
        let has_panel_focused = self.has_focus_on == focus;

        let (border_type, color) = if has_panel_focused {
            (BorderType::Plain, ACCENT)
        } else {
            (BorderType::Plain, MUTED)
        };

        let mut title_style = Style::new().fg(color);
        if has_panel_focused {
            title_style.add_modifier(Modifier::BOLD);
        }

        Block::bordered()
            .border_type(border_type)
            .border_style(Style::new().fg(color))
            .title(Line::styled(format!(" {title} "), title_style))
    }

    /// Selected row: loud when the panel is focused, quiet (but still visible) when not.
    fn highlight(&self, which: Focus) -> Style {
        if self.has_focus_on == which {
            Style::new()
                .bg(SELECTED_BG)
                .fg(FG)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().bg(BG).fg(FG)
        }
    }

    // sub-sections rendering
    fn render_status_section(&mut self, frame: &mut Frame, area: Rect) {
        // Hints change with focus — contextual UI, again driven by one variable.
        let hints = match self.has_focus_on {
            Focus::StagedFiles | Focus::UnstagedFiles => {
                " j/k move  •  Space stage/unstage  •  Tab/l next  •  q quit"
            }
            Focus::CommitMessage => " j/k scroll  •  Tab/l next  •  Shift+Tab/h prev  •  q quit",
        };
        let badge = Style::new()
            .bg(Color::Cyan)
            .fg(Color::Black)
            .add_modifier(Modifier::BOLD);
        let line = Line::from(vec![Span::styled(hints, Style::new().fg(Color::DarkGray))]);

        frame.render_widget(Paragraph::new(line), area);
    }

    fn render_staged_files(&mut self, frame: &mut Frame, area: Rect) {
        let list_items_staged: Vec<ListItem> = self
            .staged_files
            .iter()
            .map(|f| file_row(f.path.to_string_lossy(), f.is_staged))
            .collect();

        let list: List<'_> = List::new(list_items_staged)
            .block(self.panel("STAGED FILES", Focus::StagedFiles))
            .highlight_style(self.highlight(Focus::StagedFiles));

        frame.render_stateful_widget(list, area, &mut self.staged_files_state);
    }

    fn render_unstaged_files(&mut self, frame: &mut Frame, area: Rect) {
        let list_items_unstaged: Vec<ListItem> = self
            .unstaged_files
            .iter()
            .map(|f| file_row(f.path.to_string_lossy(), f.is_staged))
            .collect();

        let list: List<'_> = List::new(list_items_unstaged)
            .block(self.panel("UNSTAGED FILES", Focus::UnstagedFiles))
            .highlight_style(self.highlight(Focus::UnstagedFiles));

        frame.render_stateful_widget(list, area, &mut self.unstaged_files_state);
    }

    fn render_message_section(&mut self, frame: &mut Frame, area: Rect) {
        let mut lines: Vec<Line> = Vec::new();
        for i in 1..=20 {
            lines.push(Line::raw(format!(
                "Filler line {i} — focus here and press j/k to scroll."
            )));
        }

        let paragraph = Paragraph::new(lines)
            .block(self.panel("3 Details", Focus::CommitMessage))
            .wrap(Wrap { trim: true })
            .scroll((self.commit_message_scroll, 0));
        frame.render_widget(paragraph, area);
    }

    // generate the commit message
    fn _get_commit_message(&mut self) {
        unimplemented!()
    }
}

fn file_row(path: Cow<'_, str>, selected: bool) -> ListItem<'_> {
    let (dot, dot_color, text_color) = if selected {
        (DOT_ON, ADD, FG)
    } else {
        (DOT_OFF, INACTIVE, MUTED)
    };

    let line = Line::from(vec![
        Span::styled(dot, Style::new().fg(dot_color)),
        Span::raw("  "),
        Span::styled(path, Style::new().fg(text_color)),
    ]);

    ListItem::new(line)
}

fn transition_selection(list_state: &mut ListState, list_len: usize, is_forward: bool) {
    if list_len == 0 {
        return;
    }

    let curr_selected_row = list_state.selected().unwrap_or(0);

    let next = if is_forward {
        (curr_selected_row + 1) % list_len
    } else {
        (curr_selected_row - 1) % list_len
    };

    list_state.select(Some(next));
}
