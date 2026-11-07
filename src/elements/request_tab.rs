
use crate::elements::response_tab::{Metadata, Response};
use crate::service;
use crate::service::request::Request;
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
use ratatui_textarea::TextArea;
use reqwest::Client;
use tokio::runtime::Handle;


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TabFocus {
    MethodSelector, 
    URLInput,
    HeadersInput,
    BodyInput,
}


// Модель для таба Request:
pub struct RequestModel {
    pub method: Methods,
    pub focus: TabFocus,
    pub url_input: InputModel,
    pub headers_input: InputModel,
    pub body_input: InputModel,
    pub tx: tokio::sync::mpsc::UnboundedSender<AppEvent>,
    pub client: Client,
}

// Модель для поля ввода:
pub struct InputModel {
    textarea: TextArea<'static>,
    pub entered: bool,     // Поле для состояния вводимости
}


// Перечисление с доступными методами:
#[derive(Clone, Copy, PartialEq)]
pub enum Methods {
   GET, 
   POST, 
   DELETE,
   PUT,
}


// Кастомные методы для модели RequestModel:
impl RequestModel {
    pub fn new(tx: tokio::sync::mpsc::UnboundedSender<AppEvent>) -> Self {
        return Self {
            method: Methods::GET,
            focus: TabFocus::MethodSelector,
            url_input: InputModel::new(),
            headers_input: InputModel::new(),
            body_input: InputModel::new(),
            tx: tx,
            client:Client::new(),
        };
    }
}

impl InputModel {
    pub fn new() -> Self {
        let mut textarea = TextArea::default();
        textarea.set_placeholder_text("Enter data...");
        
        Self {
            textarea: textarea,
            entered: false,
        }
    }

    pub fn get_text(&self) -> String {
       self.textarea.lines().join("\n")
    }
}

// Методы из интерфейса для модели RequestModel:
impl TabContent for RequestModel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        // Функция для отображения фокуса:
        let get_style = |target: TabFocus| -> Style {
            if self.focus == target {
                Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
            }else {
               Style::default().fg(Color::DarkGray) 
            }
        };


        // Лэйаут для таба:
        let tab_layout = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(4),
            Constraint::Fill(3),
        ]).split(area);
        
        // Лэйаут для всех полей ввода:
        let textareas_layout = Layout::vertical([
            Constraint::Percentage(20),
            Constraint::Percentage(80),
        ]).split(tab_layout[1]);

        // Лэйаут для полей ввода вертикальныйх:
        let vertical_layouts = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Fill(1),
        ]).split(textareas_layout[1]);
        
        // Лэйаут для поля ввода URL:
        let textarea_url_layout = Layout::horizontal([Constraint::Fill(1)]).split(textareas_layout[0]);
        
        
        // Панель выбора метода:
        let _ = render_method(frame, tab_layout[0], get_style, self.method);
        let _ = render_url_textarea(frame, textarea_url_layout[0],&self.url_input, get_style);
        let _ = render_headers_textarea(frame, vertical_layouts[0],&self.headers_input, get_style);
        let _ = render_body_textarea(frame, vertical_layouts[1],&self.body_input, get_style);
    }

    fn handle_input(&mut self, key: KeyEvent) {
       if self.handle_focus(key) {
          return;
       } 
        
       match self.focus {
          TabFocus::MethodSelector => self.handle_method_input(key), 
          TabFocus::URLInput => self.handle_url_input(key),
          TabFocus::HeadersInput => self.handler_headers_input(key),
          TabFocus::BodyInput => self.handler_body_input(key),
       }
    }

