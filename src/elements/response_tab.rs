use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::{Color, Style, Stylize}, text::{Line, Span}, widgets::Paragraph};
use crate::{AppEvent::self, AppTasks, elements::{colors::ACCENT_COLOR, tabs::TabContent}};



// Модель таба для отображения ответа после запроса
pub struct ResponseModel {
    pub result: Option<Response>,
    pub error: Option<Response>,
    pub loading: bool,
    pub current_pos: u16,
}

// Структура для типизации полей ответа
// Должен содержать следующие поля:
// 1) Метаданные ответа (status codes, time/durations, size)
// 2) Тело ответа (вообще планируется JSON, но на текущем этапе разработки это только загадка)
// 3) Заголовки и Cookie 
// 4) Поля исходного запроса (Метод, URL, headers & body)
#[derive(Clone)]
#[allow(unused, warnings)]
pub struct  Response {
   pub Metadata: Metadata,
   pub body: String, 
   pub headers: String,
}

#[derive(Clone)]
pub struct Metadata {
    pub code: u16,
    pub duration: std::time::Duration, 
    pub size: usize,
}



impl TabContent for ResponseModel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        // Здесь в зависимости от типа контента будут запускаться функции для отображения:
        // Сначала проверяе состояние загрузки: 
        if self.loading {
           render_loading(frame, area); 
        }else if let Some(result) = &self.result {
            render_with_data(result.clone(), self.current_pos, frame, area);
        }else if let Some(error) = &self.error {
            render_with_error(error.clone(), frame, area);
        }else{
            // Создаём layout для общего отображения:
            // let tab_lauout = Layout::horizontal([
            //     Constraint::Percentage(5),
            //     Constraint::Percentage(90),
            //     Constraint::Percentage(5),
            // ]);
            
            let paragraph = Paragraph::new("Enter your request on \"Request\" page");
            
            frame.render_widget(paragraph, area);
        }
    }

    fn handle_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down => {
                self.current_pos = self.current_pos + 1;
            }
            KeyCode::Up => {
                if self.current_pos > 0 {
                    self.current_pos = self.current_pos - 1;
                }else{
                    self.current_pos = 0;
                }
            }
            _ => {}
        }
    }

    fn handle_event(&mut self, event: &AppEvent) {
        self.error = None; 
        self.result = None; 
        match event {
            AppEvent::Result(AppTasks::UrlRequest, response) => {
                self.result= Some(response.clone());
                    if self.loading {
                        self.loading = false
                    }
            }
            AppEvent::Error(AppTasks::UrlRequest, response) => {
                self.error = Some(response.clone());
                    if self.loading {
                        self.loading = false
                    }
            }
            AppEvent::Loading(AppTasks::UrlRequest) => {
                self.loading = true
            }
        }
    }
}


impl ResponseModel {
    pub fn new() -> Self {
        return ResponseModel { result: None, error: None ,loading: false, current_pos: 0 }
    }
}

// Функция отрисовки экрана загрузки:
fn render_loading(frame: &mut Frame, area: Rect) {
    
    let tab_lauout = Layout::horizontal([
        Constraint::Percentage(5),
        Constraint::Percentage(90),
        Constraint::Percentage(5),
    ]).split(area);

    let loading_paragraph = Paragraph::new("Loading...");
    frame.render_widget(loading_paragraph, tab_lauout[1]);
    
}

// Функция отрисовки экрана, если есть какой-то результат:
fn render_with_data(result: Response, scroll: u16, frame: &mut Frame, area: Rect) {
    // Лэйаут для всего таба целиком:
    let tab_lauout = Layout::horizontal([
        Constraint::Percentage(5),
        Constraint::Percentage(90),
        Constraint::Percentage(5),
    ]).split(area);

    // Лэйаут для самого контента:
    let content_layout = Layout::vertical([
        Constraint::Length(1), // Для метаданных
        Constraint::Fill(1), // Для заголовков
        Constraint::Length(1), // Для текста "Body:"
        Constraint::Fill(4), // Для тела запроса
        Constraint::Length(1),
    ]).spacing(1).split(tab_lauout[1]);

   // Сами элементы:
   
   let label_style = Style::default().fg(Color::LightYellow);
   
   let metadata = Line::from(vec![
       Span::styled("Code", label_style),
       Span::raw(format!(": {} | ", result.Metadata.code)),
       Span::styled("Duration", label_style),
       Span::raw(format!(": {} ms | ", result.Metadata.duration.as_millis())),
       Span::styled("Size", label_style),
       Span::raw(format!(": {}", result.Metadata.size)),
   ]);
   
   let metadata_el = Paragraph::new(metadata);

   
   // let headers_el = Paragraph::new(format!("Headers: {}", result.headers));
   let headers_el = Line::from(vec![
       Span::styled("Headers", label_style),
       Span::raw(format!(": {}", result.headers)),
   ]);

   let body_text = Paragraph::new("Body:").style(ACCENT_COLOR).bold();
   
    let body_el = Paragraph::new(result.body).scroll((scroll, 0));

    frame.render_widget(metadata_el, content_layout[0]);
    frame.render_widget(headers_el, content_layout[1]);
    frame.render_widget(body_text, content_layout[2]);
    frame.render_widget(body_el, content_layout[3]);
}

fn render_with_error(error: Response, frame: &mut Frame, area: Rect) {
    let tab_lauout = Layout::horizontal([
        Constraint::Percentage(5),
        Constraint::Percentage(90),
        Constraint::Percentage(5),
    ]).split(area);

    let body = Paragraph::new(error.body);
    frame.render_widget(body, tab_lauout[1]);
}
