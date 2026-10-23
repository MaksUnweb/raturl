
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Layout}, style::Style, symbols, widgets::{Block, Paragraph, Tabs}};

use crate::elements::{response_tab::Response, tabs::TabsModel};
mod elements;
mod service;


pub struct MainModel<'a> {
    pub tabs: TabsModel<'a>,
    pub tx: tokio::sync::mpsc::UnboundedSender<AppEvent>
}

// Перечисление с типами задач для того, чтобы отделять данные:
pub enum AppTasks {
    UrlRequest,
}

// Перечисление как тип для канала mpsc:
pub enum AppEvent {
   Result(AppTasks, Response),
   Error(AppTasks, Response),
   Loading(AppTasks),
}


#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?; 

    // Создаём канал mpsc для отслеживания данных и получения данных из асинхрона.
    // После создания канала, помещаем tx в модель, а rx передаём в основной цикл (app):
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
    let mut model = MainModel::new(tx.clone());
    
    ratatui::run(|terminal| {
        return app(terminal, &mut model, &mut rx)
    })?;

    Ok(())
}

impl<'a> MainModel<'a> {
  fn new(tx: tokio::sync::mpsc::UnboundedSender<AppEvent>) -> Self {
      Self {
          tabs: TabsModel::init_tabs_model(tx.clone()),
          tx: tx
      }
  }
}

fn app(terminal: &mut DefaultTerminal, model: &mut MainModel, rx: &mut tokio::sync::mpsc::UnboundedReceiver<AppEvent>)  -> color_eyre::Result {
    
    loop{

        terminal.draw(|frame| {
            render(frame, &model);
        })?;
        
        // Здесь нужно отслеживать данные в из Receiver канала:
        while let Ok(event) = rx.try_recv() {
            for tab in &mut model.tabs.tabs_models {
                tab.handle_event(&event);
            }
        }
        
        if event::poll(Duration::from_millis(16))? {
            let event = event::read()?;
            if let Event::Key(key) = event {
                if key.kind != KeyEventKind::Press{
                    continue;
                }
    
                if key.code == KeyCode::Esc {
                   break; 
                }
    
                if key.modifiers.contains(KeyModifiers::ALT) {
                    match key.code {
                        KeyCode::Char('1') => {model.tabs.current = 0; continue;} // Таб Help 
                        KeyCode::Char('2') => {model.tabs.current = 1; continue;} // Таб Request
                        KeyCode::Char('3') => {model.tabs.current = 2; continue;} // Таб Response
                        _ => {}
                    }
                }
    
                let active_tab = model.tabs.current;
                model.tabs.tabs_models[active_tab].handle_input(key);
            }
        }
    }

    Ok(())
}



fn render(frame: &mut Frame, model: &MainModel) {

    // Получаем размеры терминала:
    let areaSizes = frame.area(); 
    

    // Создаём элемент табов:
    let tabsModel = &model.tabs;
    let tabsEl = Tabs::new(tabsModel.tabs.iter().map(|tab| tab.name))
        .block(Block::bordered())
        .style(Style::default().white())
        .highlight_style(Style::default().yellow())
        .select(tabsModel.current)
        .padding(" ", " ");
    
    let layout = Layout::vertical([
        Constraint::Percentage(10),
        Constraint::Percentage(90)
    ]);
    
    // Разбиваем экран на части:
    let areas = layout.split(frame.area());

    // let widget = Paragraph::new("Some text...");
    
    frame.render_widget(tabsEl, areas[0]);
    let _ = tabsModel.tabs_models[tabsModel.current].render(frame, areas[1]);
    
}
