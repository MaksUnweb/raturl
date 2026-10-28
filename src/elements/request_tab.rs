
use crate::elements::response_tab::{Metadata, Response};
use crate::service;
use crate::{AppEvent, AppTasks, elements::tabs::TabContent};
use crossterm::event::{
    KeyCode::{self},
    KeyEvent, KeyModifiers,
};
use ratatui::style::{Modifier, Styled};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Paragraph, Widget},
};
use tokio::runtime::Handle;


#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabFocus {
    MethodSelector, 
    URLInput,
}


// Модель для таба Request:
pub struct RequestModel {
    pub method: Methods,
    pub focus: TabFocus,
    pub input: InputModel,
    pub tx: tokio::sync::mpsc::UnboundedSender<AppEvent>,
}

// Модель для поля ввода:
pub struct InputModel {
    pub text: String,      // Текст из поля
    pub cursor_pos: usize, // Позиция курсора
    pub entered: bool,     // Поле для состояния вводимости
}

// Перечисление с доступными методами:
#[derive(Clone, Copy, PartialEq)]
pub enum Methods {
   GET, 
   POST, 
   DELETE,
   UPDATE,
}


// Кастомные методы для модели RequestModel:
impl RequestModel {
    pub fn new(tx: tokio::sync::mpsc::UnboundedSender<AppEvent>) -> Self {
        return Self {
            method: Methods::GET,
            focus: TabFocus::MethodSelector,
            input: InputModel::new(),
            tx: tx,
        };
    }
}

impl InputModel {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor_pos: 0,
            entered: false,
        }
    }
}