//     fn handle_input(&mut self, key: KeyEvent) {
//         match key.code {
//             // Переключение фокуса между элементами:
//             KeyCode::Tab => {
//                 self.focus = self.focus.next();
//                 return;
//             }
//             
//             // Переключение методов в панели выбора методов:
//             _ if self.focus == TabFocus::MethodSelector => {
//                 match key.code {
//                     KeyCode::Char(' ') => {
//                         self.method = self.method.next();
//                     }
//                     _ => {}
//                 }
//                 return;
//             }
//             
//             _ if self.focus == TabFocus::URLInput => {
//                 match key.code {
//                     KeyCode::Char('I') => {
//                         self.url_input.entered = !self.url_input.entered;
//                     }
// 
//                     
//                     KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> {
//                         if !self.url_input.entered {
//                             return;
//                         }
//                         let handle = Handle::current();
//                         let tx_clone = self.tx.clone();
// 
//                         // Получаем данные:
//                         let header = Request::headers_converting(self.headers_input.get_text());
//                         let url = self.url_input.textarea.lines()[0].clone();
//                         // Получаем тело запроса и конвертируем его в JSON:
//                         let body = match Request::body_convert(self.body_input.get_text()) {
//                             Ok(val) => {
//                                 val
//                             }
//                            Err(e)  => {
//                                let response = Response {
//                                    Metadata: Metadata {
//                                        code: 400, 
//                                        duration: std::time::Duration::ZERO,
//                                        size: 0
//                                    },
//                                    body: format!("Invalid JSON body: {}", e),
//                                    headers: String::new()
//                                };
// 
//                                let _ = tx_clone.send(AppEvent::Error(AppTasks::UrlRequest, response));
//                                return;
//                            }
//                         };
//                         
//                         let client = self.client.clone();
//                         let method = self.method.clone();
//                         
//                         handle.spawn(async move {
//                             // Отправляем состояние загрузки:
//                             let _ = tx_clone.send(AppEvent::Loading(AppTasks::UrlRequest));
// 
// 
//                            // Делаем запрос: 
//                             if let Ok(result) = service::request::Request::make_request(url, header,body, method, client).await {
//                                 let _ = tx_clone.send(AppEvent::Result(AppTasks::UrlRequest, result));
//                             } else {
//                                 let response = Response {
//                                     Metadata: Metadata {
//                                         code: 500,
//                                         duration: std::time::Duration::from_secs(1),
//                                         size: 0,
//                                     },
//                                     body: String::from("Error make request"),
//                                     headers: String::from("Error make request"),
//                                 };
//                                 let _ = tx_clone.send(AppEvent::Error(AppTasks::UrlRequest, response));
//                             }
// 
//                             
//                         });
//                     }
//                     _ if self.url_input.entered => {
//                         self.url_input.textarea.input(key);
//                     }
//                     _ => {}
//                 }
//             }
//             
//             _ if self.focus == TabFocus::HeadersInput => {
//                 match key.code {
//                     KeyCode::Char('I') => {
//                         self.headers_input.entered = !self.headers_input.entered;
//                     }
//                     
//                     KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> { 
//                         
//                     }
//                     
//                     _ if self.headers_input.entered => {
//                         self.headers_input.textarea.input(key);
//                     }
//                     _ => {}
//                 }
//             }
// 
//             _ if self.focus == TabFocus::BodyInput => {
//                 match key.code {
//                     KeyCode::Char('I') => {
//                         self.body_input.entered = !self.body_input.entered;
//                     }
//                     
//                     KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> { 
//                         
//                     }
//                     
//                     _ if self.body_input.entered => {
//                         self.body_input.textarea.input(key);
//                     }
//                     _ => {}
//                 }
//             }
//             
//             _ => {}
//         }
//     }

    fn handle_event(&mut self, event: &crate::AppEvent) {}
}


impl RequestModel {

    // Обработка переключения фокуса между элементами
    fn handle_focus(&mut self, key: KeyEvent) -> bool {
        if key.code == KeyCode::Tab {
            self.focus = self.focus.next();
            return true
        }
        false
    }
    
    // Обработка переключения выбранного метода
    fn handle_method_input(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char(' ') {
            self.method = self.method.next();
        }
    } 

    // Обработка ввода URL:
    fn handle_url_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('I') => {
                self.url_input.entered = !self.url_input.entered;
            }
    
            
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> {
                if !self.url_input.entered {
                    return;
                }
                let handle = Handle::current();
                let tx_clone = self.tx.clone();
    
                // Получаем данные:
                let header = Request::headers_converting(self.headers_input.get_text());
                let url = self.url_input.textarea.lines()[0].clone();
                // Получаем тело запроса и конвертируем его в JSON:
                let body = match Request::body_convert(self.body_input.get_text()) {
                    Ok(val) => {
                        val
                    }
                    Err(e)  => {
                        let response = Response {
                            Metadata: Metadata {
                                code: 400, 
                                duration: std::time::Duration::ZERO,
                                size: 0
                            },
                            body: format!("Invalid JSON body: {}", e),
                            headers: String::new()
                        };
    
                        let _ = tx_clone.send(AppEvent::Error(AppTasks::UrlRequest, response));
                        return;
                    }
                };
                
                let client = self.client.clone();
                let method = self.method.clone();
                
                handle.spawn(async move {
                    // Отправляем состояние загрузки:
                    let _ = tx_clone.send(AppEvent::Loading(AppTasks::UrlRequest));
    
    
                    // Делаем запрос: 
                    if let Ok(result) = service::request::Request::make_request(url, header,body, method, client).await {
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
            }
            _ if self.url_input.entered => {
                self.url_input.textarea.input(key);
            }
            _ => {}
                }
        }

        // Обработка ввода заголовков:
    fn handler_headers_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('I') => {
                self.headers_input.entered = !self.headers_input.entered;
            }
            
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> { 
                
            }
            
            _ if self.headers_input.entered => {
                self.headers_input.textarea.input(key);
            }
            _ => {}
                }
    }

    // Обработка ввода тела запроса:
    fn handler_body_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('I') => {
                self.body_input.entered = !self.body_input.entered;
            }
            
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL)=> { 
                
            }
            
            _ if self.body_input.entered => {
                self.body_input.textarea.input(key);
            }
            _ => {}
                }
    }
}

