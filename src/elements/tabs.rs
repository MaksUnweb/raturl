use crossterm::{event::KeyEvent};
use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::Style, widgets::{Block, Borders, Paragraph, Row, Table}};
use crate::{AppEvent, AppTasks, elements};

// Модель с табами
pub struct TabsModel<'a> {
    pub tabs_models: Vec<Box<dyn TabContent + 'a>>,
    pub tabs: Vec<Tab<'a>>,
    pub current: usize,
}

// Конкретный тип таба
#[derive(Clone)]
pub struct Tab<'a> {
    pub name: &'a str, 
    pub id: u8,
}


// Модель для таба NoneName:
pub struct NoneNameModel {
    pub content: String,
}

// Трейт для табов:
pub trait TabContent {
    // Метод для инициализации модели:
    // fn init(&self) -> &Self;
    // Метод для отрисовки. Принимает Frame и область (Rect), куда рисовать
    fn render(&self, frame: &mut Frame, area: Rect);

    // Метод для обработки нажатий для конкретного таба:
    fn handle_input(&mut self, key: KeyEvent);

    // Метод для проверки события (данных) из канала. 
    // Реализуется для каждой модели, но если модель не работает с данными, реализация просто будет пустой. 
    // В моделях,которые работают с данными будет проверка на принадлежность данных, 
    // если данные этой модели - модель их заберёт себе, если нет - пропустит
    fn handle_event(&mut self, _event: &AppEvent){}
}


impl<'a> TabsModel<'a> {
    pub fn init_tabs_model(tx: tokio::sync::mpsc::UnboundedSender<AppEvent>) -> TabsModel<'a>{

        // Создаём модели:
        let help_model = elements::help_tab::HelpModel::new();
        let help_model: Box<dyn TabContent + 'a> = Box::new(help_model);
        
        // Создаём модель Request: 
       let request_model = elements::request_tab::RequestModel::new(tx.clone());
        let request_model: Box<dyn TabContent + 'a>  = Box::new(request_model);

        // Создаём модель NoneName: 
        let none_name_model = NoneNameModel::new();
        let none_name_model: Box<dyn TabContent + 'a> = Box::new(none_name_model);
        
        let tabs_models = vec![help_model, request_model, none_name_model];
        
        return TabsModel { 
            tabs_models: tabs_models,
            tabs: vec![
                Tab{name: "Help", id: 0},
                Tab{name: "Request", id: 1},
                Tab{name: "NoneName", id: 2},
            ], 
            current: 0}
    }
    
}

// -- Обработчики для табов --

// Кастомные методы для модели NoneNameModel
impl NoneNameModel {
    fn new() -> Self {
        let content = String::from("None Name content...");
        return NoneNameModel { content: content }
    }

}

// Методы из интерфейса для модели NoneNameModel:
impl TabContent for NoneNameModel {
    fn render(&self, frame: &mut Frame, area: Rect) {
        let paragraph = Paragraph::new("None Name tab...");
        frame.render_widget(paragraph, area);
    }

    fn handle_input(&mut self, key: KeyEvent) {
       return 
    }

    fn handle_event(&mut self, _event: &AppEvent) {}
}