// Методы из интерфейса для модели RequestModel:
impl TabContent for RequestModel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        // Функция для отображения фокуса:
        let get_style = |target: TabFocus| -> Style {
            if self.focus == target {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            }else {
               Style::default().fg(Color::DarkGray) 
            }
        };


        let textarea = render_textarea(&self.input, get_style);
        // Лэйаут для таба:
        let tab_layout = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(4),
            Constraint::Fill(3),
        ]).split(area);
        
        // Лэйаут для текстарии ввода URL:
        let textarea_layout = Layout::vertical([
            Constraint::Percentage(10),
            Constraint::Percentage(20),
            Constraint::Percentage(40),
        ])
        .split(tab_layout[1]);

        
        // Панель выбора метода:
        let _ = render_method(frame, tab_layout[0], get_style, self.method);
        frame.render_widget(textarea, textarea_layout[1]);
    }


    fn handle_input(&mut self, key: KeyEvent) {
        match key.code {
            // Переключение фокуса между элементами:
            KeyCode::Tab => {
                self.focus = self.focus.next();
                return;
            }
            
            // Переключение методов в панели выбора методов:
            _ if self.focus == TabFocus::MethodSelector => {
                match key.code {
                    KeyCode::Char(' ') => {
                        self.method = self.method.next();
                    }
                    _ => {}
                }
                return;
            }
            
            _ if self.focus == TabFocus::URLInput => {
                match key.code {
                    KeyCode::Char('I') => {
                        self.input.entered = !self.input.entered;
                    }
                    KeyCode::Char(c) => {
                        if !self.input.entered {
                            return;
                        }
                        self.input.text.insert(self.input.cursor_pos, c);
                        self.input.cursor_pos += 1;
                    }
                    KeyCode::Backspace => {
                        if !self.input.entered {
                            return;
                        }
                        if self.input.cursor_pos > 0 {
                            self.input.cursor_pos -= 1;
                            self.input.text.remove(self.input.cursor_pos);
                        }
                    }
                    KeyCode::Left => {
                        if !self.input.entered {
                            return;
                        }
                        if self.input.cursor_pos > 0 {
                            self.input.cursor_pos -= 1;
                        }
                    }
                    KeyCode::Right => {
                        if !self.input.entered {
                            return;
                        }
                        if self.input.cursor_pos < self.input.text.len() {
                            self.input.cursor_pos += 1;
                        }
                    }
                    KeyCode::Enter => {
                        if !self.input.entered {
                            return;
                        }
                        let handle = Handle::current();
                        let input = self.input.text.clone();
                        let tx_clone = self.tx.clone();
                        handle.spawn(async move {
                            let _ = tx_clone.send(AppEvent::Loading(AppTasks::UrlRequest));
                            if let Ok(result) = service::request::Request::make_request(input).await {
                                let _ = tx_clone.send(AppEvent::Result(AppTasks::UrlRequest, result));
                            } else {
                                let response = Response {
                                    Metadata: Metadata {
                                        code: 500,
                                        duration: std::time::Duration::from_secs(1),
                                        size: 0,
                                    },
                                    body: String::from("Error make request"),
                                    headers: String::from("Error make request"),
                                };
                                let _ = tx_clone.send(AppEvent::Error(AppTasks::UrlRequest, response));
                            }
                        });
                        self.input.text.clear();
                        self.input.cursor_pos = 0;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    
//     fn handle_input(&mut self, key: KeyEvent) {
//         match key.code {
//             // Переключение фокуса между элементами:
//             KeyCode::Tab => {
//                 self.focus = self.focus.next();
//             }
//             // Добавляем переключение методов в панели методов:
//             
//             KeyCode::Char('I') => {
//                 if !self.input.entered {
//                     self.input.entered = true;
//                 } else {
//                     self.input.entered = false;
//                 }
//                 return;
//             }
//             KeyCode::Char(c) => {
//                 if !self.input.entered {
//                     return;
//                 }
//                 self.input.text.insert(self.input.cursor_pos, c);
//                 // Сдвигаем курсор вправо на 1
//                 self.input.cursor_pos += 1;
//             }
//             KeyCode::Backspace => {
//                 if !self.input.entered {
//                     return;
//                 }
// 
//                 // Удаляем только если есть куда удалять (курсор > 0)
//                 if self.input.cursor_pos > 0 {
//                     self.input.cursor_pos -= 1;
//                     self.input.text.remove(self.input.cursor_pos);
//                 }
//             }
//             KeyCode::Left => {
//                 if !self.input.entered {
//                     return;
//                 }
// 
//                 if self.input.cursor_pos > 0 {
//                     self.input.cursor_pos -= 1;
//                 }
//             }
//             KeyCode::Right => {
//                 if !self.input.entered {
//                     return;
//                 }
// 
//                 if self.input.cursor_pos < self.input.text.len() {
//                     self.input.cursor_pos += 1;
//                 }
//             }
// 
//             // Отправка запроса по введённому URL
//             KeyCode::Enter => {
//                 if !self.input.entered {
//                     return;
//                 }
// 
//                 // Вот где-то здесь должен быть вызов метода для отправки запроса
//                 // На данный момент запрос должен быть максимально банальный, буквально обычный GET
//                 // так как сделать выбор типа запроса, заголовки и тело - это уже другая
//                 // более сложная инжинерная задача. Возможно я ещё 100 раз пожалею, что вообще
//                 // начал писать этот код, так как мне придётся многое переписывать, чтобы добавить новые возможности
// 
//                 // Создаю канал для получения данных из асинхрона:
// 
//                 // Создаю отдельную задачу для запроса:
//                 let handle = Handle::current();
//                 let input = self.input.text.clone();
//                 let tx_clone = self.tx.clone();
//                 handle.spawn(async move {
//                     // Ставим состояние загрузки:
//                     let _ = tx_clone.send(AppEvent::Loading(AppTasks::UrlRequest));
//                     // -- ДЕЛАЕМ ЗАПРОС: --
//                     if let Ok(result) = service::request::Request::make_request(input).await {
//                         let _ = tx_clone.send(AppEvent::Result(AppTasks::UrlRequest, result));
//                     }else{
//                         let response = Response {
//                            Metadata: Metadata{
//                                code: 500, 
//                                duration: std::time::Duration::from_secs(1),
//                                size: 0,
//                                },
//                             body: String::from("Error make request"),
//                             headers: String::from("Error make request"),
//                         };
//                         let _ = tx_clone.send(AppEvent::Error(AppTasks::UrlRequest, response));
//                     }
//                 });
// 
//                 self.input.text.clear();
//                 self.input.cursor_pos = 0;
//                 return;
//             }
//             _ =>  match self.focus {
//                 TabFocus::MethodSelector => match key.code {
//                     KeyCode::Char('m') | KeyCode::Char(' ') => self.method = self.method.next(),
//                     _ => {}
//                 },
//                 TabFocus::URLInput => {}
//             }
//         }
//     }

    fn handle_event(&mut self, event: &crate::AppEvent) {}
}

// Метод для рендера основного поля для ввода:
fn render_textarea<'a>(input: &InputModel, get_style: impl Fn(TabFocus) -> Style) -> Paragraph<'a> {

    // Формируем строку для отображения:
    let before_cursor = &input.text[..input.cursor_pos];
    let after_cursor = &input.text[input.cursor_pos..];

    let display_text = format!("{}|{}", before_cursor, after_cursor);

    let widget = Paragraph::new(display_text)
        .block(
            Block::bordered()
                .title("Enter URL...")
                .style(get_style(TabFocus::URLInput)),
        )
        .style(Style::default());

    return widget;
}


fn render_method<'a>(frame: &mut Frame,layout: Rect, get_style: impl Fn(TabFocus) -> Style, methods: Methods) {
    // Функция для проверки состояния фокуса на каком-либо методе:
    let method_focus = |target: Methods| -> Style {
        if methods == target {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        }else {
             Style::default().fg(Color::DarkGray) 
        }
    };
    
    let block = Block::bordered()
        .title("Select Method:")
        .style(get_style(TabFocus::MethodSelector));

    let inner = block.inner(layout);
    
    let widget_layout = Layout::horizontal([
       Constraint::Fill(1),
       Constraint::Fill(1),
       Constraint::Fill(1),
       Constraint::Fill(1),
    ]).split(inner);
    
    frame.render_widget(block, layout);
    
    // Создаём кнопки методов:
    let get_method = Paragraph::new(Methods::as_str(&Methods::GET))
        .style(method_focus(Methods::GET));
    let post_method = Paragraph::new(Methods::as_str(&Methods::POST))
        .style(method_focus(Methods::POST));
        
    let update_method = Paragraph::new(Methods::as_str(&Methods::UPDATE))
        .style(method_focus(Methods::UPDATE));
    let delete_method = Paragraph::new(Methods::as_str(&Methods::DELETE))
        .style(method_focus(Methods::DELETE));
    
    frame.render_widget(get_method, widget_layout[0]);
    frame.render_widget(post_method, widget_layout[1]);
    frame.render_widget(update_method, widget_layout[2]);
    frame.render_widget(delete_method, widget_layout[3]);
    
}

impl TabFocus {
    pub fn next(self) -> Self {
        match self {
            Self::MethodSelector => Self::URLInput,
            Self::URLInput => Self::MethodSelector, 
        }
    }
}

impl Methods {
    pub fn as_str(&self) -> String{
        match self {
            Self::GET => "GET".to_string(),
            Self::POST => "POST".to_string(),
            Self::DELETE => "DELETE".to_string(), 
            Self::UPDATE => "UPDATE".to_string(),
        }
    }

    pub fn next(self) -> Self{ 
        match self {
            Self::GET => Self::POST, 
            Self::POST => Self::DELETE, 
            Self::DELETE => Self::UPDATE, 
            Self::UPDATE => Self::GET
        }
    }
}
