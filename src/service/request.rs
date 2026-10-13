// use crate::AppEvent;

use crate::service::methods::Methods;



// -- ИЗМЕНИТЬ ЭТУ МОДЕЛЬ! ОНА ДОЛЖНА ДЕЛАТЬ НЕЧТО ДРУГОЕ --
// -- НУЖНО ДОБАВИТЬ СЮДА МЕТОД ЗАПРОСА, ТЕЛО, URL, И Т. П.!!! -- 
pub struct Request {
    pub result: String,
    pub error: String,
    pub data: RequestData,
}


// Структура для хранения данных запроса
pub struct RequestData {
   url: String, 
   method: Option<Methods>,
}

impl Request {
    pub fn new () -> Self {
        return Self { 
            result: String::new(), 
            error: String::new(),
            data: RequestData::new(),
        }
    }
    
    pub async fn make_request(url: String) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
       let result = reqwest::get(url) 
           .await? 
           .text()
           .await?;


       let response = 
       
           // -- МОЯ ЗАДАЧА ПОМЕНЯТЬ ТИП ЗАПРОСА НА ТОТ, КОТРЫЙ НУЖЕН! --
           // МНЕ НУЖНО ПРИДУМАТЬ, КАК, ИЗ ЧЕГО БУДЕТ СОСТОЯТ ОТВЕТ, ИСПОЛЬЗУЯ КОНКРЕТНЫЕ ТИПЫ! 
           // этот ответ нужно будет вернуть, чтобы потом из него можно было извлеч всё необходимое и отобразить на табе Response
       
       let body = String::new();
       Ok(body)
   }
}


impl RequestData {
    fn new() -> Self {
        return Self { url: String::new(), method: None }
    }
}
