use crossterm::event::KeyEvent;
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

use crate::{AppEvent, elements::tabs::TabContent};



// Модель таба для отображения ответа после запроса
pub struct ResponseModel {
    pub value: Option<Response>,
}

// Перечисление для типизации полей ответа
// Должен содержать следующие поля:
// 1) Метаданные ответа (status codes, time/durations, size)
// 2) Тело ответа (вообще планируется JSON, но на текущем этапе разработки это только загадка)
// 3) Заголовки и Cookie 
// 4) Поля исходного запроса (Метод, URL, headers & body)
pub enum Response {
   Metadata(Metadata),
   Body(String), 
   Headers(String),
   Request
}


pub struct Metadata {
    pub code: u8,
    pub duration: std::time::Duration, 
    pub size: u8,
}




impl TabContent for ResponseModel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let paragraph = Paragraph::new("Response tab...");
        frame.render_widget(paragraph, area);
    }

    fn handle_input(&mut self, key: KeyEvent) {
       return 
    }

    fn handle_event(&mut self, _event: &AppEvent) {}
}


impl ResponseModel {
    pub fn new() -> Self {
        return ResponseModel { value: None }
    }
}
