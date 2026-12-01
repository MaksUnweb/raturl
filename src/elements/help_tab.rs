use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::{Color, Style}, widgets::{Block, Row, Table}};
use crate::elements::{colors::BORDER_BASE_COLOR, tabs::TabContent};


// Модель для таба Help:
pub struct HelpModel;

// Методы из инетфейса для таба Help
impl<'a> TabContent for HelpModel {

    fn render(&self, frame: &mut Frame, area: Rect) {
        let tab_layout = Layout::horizontal([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ]).split(area);
            
        let table_width = [
            Constraint::Fill(1),
            Constraint::Fill(3),
        ];
        
            let rows = [
                Row::new(vec!["ALT + {1, 2 ,3}", "Changing the tab"]),
                Row::new(vec!["TAB", "On the Request tab, this works as a change in focus between elements"]),
                Row::new(vec!["CTRL + S", "Send a request with the current data (works only when the “Request” tab is enabled)"]),
                Row::new(vec!["I", "Launching enter mode when focused on the input field."]),
                Row::new(vec!["Up/Down arrows", "Scrolling data up/down (can be used on the “Response” tab to view the Body)"]),
            ];
            let table = Table::new(rows, table_width)
                .column_spacing(1)
                .style(Style::new().fg(Color::White).bold())
                .header(Row::new(vec!["Hotkey", "Option"])
                    .style(Style::new().bold())
                    .bottom_margin(1),
                )
                .block(Block::bordered().title("").border_style(BORDER_BASE_COLOR)) 
                .row_highlight_style(Style::new().reversed())
                .column_highlight_style(Style::new().red()) 
                .cell_highlight_style(Style::new().blue()) 
                .highlight_symbol(">>");

            
            frame.render_widget(table, tab_layout[1]);
    }

    fn handle_input(&mut self, _key: crossterm::event::KeyEvent) {
       return 
    }
}