fn render_method<'a>(frame: &mut Frame,layout: Rect, get_style: impl Fn(TabFocus) -> Style, methods: Methods) {
    // Функция для проверки состояния фокуса на каком-либо методе:
    let method_focus = |target: Methods| -> Style {
        if methods == target {
            Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)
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
        
    let put_method = Paragraph::new(Methods::as_str(&Methods::PUT))
        .style(method_focus(Methods::PUT));
    
    let delete_method = Paragraph::new(Methods::as_str(&Methods::DELETE))
        .style(method_focus(Methods::DELETE));
    
    
    frame.render_widget(get_method, widget_layout[0]);
    frame.render_widget(post_method, widget_layout[1]);
    frame.render_widget(put_method, widget_layout[2]);
    frame.render_widget(delete_method, widget_layout[3]);
    
}



// Метод для рендера основного поля для ввода:
fn render_url_textarea<'a>(frame: &mut Frame, layout: Rect ,input: &InputModel, get_style: impl Fn(TabFocus) -> Style) {

    let mut textarea = input.textarea.clone();
    textarea.set_block(
        Block::bordered()
            .title("Enter URL:")
        .style(get_style(TabFocus::URLInput)));
    
    frame.render_widget(&textarea, layout);

}


fn render_headers_textarea<'a>(frame: &mut Frame, layout: Rect ,input: &InputModel, get_style: impl Fn(TabFocus) -> Style) {

    let mut textarea = input.textarea.clone();
    textarea.set_block(
        Block::bordered()
            .title("Enter headers:")
        .style(get_style(TabFocus::HeadersInput)));
    
    frame.render_widget(&textarea, layout);

}


fn render_body_textarea<'a>(frame: &mut Frame, layout: Rect ,input: &InputModel, get_style: impl Fn(TabFocus) -> Style) {

    let mut textarea = input.textarea.clone();
    textarea.set_block(
        Block::bordered()
            .title("Enter body:")
        .style(get_style(TabFocus::BodyInput)));
    
    frame.render_widget(&textarea, layout);

}



impl TabFocus {
    pub fn next(self) -> Self {
        match self {
            Self::MethodSelector => Self::URLInput,
            Self::URLInput => Self::HeadersInput, 
            Self::HeadersInput => Self::BodyInput,
            Self::BodyInput => Self::MethodSelector,
        }
    }
}

impl Methods {
    pub fn as_str(&self) -> String{
        match self {
            Self::GET => "GET".to_string(),
            Self::POST => "POST".to_string(),
            Self::DELETE => "DELETE".to_string(), 
            Self::PUT => "PUT".to_string(),
        }
    }

    pub fn next(self) -> Self{ 
        match self {
            Self::GET => Self::POST, 
            Self::POST => Self::PUT, 
            Self::PUT => Self::DELETE, 
            Self::DELETE => Self::GET
        }
    }
}


mod tests {
    use super::*; 

    fn _create_test_model() -> RequestModel {
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        
        RequestModel { 
            method: Methods::GET, 
            focus: TabFocus::MethodSelector, 
            url_input: InputModel::new(), 
            headers_input: InputModel::new(), 
            body_input: InputModel::new(), 
            tx: tx, 
            client: Client::new()
        }
    }

    // Функция для тестирования переключения фокуса:
    #[test]
    fn test_handle_focus() {
        let mut model = _create_test_model();
        let key = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
       
        assert!(model.handle_focus(key));
        assert_eq!(model.focus, TabFocus::URLInput);
    }
    
    // Тестирование ввода URL
    #[test]
    fn test_handle_url_input_insert_mode() {
       let mut model = _create_test_model();
       
       let key = KeyEvent::new(KeyCode::Char('I'), KeyModifiers::NONE);

       // Вызываем тестируемую функцию:
       model.handle_url_input(key);

       assert_eq!(model.url_input.entered, true);
       
    }

    // Тестирование ввода заголовков: 
    #[test]
    fn test_handle_headers_input() {
       let mut model = _create_test_model(); 
       let key = KeyEvent::new(KeyCode::Char('I'), KeyModifiers::NONE);

      model.handler_headers_input(key); 
      assert_eq!(model.headers_input.entered, true);
    }
}
