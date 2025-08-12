// mod request;
// mod parser;
mod utils;
use serde::Deserialize;
use serde_json::json;

// #[tokio::main]
#[derive(Debug, Deserialize)]
struct DBData {
    pene: Vec<String>,
    pene2: Option<Vec<String>>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manage = utils::manage_json::Manage_json::new();
    let file_name = "data_invert";

    // Primero agregamos o actualizamos el campo pene2
    manage.add_or_update_field(file_name, "pene2", json!(["Oh por dios se reproducen... <=====3"]))?;

    // Ahora leemos el JSON actualizado
    let data: DBData = manage.read_content(file_name)?;

    println!("Mira esto papa: {:?}", data.pene[0]);
    
    if let Some(pene2_vec) = &data.pene2 {
        println!("Se agrego otro, son demasiados para manejar estos... {}", pene2_vec[0]);
    } else {
        println!("El campo pene2 no existe");
    }

    Ok(())
}