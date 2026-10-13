// use crate::AppEvent;



pub struct Request {
    pub Result: String,
    pub Error: String,
}

impl Request {
    pub fn new () -> Self {
        return Self { Result: String::new(), Error: String::new() }
    }
    
    pub async fn make_request(url: String) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
       let body = reqwest::get(url) 
           .await? 
           .text()
           .await?;
       Ok(body)
   }
}
