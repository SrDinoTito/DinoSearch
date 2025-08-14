mod request;
mod spider;
mod parser;

#[tokio::main]
async fn main() {
    let mut spider = spider::Spiders::new("https://www.infobae.com", 1, Some(8));
    spider.crawl().await;
    spider.show_results();
}