mod request;

#[tokio::main]
async fn main(){
    // obtenemos el html jo jo jo
    let html = request::req::fetch_url("https://kinsta.com/es/base-de-conocimiento/que-es-web-scraping").await.unwrap();
    println!("{}", html);
}