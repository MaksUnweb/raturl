use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::Style, widgets::{Block, Row, Table}};
use crate::elements::tabs::TabContent;


// Модель для таба Help:
pub struct HelpModel{
   pub rows: Vec<String>,
}

// Кастомные методы для таба Help:
impl HelpModel {
    pub fn new() -> Self {
        let rows = vec![
            "Cell1".to_string(), 
            "Cell2".to_string(), 
            "Cell3".to_string(), 
        ];
        return HelpModel { rows: rows, }
    }
}

// Методы из инетфейса для таба Help
impl<'a> TabContent for HelpModel {

    fn render(&self, frame: &mut Frame, area: Rect) {
            // let rows = [Row::new(vec!["Cell", "Cell2", "Cell3"])];
            let widths = [
                Constraint::Length(10),
                Constraint::Length(10),
            ];
            
            let rows = [
                Row::new(vec!["Cell", "Cell"]),
                Row::new(vec!["Cell2", "Cell2"]),
            ];
            let table = Table::new(rows, widths)
                .column_spacing(1)
                .style(Style::new().blue())
                .header(Row::new(vec!["Hotkey", "Option"])
                    .style(Style::new().bold())
                    .bottom_margin(1),
                )
                .block(Block::bordered().title("Help")) 
                .row_highlight_style(Style::new().reversed())
                .column_highlight_style(Style::new().red()) 
                .cell_highlight_style(Style::new().blue()) 
                .highlight_symbol(">>");

            let layout_vertical = Layout::vertical([
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ]);

            let v_areas = layout_vertical.split(area);
            let middle_area = v_areas[1];
            
            let layout_horizontal = Layout::horizontal([
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ]);
            
            let h_areas = layout_horizontal.split(middle_area);

            let table_area = h_areas[1];
            
            frame.render_widget(table, table_area);
    }

    fn handle_input(&mut self, key: crossterm::event::KeyEvent) {
       return 
    }
}
